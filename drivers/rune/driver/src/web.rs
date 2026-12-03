// SPDX-License-Identifier: AGPL-3.0-or-later

//! The browser entry: Rune mounts its canvas and the app boots the page's core.
//!
//! The core is the same wasm bridge the Svelte web app loads; this module calls
//! it in-process. The page supplies `globalThis.onspotSqlHost` (the existing
//! `sqlite.worker` adapter) before the app starts.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};

use js_sys::{Array, Function, Promise, Reflect};
use onspot_app::providers::{EndpointSettings, resolve_endpoint};
use onspot_app::{AppSettings, PracticeSnapshot, UsageInput, UsageSnapshot};
use onspot_bridge::language::{
    LANGUAGE_CANCEL_DOWNLOAD, LANGUAGE_DOWNLOAD, LANGUAGE_PLAN, LANGUAGE_READINESS,
};
use onspot_bridge::practice::{
    CORE_HOST_REPLY, INSIGHTS_BUILD, PRACTICE_CONFIGURE, PRACTICE_DELETE_SESSION,
    PRACTICE_NEXT_PROMPT, PRACTICE_OPEN_SESSION, PRACTICE_RENAME_SESSION, USAGE_SNAPSHOT,
};
use onspot_bridge::records::SESSIONS_LATEST_SETUP;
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
            if let UiEvent::HostRequest {
                id,
                method,
                payload,
            } = event.clone()
            {
                let shared = callback_shared.clone();
                spawn_local(async move { handle_host(shared, id, method, payload).await });
            }
            push(&callback_shared, Reply::Event(event));
        }
    }) as Box<dyn FnMut(JsValue)>);

    let host = Reflect::get(&js_sys::global(), &JsValue::from_str("onspotSqlHost"))
        .unwrap_or(JsValue::UNDEFINED);
    let config = js_sys::Object::new();
    let _ = Reflect::set(
        &config,
        &JsValue::from_str("appVersion"),
        &JsValue::from_str(APP_VERSION),
    );
    let config: JsValue = config.into();
    let callback: Function = callback.into_js_value().unchecked_into();
    let result = onspot_bridge::wasm::init_core_wasm(config, callback, host).await;

    if let Err(error) = result {
        let error = js_error(error);
        log_failure("core.init", &error);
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
        Request::LoadKeyStatus => Reply::Keys(key_status()),
        Request::SaveKey { slot, key } => Reply::Keys(save_key(&slot, &key)),
        Request::LoadUsage { settings } => Reply::Usage(usage(&settings).await),
        Request::ConfigurePractice(settings) => {
            Reply::Practice(configure(&settings).await.map(Box::new))
        }
        Request::StartPractice(settings) => {
            Reply::Practice(start_practice(&settings).await.map(Box::new))
        }
        Request::Speak { piece, .. } => {
            match call_js("onspotSpeakText", &[JsValue::from_str(&piece.text)]).await {
                Ok(_) => Reply::Spoken(Ok(())),
                Err(error) => Reply::Spoken(Err(error)),
            }
        }
        Request::StopSpeaking => {
            let stopped = call_js("onspotStopAudio", &[]).await.map(|_| ());
            Reply::Spoken(stopped)
        }
        Request::PlayRecording { attempt_id } => {
            match call_js("onspotPlayRecording", &[JsValue::from_str(&attempt_id)]).await {
                Ok(_) => Reply::Played(Ok(())),
                Err(error) => Reply::Played(Err(error)),
            }
        }
        Request::DownloadLanguageData { input } => {
            match call(LANGUAGE_DOWNLOAD, json!({ "input": input })).await {
                Ok(value) => Reply::LanguageDownload(LanguageDownloadOutcome::ended(value)),
                Err(error) => Reply::LanguageDownload(LanguageDownloadOutcome::Failed(error)),
            }
        }
        Request::CancelLanguageDownload => {
            let cancelled = call(LANGUAGE_CANCEL_DOWNLOAD, Value::Null)
                .await
                .map(|_| ());
            Reply::LanguageDownload(LanguageDownloadOutcome::Cancelled(cancelled))
        }
    }
}

async fn call(command: &str, payload: Value) -> Result<Value, CoreError> {
    let payload = match serde_wasm_bindgen::to_value(&payload) {
        Ok(payload) => payload,
        Err(error) => {
            let error = CoreError::new("web.payload", error.to_string());
            log_failure(command, &error);
            return Err(error);
        }
    };
    let value = match dispatch_wasm(command, payload).await {
        Ok(value) => value,
        Err(error) => {
            let error = js_error(error);
            log_failure(command, &error);
            return Err(error);
        }
    };
    serde_wasm_bindgen::from_value(value).map_err(|error| {
        let error = CoreError::new("web.response", error.to_string());
        log_failure(command, &error);
        error
    })
}

/// Leaves a failed web command in the browser console (the canvas only shows its code).
fn log_failure(command: &str, error: &CoreError) {
    let text = format!(
        "[onspot-rune web] {command} failed: {}: {}",
        error.code, error.message
    );
    let _ = js_sys::eval(&format!("console.error({text:?})"));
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

async fn configure(settings: &AppSettings) -> Result<PracticeSnapshot, CoreError> {
    let config = crate::practice_config::config(settings, "", "no-key", true);
    let value = call(PRACTICE_CONFIGURE, json!({ "config": config })).await?;
    reads::practice_snapshot(value)
}

async fn start_practice(settings: &AppSettings) -> Result<PracticeSnapshot, CoreError> {
    let mut snapshot = configure(settings).await?;
    if snapshot.session_id.is_none() && snapshot.attempts.is_empty() {
        let latest = call(SESSIONS_LATEST_SETUP, Value::Null).await?;
        let same_languages = latest["setup"]["targetLanguage"] == json!(settings.target_language)
            && latest["setup"]["instructionLanguage"] == json!(settings.instruction_language);
        if let Some(session_id) = latest["sessionId"].as_str().filter(|_| same_languages) {
            let value = call(PRACTICE_OPEN_SESSION, json!({ "sessionId": session_id })).await?;
            snapshot = reads::practice_snapshot(value)?;
        }
    }
    if snapshot.prompt.id.is_empty() {
        let value = call(PRACTICE_NEXT_PROMPT, Value::Null).await?;
        snapshot = reads::practice_snapshot(value)?;
    }
    Ok(snapshot)
}

/// The page's key store, through `globalThis.onspotKeyStatus`/`onspotSaveKey`.
fn key_status() -> Result<BTreeMap<String, bool>, CoreError> {
    let function = Reflect::get(&js_sys::global(), &JsValue::from_str("onspotKeyStatus"))
        .map_err(|_| not_wired("keys"))?;
    let function: Function = function.dyn_into().map_err(|_| not_wired("keys"))?;
    let value = function
        .call0(&JsValue::UNDEFINED)
        .map_err(|error| js_error(error))?;
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| CoreError::new("web.keys", error.to_string()))
}

fn save_key(slot: &str, key: &str) -> Result<BTreeMap<String, bool>, CoreError> {
    let function = Reflect::get(&js_sys::global(), &JsValue::from_str("onspotSaveKey"))
        .map_err(|_| not_wired("keys"))?;
    let function: Function = function.dyn_into().map_err(|_| not_wired("keys"))?;
    function
        .call2(
            &JsValue::UNDEFINED,
            &JsValue::from_str(slot),
            &JsValue::from_str(key),
        )
        .map_err(|error| js_error(error))?;
    key_status()
}

async fn usage(settings: &AppSettings) -> Result<UsageSnapshot, CoreError> {
    let resolved = resolve_endpoint(&EndpointSettings {
        correction_mode: &settings.correction_mode,
        local_llm_url: &settings.local_llm_url,
        local_llm_model: &settings.local_llm_model,
        llm_provider: &settings.llm_provider,
        llm_model: &settings.llm_model,
        custom_base_url: &settings.custom_base_url,
        custom_model: &settings.custom_model,
        target_language: &settings.target_language,
        instruction_language: &settings.instruction_language,
        api_key: "",
    });
    let (tts_host, tts_model) = if settings.tts_cloud_provider == "elevenlabs" {
        (
            String::from("api.elevenlabs.io"),
            settings.eleven_labs_model.clone(),
        )
    } else {
        (
            host_of(&settings.tts_api_base_url),
            settings.tts_api_model.clone(),
        )
    };
    let input = UsageInput {
        stt_mode: settings.stt_mode.clone(),
        correction_mode: settings.correction_mode.clone(),
        llm_provider: settings.llm_provider.clone(),
        llm_host: host_of(&resolved.base_url),
        llm_model: resolved.model.clone(),
        llm_fallback_models: resolved.fallback_models.clone(),
        llm_key_id: String::from("no-key"),
        tts_mode: settings.tts_mode.clone(),
        tts_cloud_provider: settings.tts_cloud_provider.clone(),
        tts_host,
        tts_model,
        tts_key_id: String::from("no-key"),
        groq_key_id: String::from("no-key"),
        deepseek_key_id: String::from("no-key"),
        elevenlabs_key_id: String::from("no-key"),
        is_tauri: false,
        now: js_sys::Date::now() as u64,
        ledger: Default::default(),
        elevenlabs: None,
        deepseek: None,
        groq_models: Vec::new(),
        labels: BTreeMap::new(),
    };
    let value = call(USAGE_SNAPSHOT, json!({ "input": input })).await?;
    serde_json::from_value(value).map_err(|error| CoreError::new("web.usage", error.to_string()))
}

fn host_of(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or(url)
        .to_owned()
}

/// Answers one core host request through the page's `createCoreHost` handler.
async fn handle_host(_shared: Arc<WebShared>, id: u32, method: String, payload: String) {
    let result = match host_call(&method, &payload).await {
        Ok(result) => json!({ "id": id, "result": result }),
        Err(error) => {
            json!({ "id": id, "error": { "code": error.code, "message": error.message } })
        }
    };
    let Ok(payload) = serde_wasm_bindgen::to_value(&result) else {
        return;
    };
    let _ = dispatch_wasm(CORE_HOST_REPLY, payload).await;
}

async fn host_call(method: &str, payload: &str) -> Result<Value, CoreError> {
    let handler = Reflect::get(&js_sys::global(), &JsValue::from_str("onspotHostHandle"))
        .map_err(|_| not_wired("host"))?;
    let handler: Function = handler.dyn_into().map_err(|_| not_wired("host"))?;
    let arguments = js_sys::JSON::parse(payload)
        .map_err(|error| CoreError::new("web.payload", format!("{error:?}")))?;
    let promise = handler
        .call2(&JsValue::UNDEFINED, &JsValue::from_str(method), &arguments)
        .map_err(|error| js_error(error))?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| not_wired("host"))?;
    let value = wasm_bindgen_futures::JsFuture::from(promise)
        .await
        .map_err(js_error)?;
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| CoreError::new("web.host_result", error.to_string()))
}

/// Calls a page function that may return a promise, and returns its value (or null).
async fn call_js(name: &str, args: &[JsValue]) -> Result<Value, CoreError> {
    let function =
        Reflect::get(&js_sys::global(), &JsValue::from_str(name)).map_err(|_| not_wired(name))?;
    let function: Function = function.dyn_into().map_err(|_| not_wired(name))?;
    let result = function
        .apply(&JsValue::UNDEFINED, &Array::from_iter(args.iter().cloned()))
        .map_err(js_error)?;
    let value = if let Ok(promise) = result.clone().dyn_into::<Promise>() {
        wasm_bindgen_futures::JsFuture::from(promise)
            .await
            .map_err(js_error)?
    } else {
        result
    };
    Ok(serde_wasm_bindgen::from_value(value).unwrap_or(Value::Null))
}

/// Lets the page host call the same wasm dispatcher the core bridge exposes.
#[wasm_bindgen]
pub async fn rune_dispatch(command: String, payload: JsValue) -> Result<JsValue, JsValue> {
    dispatch_wasm(&command, payload).await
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
