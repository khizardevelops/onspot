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
use onspot_app::language::LanguagePlanInput;
use onspot_app::{AppSettings, InsightsData, PracticeSnapshot, UsageSnapshot};
use onspot_bridge::language::{
    LANGUAGE_CANCEL_DOWNLOAD, LANGUAGE_DOWNLOAD, LANGUAGE_PLAN, LANGUAGE_READINESS,
};
use onspot_bridge::practice::{
    INSIGHTS_BUILD, PRACTICE_CONFIGURE, PRACTICE_DELETE_SESSION, PRACTICE_NEXT_PROMPT,
    PRACTICE_OPEN_SESSION, PRACTICE_RENAME_SESSION,
};
use onspot_bridge::records::{AUDIO_GET, SESSIONS_LATEST_SETUP};
use onspot_bridge::storage::{HISTORY_LIST, HISTORY_SEARCH, SETTINGS_LOAD, SETTINGS_PATCH};
use onspot_bridge::{Core, EventSink, UiEvent};
use onspot_ports::{SpeechPiece, SpeechTrack};
use rune::Waker;
use serde_json::{Value, json};

use super::CoreError;
use super::practice;
use super::reads::{self, HistoryEntry, OfflineBadge};
use super::usage;
use crate::host::Host;
use crate::host::keys::KeySlot;

/// Every key slot the Settings screen shows, in its order.
pub const KEY_SLOTS: [&str; 6] = [
    "groq",
    "deepseek",
    "custom",
    "local",
    "elevenlabs",
    "openai-tts",
];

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
    /// (Re)configures the practice loop from the settings and the stored keys.
    ConfigurePractice(Box<AppSettings>),
    /// Configures the loop and opens where the learner left off: the latest
    /// session when it was in the same languages, and a prompt if none is set
    /// (the Svelte store's hydration, in order on the core thread).
    StartPractice(Box<AppSettings>),
    /// Runs one `practice.*` command; the snapshot comes back.
    Practice {
        command: &'static str,
        payload: Value,
    },
    /// Stores (or, when blank, removes) one API key, then reports every slot.
    SaveKey { slot: String, key: String },
    /// Reports which key slots hold a key.
    LoadKeyStatus,
    /// Reads a take's text aloud (synthesized, then played natively).
    Speak {
        piece: Box<SpeechPiece>,
        attempt_id: String,
        track: SpeechTrack,
    },
    /// Stops the read-back.
    StopSpeaking,
    /// Replays one take's stored recording (`audio.get` → the shared player).
    PlayRecording { attempt_id: String },
    /// Renames one stored session.
    RenameSession { session_id: String, title: String },
    /// Deletes one stored session and its takes.
    DeleteSession { session_id: String },
    /// Prices the current choices against this device's cache.
    PlanLanguageData { input: Box<LanguagePlanInput> },
    /// Fetches the missing parts priced from the driver's cache and the
    /// processing choices; `download_progress` events carry the combined
    /// figure while this runs.
    DownloadLanguageData { input: Box<LanguagePlanInput> },
    /// Stops the download in flight, here and in whichever worker is fetching.
    CancelLanguageDownload,
    /// Prices every step's usage for the current settings; the account probes
    /// (ElevenLabs, DeepSeek) happen here, before the core sees the readings.
    LoadUsage { settings: Box<AppSettings> },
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
    /// Boxed: a snapshot carries every take of the session.
    Practice(Result<Box<PracticeSnapshot>, CoreError>),
    /// Which key slots hold a key.
    Keys(Result<BTreeMap<String, bool>, CoreError>),
    /// Whether a read-back started.
    Spoken(Result<(), CoreError>),
    /// Whether a stored recording started playing.
    Played(Result<(), CoreError>),
    /// Whether a session was renamed or deleted (History reloads on the event).
    SessionChanged(Result<(), CoreError>),
    /// The core planner's missing bytes and readiness.
    LanguagePlan(Result<onspot_app::LanguagePlan, CoreError>),
    LanguageDownload(LanguageDownloadOutcome),
    /// What each step has used and what is left.
    Usage(Result<UsageSnapshot, CoreError>),
    Event(UiEvent),
}

/// The UI's end of the core thread.
pub struct CoreClient {
    requests: mpsc::Sender<Request>,
    replies: mpsc::Receiver<Reply>,
    waker: WindowWaker,
}

impl CoreClient {
    /// Moves `core` onto its own thread, forwards its events as replies and
    /// hands its host requests to `host`.
    pub(super) fn spawn(core: Arc<Core>, host: Arc<Host>) -> Result<Self, CoreError> {
        let (request_sender, request_receiver) = mpsc::channel::<Request>();
        let (reply_sender, reply_receiver) = mpsc::channel::<Reply>();
        let waker = WindowWaker::default();

        core.add_sink(Arc::new(ReplySink {
            replies: Mutex::new(reply_sender.clone()),
            waker: waker.clone(),
            host: host.clone(),
        }));

        let thread_waker = waker.clone();
        thread::Builder::new()
            .name(String::from(WORKER_THREAD_NAME))
            .spawn(move || {
                for request in request_receiver {
                    let reply = answer(&core, &host, request);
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

fn answer(core: &Core, host: &Host, request: Request) -> Reply {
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
        Request::ConfigurePractice(settings) => {
            host.remember_settings(&settings);
            let config = practice::config(&settings, host.keys());
            let response = command(core, PRACTICE_CONFIGURE, json!({ "config": config }));
            Reply::Practice(response.and_then(reads::practice_snapshot).map(Box::new))
        }
        Request::StartPractice(settings) => {
            host.remember_settings(&settings);
            Reply::Practice(start_practice(core, host, &settings).map(Box::new))
        }
        Request::Practice {
            command: name,
            payload,
        } => {
            let response = command(core, name, payload);
            Reply::Practice(response.and_then(reads::practice_snapshot).map(Box::new))
        }
        Request::SaveKey { slot, key } => {
            let saved = KeySlot::new(&slot)
                .ok_or_else(|| CoreError::new("driver.key_slot", format!("not a key slot: {slot}")))
                .and_then(|slot| {
                    host.keys()
                        .write(&slot, &key)
                        .map_err(|error| CoreError::new("http.keys_unavailable", error))
                });
            Reply::Keys(saved.and_then(|()| key_status(host)))
        }
        Request::LoadKeyStatus => Reply::Keys(key_status(host)),
        Request::Speak {
            piece,
            attempt_id,
            track,
        } => Reply::Spoken(
            host.speak(&piece, &attempt_id, track)
                .map_err(CoreError::from),
        ),
        Request::StopSpeaking => {
            host.stop_speaking();
            Reply::Spoken(Ok(()))
        }
        Request::PlayRecording { attempt_id } => {
            let key = format!("attempt:{attempt_id}");
            let asset = command(core, AUDIO_GET, json!({ "key": key })).and_then(reads::audio_clip);
            Reply::Played(match asset {
                Ok(Some((mime, bytes))) => host
                    .play_recording(&attempt_id, &mime, bytes)
                    .map_err(CoreError::from),
                Ok(None) => Err(CoreError::new(
                    "practice.no_audio",
                    "No audio stored for this take.",
                )),
                Err(error) => Err(error),
            })
        }
        Request::RenameSession { session_id, title } => Reply::SessionChanged(
            command(
                core,
                PRACTICE_RENAME_SESSION,
                json!({ "sessionId": session_id, "title": title }),
            )
            .map(|_| ()),
        ),
        Request::DeleteSession { session_id } => Reply::SessionChanged(
            command(
                core,
                PRACTICE_DELETE_SESSION,
                json!({ "sessionId": session_id }),
            )
            .map(|_| ()),
        ),
        Request::PlanLanguageData { mut input } => {
            price_from_disk(host, &mut input);
            let payload = json!({ "input": input.as_ref() });
            let planned = command(core, LANGUAGE_PLAN, payload).and_then(reads::language_plan);
            Reply::LanguagePlan(planned)
        }
        Request::DownloadLanguageData { mut input } => {
            price_from_disk(host, &mut input);
            let payload = json!({ "input": input.as_ref() });
            // The core answers with its own combined progress through
            // `download_progress` events; only the end state is a reply.
            let outcome = command(core, LANGUAGE_DOWNLOAD, payload);
            Reply::LanguageDownload(match outcome {
                Ok(value) => LanguageDownloadOutcome::ended(value),
                Err(error) => LanguageDownloadOutcome::Failed(error),
            })
        }
        Request::CancelLanguageDownload => {
            let cancelled = command(core, LANGUAGE_CANCEL_DOWNLOAD, Value::Null).map(|_| ());
            Reply::LanguageDownload(LanguageDownloadOutcome::Cancelled(cancelled))
        }
        Request::LoadUsage { settings } => {
            host.remember_settings(&settings);
            Reply::Usage(usage::load(core, host, &settings))
        }
    }
}

/// How `language.download` ended for the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanguageDownloadOutcome {
    /// The core's final snapshot: `status` is `ready`, or `cancelled` when the
    /// learner stopped it (the session still finishes its bookkeeping).
    Ended { status: String, label: String },
    /// The learner asked the core to stop a download.
    Cancelled(Result<(), CoreError>),
    /// A part failed; the core's session is done.
    Failed(CoreError),
}

impl LanguageDownloadOutcome {
    /// Reads the end fields of a `language.download` response.
    fn ended(value: Value) -> Self {
        let text = |field: &str| {
            value
                .get(field)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };

        Self::Ended {
            status: text("status"),
            label: text("label"),
        }
    }
}

/// Fills the plan input's `installed` flags and `cached_assets` from the model
/// folder, so a restart (or a partly cached part) is priced as it really is.
/// Runs on the core thread, keeping the models folder off the UI thread.
fn price_from_disk(host: &Host, input: &mut LanguagePlanInput) {
    let (stt, voice, cached) = host.language_cache().installed(
        &input.language_id,
        input.required.stt,
        input.required.voice,
        input.voice_id.as_deref(),
    );
    input.installed.stt = stt;
    input.installed.voice = voice;
    input.cached_assets = cached;
}

fn start_practice(
    core: &Core,
    host: &Host,
    settings: &AppSettings,
) -> Result<PracticeSnapshot, CoreError> {
    let config = practice::config(settings, host.keys());
    let mut snapshot = command(core, PRACTICE_CONFIGURE, json!({ "config": config }))
        .and_then(reads::practice_snapshot)?;

    if snapshot.session_id.is_none() && snapshot.attempts.is_empty() {
        let latest = command(core, SESSIONS_LATEST_SETUP, Value::Null)?;
        let same_languages = latest["setup"]["targetLanguage"] == json!(settings.target_language)
            && latest["setup"]["instructionLanguage"] == json!(settings.instruction_language);
        if let Some(session_id) = latest["sessionId"].as_str().filter(|_| same_languages) {
            let opened = command(
                core,
                PRACTICE_OPEN_SESSION,
                json!({ "sessionId": session_id }),
            );
            snapshot = opened.and_then(reads::practice_snapshot)?;
        }
    }
    if snapshot.prompt.id.is_empty() {
        snapshot =
            command(core, PRACTICE_NEXT_PROMPT, Value::Null).and_then(reads::practice_snapshot)?;
    }
    Ok(snapshot)
}

/// Which key slots hold a key (the keys themselves never leave the store).
fn key_status(host: &Host) -> Result<BTreeMap<String, bool>, CoreError> {
    KEY_SLOTS
        .iter()
        .filter_map(|id| KeySlot::new(id))
        .map(|slot| {
            let stored = host
                .keys()
                .read(&slot)
                .map_err(|error| CoreError::new("http.keys_unavailable", error))?;
            Ok((
                slot.id().to_owned(),
                stored.is_some_and(|key| !key.trim().is_empty()),
            ))
        })
        .collect()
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

/// Forwards the core's events to the UI as replies, and its host requests to
/// the host (answered on threads of their own: the core waits for them).
struct ReplySink {
    replies: Mutex<mpsc::Sender<Reply>>,
    waker: WindowWaker,
    host: Arc<Host>,
}

impl EventSink for ReplySink {
    fn emit(&self, event: &UiEvent) {
        if let UiEvent::HostRequest {
            id,
            method,
            payload,
        } = event
        {
            self.host.handle(*id, method.clone(), payload.clone());
            return;
        }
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
