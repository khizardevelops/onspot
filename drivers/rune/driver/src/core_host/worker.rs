// SPDX-License-Identifier: AGPL-3.0-or-later

//! The core's own thread: requests in, replies out, and the window woken for
//! each reply so its `poll` folds them into the view.
//!
//! Rune keeps file I/O off the UI thread while it draws, and every command can
//! touch SQLite, so after boot the core runs here. Requests are answered in
//! the order they were sent; a settings write is never dropped for a newer one.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;

use futures::executor::block_on;
use onspot_app::{AppSettings, InsightsData};
use onspot_bridge::language::LANGUAGE_READINESS;
use onspot_bridge::practice::INSIGHTS_BUILD;
use onspot_bridge::storage::{HISTORY_LIST, HISTORY_SEARCH, SETTINGS_LOAD, SETTINGS_PATCH};
use onspot_bridge::{Core, EventSink, UiEvent};
use rune::Waker;
use serde_json::{Value, json};

use super::CoreError;
use super::reads::{self, HistoryEntry, OfflineBadge};

/// The worker thread's name, as debuggers and crash reports show it.
const WORKER_THREAD_NAME: &str = "onspot-core";

/// What the UI asks of the core.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    /// Reads the stored settings again (after a write failed, to show what is kept).
    LoadSettings,
    /// Writes settings fields: camelCase field name → JSON-encoded value.
    PatchSettings(BTreeMap<String, String>),
    /// Reads the history list again.
    LoadHistory,
    /// Lists the sessions whose title or takes contain `query` (any case).
    SearchHistory { query: String },
    /// Builds the insights again.
    LoadInsights,
    /// Asks whether a language works fully offline.
    LoadOfflineBadge { language_id: String },
}

/// What the core answers, in request order, and the events it emits.
#[derive(Debug, Clone)]
pub enum Reply {
    /// Boxed: the settings document dwarfs every other reply.
    Settings(Result<Box<AppSettings>, CoreError>),
    History(Result<Vec<HistoryEntry>, CoreError>),
    Insights(Result<InsightsData, CoreError>),
    OfflineBadge {
        language_id: String,
        badge: Result<OfflineBadge, CoreError>,
    },
    Event(UiEvent),
}

/// The UI's end of the core thread.
pub struct CoreClient {
    requests: mpsc::Sender<Request>,
    replies: mpsc::Receiver<Reply>,
    waker: WindowWaker,
}

impl CoreClient {
    /// Moves `core` onto its own thread and forwards its events as replies.
    pub(super) fn spawn(core: Arc<Core>) -> Result<Self, CoreError> {
        let (request_sender, request_receiver) = mpsc::channel::<Request>();
        let (reply_sender, reply_receiver) = mpsc::channel::<Reply>();
        let waker = WindowWaker::default();

        core.add_sink(Arc::new(ReplySink {
            replies: Mutex::new(reply_sender.clone()),
            waker: waker.clone(),
        }));

        let thread_waker = waker.clone();
        thread::Builder::new()
            .name(String::from(WORKER_THREAD_NAME))
            .spawn(move || {
                for request in request_receiver {
                    let reply = answer(&core, request);
                    if reply_sender.send(reply).is_err() {
                        return; // The window has closed.
                    }
                    thread_waker.wake();
                }
            })
            .map_err(|error| CoreError::new("driver.thread_failed", error.to_string()))?;

        Ok(Self {
            requests: request_sender,
            replies: reply_receiver,
            waker,
        })
    }

    /// Queues `request`; its reply arrives through [`CoreClient::drain`].
    pub fn send(&self, request: Request) {
        if self.requests.send(request).is_err() {
            eprintln!("[onspot-rune] the core thread has stopped; a request was dropped");
        }
    }

    /// Lets the core thread wake the window when a reply lands.
    pub fn set_waker(&self, waker: Waker) {
        self.waker.set(waker);
    }

    /// Every reply that landed since the last drain, oldest first.
    pub fn drain(&self) -> Vec<Reply> {
        self.replies.try_iter().collect()
    }
}

/// Runs one bridge command in-process.
pub(super) fn command(core: &Core, name: &str, payload: Value) -> Result<Value, CoreError> {
    block_on(onspot_bridge::dispatch(core, name, payload)).map_err(CoreError::from)
}

fn answer(core: &Core, request: Request) -> Reply {
    match request {
        Request::LoadSettings => {
            let settings = command(core, SETTINGS_LOAD, Value::Null).and_then(reads::settings);
            Reply::Settings(settings.map(Box::new))
        }
        Request::PatchSettings(patch) => {
            let response = command(core, SETTINGS_PATCH, json!({ "patch": patch }));
            Reply::Settings(response.and_then(reads::patched_settings).map(Box::new))
        }
        Request::LoadHistory => {
            Reply::History(command(core, HISTORY_LIST, Value::Null).and_then(reads::history))
        }
        Request::SearchHistory { query } => {
            let payload = json!({ "query": query, "regex": false, "caseSensitive": false });
            Reply::History(command(core, HISTORY_SEARCH, payload).and_then(reads::history))
        }
        Request::LoadInsights => {
            Reply::Insights(command(core, INSIGHTS_BUILD, Value::Null).and_then(reads::insights))
        }
        Request::LoadOfflineBadge { language_id } => {
            let payload = json!({ "languageId": language_id });
            let badge = command(core, LANGUAGE_READINESS, payload).and_then(reads::offline_badge);
            Reply::OfflineBadge { language_id, badge }
        }
    }
}

/// The window's waker, set once the window exists (`AppSpec::setup`).
#[derive(Clone, Default)]
struct WindowWaker(Arc<Mutex<Option<Waker>>>);

impl WindowWaker {
    fn set(&self, waker: Waker) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(waker);
    }

    fn wake(&self) {
        let waker = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(waker) = waker {
            waker();
        }
    }
}

/// Forwards the core's events to the UI as replies.
struct ReplySink {
    replies: Mutex<mpsc::Sender<Reply>>,
    waker: WindowWaker,
}

impl EventSink for ReplySink {
    fn emit(&self, event: &UiEvent) {
        let sent = self
            .replies
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(Reply::Event(event.clone()));
        if sent.is_ok() {
            self.waker.wake();
        }
    }
}
