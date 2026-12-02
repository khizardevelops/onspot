// SPDX-License-Identifier: AGPL-3.0-or-later

//! The browser entry: Rune mounts its canvas and the app boots the page's core.
//!
//! The core is the same wasm bridge the Svelte web app loads; this module calls
//! it in-process. The page supplies `globalThis.onspotSqlHost` (the existing
//! `sqlite.worker` adapter) before the app starts.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};

use js_sys::{Function, Reflect};
use onspot_bridge::language::{LANGUAGE_PLAN, LANGUAGE_READINESS};
use onspot_bridge::practice::{INSIGHTS_BUILD, PRACTICE_DELETE_SESSION, PRACTICE_RENAME_SESSION};
use onspot_bridge::storage::{HISTORY_LIST, HISTORY_SEARCH, SETTINGS_LOAD, SETTINGS_PATCH};
use onspot_bridge::{UiEvent, wasm::dispatch_wasm};
use rune::Waker;
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::app::State;
use crate::model::{
    APP_VERSION, CoreError, CoreLink, LanguageDownloadOutcome, Reply, Request, Snapshot,
};
use crate::reads;

#[wasm_bindgen(start)]
pub fn start() {
    rune::run(crate::app::spec());
}

/// The page-side end of the core, reachable from Rune and JavaScript.
struct WebShared {
    sender: mpsc::Sender<Reply>,
    replies: Mutex<mpsc::Receiver<Reply>>,
    waker: Mutex<Option<Waker>>,
    ready: AtomicBool,
    queue: Mutex<Vec<Request>>,
}

/// The browser's `CoreLink`: requests become commands in the wasm core.
pub struct WebCore {
    shared: Arc<WebShared>,
}

impl WebCore {
    /// Starts the core and returns the link the app polls.
    pub fn new() -> Self {
        let (sender, replies) = mpsc::channel();
        let shared = Arc::new(WebShared {
            sender,
            replies: Mutex::new(replies),
            waker: Mutex::new(None),
            ready: AtomicBool::new(false),
            queue: Mutex::new(Vec::new()),
        });
        let booting = shared.clone();
        spawn_local(async move { boot(booting).await });
        Self { shared }
    }

    fn enqueue_or_dispatch(&self, request: Request) {
        if !self.shared.ready.load(Ordering::Relaxed) {
            self.shared
                .queue
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(request);
            return;
        }
        let shared = self.shared.clone();
        spawn_local(async move { dispatch(&shared, request).await });
    }
}

impl CoreLink for WebCore {
    fn send(&self, request: Request) {
        self.enqueue_or_dispatch(request);
    }

    fn drain(&self) -> Vec<Reply> {
        self.shared
            .replies
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .try_iter()
            .collect()
    }

    fn set_waker(&self, waker: Waker) {
        *self
            .shared
            .waker
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(waker);
    }
}

fn push(shared: &WebShared, reply: Reply) {
    let _ = shared.sender.send(reply);
    if let Some(waker) = shared
        .waker
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
    {
        waker();
    }
}

async fn boot(shared: Arc<WebShared>) {
    let callback_shared = shared.clone();
    let callback = Closure::wrap(Box::new(move |value: JsValue| {
        if let Ok(event) = serde_wasm_bindgen::from_value::<UiEvent>(value) {
            push(&callback_shared, Reply::Event(event));
        }
    }) as Box<dyn FnMut(JsValue)>);

    let host = Reflect::get(&js_sys::global(), &JsValue::from_str("onspotSqlHost"))
        .unwrap_or(JsValue::UNDEFINED);
    let config = serde_wasm_bindgen::to_value(&json!({ "appVersion": APP_VERSION }))
        .unwrap_or(JsValue::UNDEFINED);
    let callback: Function = callback.into_js_value().unchecked_into();
    let result = onspot_bridge::wasm::init_core_wasm(config, callback, host).await;

    if let Err(error) = result {
        let error = js_error(error);
        push(&shared, Reply::Boot(Err(error)));
        return;
    }

    shared.ready.store(true, Ordering::Relaxed);
    push(
        &shared,
        Reply::Boot(Ok(Box::new(Snapshot {
            settings: onspot_app::AppSettings::default(),
            catalog: onspot_app::language::catalog().clone(),
        }))),
    );

    let queued: Vec<Request> = {
        let mut queue = shared.queue.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut *queue)
    };
    for request in queued {
        let shared = shared.clone();
        spawn_local(async move { dispatch(&shared, request).await });
    }
}

async fn dispatch(shared: &Arc<WebShared>, request: Request) {
    let reply = answer(request).await;
    push(shared, reply);
}

async fn answer(request: Request) -> Reply {
    match request {
        Request::LoadSettings => match call(SETTINGS_LOAD, Value::Null).await {
            Ok(value) => Reply::Settings(reads::settings(value).map(Box::new)),
            Err(error) => Reply::Settings(Err(error)),
        },
        Request::PatchSettings(patch) => {
            match call(SETTINGS_PATCH, json!({ "patch": patch })).await {
                Ok(value) => Reply::Settings(reads::patched_settings(value).map(Box::new)),
                Err(error) => Reply::Settings(Err(error)),
            }
        }
        Request::LoadHistory => match call(HISTORY_LIST, Value::Null).await {
            Ok(value) => Reply::History(reads::history(value)),
            Err(error) => Reply::History(Err(error)),
        },
        Request::SearchHistory { query } => {
            match call(HISTORY_SEARCH, json!({ "query": query })).await {
                Ok(value) => Reply::History(reads::history(value)),
                Err(error) => Reply::History(Err(error)),
            }
        }
        Request::LoadInsights => match call(INSIGHTS_BUILD, Value::Null).await {
            Ok(value) => Reply::Insights(reads::insights(value)),
            Err(error) => Reply::Insights(Err(error)),
        },
        Request::LoadOfflineBadge { language_id } => {
            match call(LANGUAGE_READINESS, json!({ "languageId": language_id })).await {
                Ok(value) => Reply::OfflineBadge {
                    language_id: String::new(),
                    badge: reads::offline_badge(value),
                },
                Err(error) => Reply::OfflineBadge {
                    language_id: String::new(),
                    badge: Err(error),
                },
            }
        }
        Request::RenameSession { session_id, title } => {
            let payload = json!({ "sessionId": session_id, "title": title });
            match call(PRACTICE_RENAME_SESSION, payload).await {
                Ok(value) => Reply::SessionChanged(reads::changed(value).map(|_| ())),
                Err(error) => Reply::SessionChanged(Err(error)),
            }
        }
        Request::DeleteSession { session_id } => {
            let payload = json!({ "sessionId": session_id });
            match call(PRACTICE_DELETE_SESSION, payload).await {
                Ok(value) => Reply::SessionChanged(reads::changed(value).map(|_| ())),
                Err(error) => Reply::SessionChanged(Err(error)),
            }
        }
        Request::Practice { command, payload } => match call(command, payload).await {
            Ok(value) => Reply::Practice(reads::practice_snapshot(value).map(Box::new)),
            Err(error) => Reply::Practice(Err(error)),
        },
        Request::PlanLanguageData { input } => {
            match call(LANGUAGE_PLAN, json!({ "input": input })).await {
                Ok(value) => Reply::LanguagePlan(reads::language_plan(value)),
                Err(error) => Reply::LanguagePlan(Err(error)),
            }
        }
        Request::LoadKeyStatus => Reply::Keys(Ok(BTreeMap::new())),
        Request::LoadUsage { .. } => Reply::Usage(Err(not_wired("usage"))),
        Request::ConfigurePractice(_) | Request::StartPractice(_) => {
            Reply::Practice(Err(not_wired("practice.configure")))
        }
        Request::Speak { .. } | Request::StopSpeaking => Reply::Spoken(Err(not_wired("speech"))),
        Request::PlayRecording { .. } => Reply::Played(Err(not_wired("playback"))),
        Request::DownloadLanguageData { .. } | Request::CancelLanguageDownload => {
            Reply::LanguageDownload(LanguageDownloadOutcome::Failed(not_wired("download")))
        }
        Request::SaveKey { .. } => Reply::Keys(Err(not_wired("keys"))),
    }
}

async fn call(command: &str, payload: Value) -> Result<Value, CoreError> {
    let payload = serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| CoreError::new("web.payload", error.to_string()))?;
    let value = dispatch_wasm(command, payload).await.map_err(js_error)?;
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| CoreError::new("web.response", error.to_string()))
}

fn js_error(value: JsValue) -> CoreError {
    serde_wasm_bindgen::from_value(value.clone()).unwrap_or_else(|_| {
        CoreError::new(
            "web.core_failed",
            value
                .as_string()
                .unwrap_or_else(|| String::from("the core failed")),
        )
    })
}

fn not_wired(part: &str) -> CoreError {
    CoreError::new(
        "web.not_wired",
        format!("the browser host does not answer `{part}` yet"),
    )
}

/// The app's wasm boot: defaults and the compiled catalog, then the core's own
/// settings arrive through the queue.
pub fn boot_state() -> State {
    let snapshot = Snapshot {
        settings: onspot_app::AppSettings::default(),
        catalog: onspot_app::language::catalog().clone(),
    };
    let state = State::booted(WebCore::new(), snapshot);
    state.send(Request::LoadSettings);
    state
}
