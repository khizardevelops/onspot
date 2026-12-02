// SPDX-License-Identifier: AGPL-3.0-or-later

//! Language-data download commands and the host installer they call.
//!
//! The core plans and sequences the missing parts; the workers that fetch the
//! bytes stay in the driver behind `language.download_stt`,
//! `language.download_voice` and `language.cancel` host calls. The driver
//! reports progress back through `language.download_progress`, and the core
//! forwards one combined `download_progress` event to the UI.

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use ts_rs::TS;

use onspot_app::{Core, HostRpc, LanguageDownloadSnapshot, LanguagePlanInput, RunLanguageDownload};
use onspot_ports::{
    CancelToken, CoreError, DownloadProgressSink, LanguageDataInstaller, ModelProgress,
};

use crate::commands::serialize;
use crate::error::BridgeError;

pub const LANGUAGE_PLAN: &str = "language.plan";
pub const LANGUAGE_DOWNLOAD: &str = "language.download";
pub const LANGUAGE_CANCEL_DOWNLOAD: &str = "language.cancel_download";
pub const LANGUAGE_DOWNLOAD_PROGRESS: &str = "language.download_progress";
pub const LANGUAGE_READINESS: &str = "language.readiness";

/// `language.download` arguments.
#[derive(Debug, Clone, Deserialize)]
pub struct LanguageDownloadRequest {
    pub input: LanguagePlanInput,
}

/// The download's state when it ends.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(
    export,
    export_to = "../../../drivers/mobile/app/lib/core-client/bindings/"
)]
#[serde(rename_all = "camelCase")]
pub struct LanguageDownloadResponse {
    /// `ready` or `cancelled`; failures reject the command.
    pub status: String,
    /// Combined 0–100 progress.
    pub progress: f32,
    /// What the planner counted as missing when the download started.
    pub pending: onspot_app::PendingBytes,
    /// True only when every required part finished.
    pub ready: bool,
    /// The worker's latest status line.
    pub label: String,
}

impl From<LanguageDownloadSnapshot> for LanguageDownloadResponse {
    fn from(snapshot: LanguageDownloadSnapshot) -> Self {
        Self {
            status: snapshot.status,
            progress: snapshot.progress,
            pending: snapshot.pending,
            ready: snapshot.ready,
            label: snapshot.label,
        }
    }
}

/// `language.download_progress` arguments.
#[derive(Debug, Clone, Deserialize)]
pub struct LanguageProgressRequest {
    pub progress: ModelProgress,
}

/// Whether the progress reading found a running download.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(
    export,
    export_to = "../../../drivers/mobile/app/lib/core-client/bindings/"
)]
#[serde(rename_all = "camelCase")]
pub struct LanguageProgressResponse {
    pub accepted: bool,
}

/// Whether a cancellation request was delivered.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(
    export,
    export_to = "../../../drivers/mobile/app/lib/core-client/bindings/"
)]
#[serde(rename_all = "camelCase")]
pub struct LanguageCancelResponse {
    pub cancelled: bool,
}

/// `language.readiness` arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageReadinessRequest {
    /// The study language, ISO 639-1.
    pub language_id: String,
}

/// The offline-support verdict for one language.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(
    export,
    export_to = "../../../drivers/mobile/app/lib/core-client/bindings/"
)]
#[serde(rename_all = "camelCase")]
pub struct LanguageReadinessResponse {
    pub readiness: onspot_app::OfflineReadiness,
}

/// Runs one language-data command, or returns `None` when it is not ours.
pub async fn dispatch(
    core: &Core,
    command: &str,
    payload: Value,
) -> Option<Result<Value, BridgeError>> {
    let result = match command {
        LANGUAGE_PLAN => plan(payload).and_then(serialize),
        LANGUAGE_DOWNLOAD => download(core, payload).await.and_then(serialize),
        LANGUAGE_CANCEL_DOWNLOAD => cancel(core).await.and_then(serialize),
        LANGUAGE_DOWNLOAD_PROGRESS => progress(core, payload).and_then(serialize),
        LANGUAGE_READINESS => readiness(payload).and_then(serialize),
        _ => return None,
    };
    Some(result)
}

/// The offline-support verdict for a language.
fn readiness(payload: Value) -> Result<LanguageReadinessResponse, BridgeError> {
    let request: LanguageReadinessRequest = parse(LANGUAGE_READINESS, payload)?;
    Ok(LanguageReadinessResponse {
        readiness: onspot_app::offline_readiness(&request.language_id),
    })
}

/// `language.plan` arguments.
#[derive(Debug, Clone, Deserialize)]
pub struct LanguagePlanRequest {
    pub input: LanguagePlanInput,
}

/// Prices the driver's choices against its cache: what is missing, and how much.
fn plan(payload: Value) -> Result<onspot_app::LanguagePlan, BridgeError> {
    let request: LanguagePlanRequest = parse(LANGUAGE_PLAN, payload)?;
    Ok(onspot_app::language::plan_language_data(&request.input))
}

async fn download(core: &Core, payload: Value) -> Result<LanguageDownloadResponse, BridgeError> {
    if core.language_download().is_some() {
        return Err(BridgeError::new(
            "language.download_in_progress",
            "a language-data download is already running",
        ));
    }
    let request: LanguageDownloadRequest = parse(LANGUAGE_DOWNLOAD, payload)?;
    let installer: Arc<dyn LanguageDataInstaller> =
        Arc::new(HostLanguageInstaller::new(core.host_rpc().clone()));
    let session = Arc::new(RunLanguageDownload::new(
        request.input,
        installer,
        core.event_sink(),
    ));
    core.install_language_download(session.clone());

    let result = session.run().await;
    core.remove_language_download();

    result
        .map(LanguageDownloadResponse::from)
        .map_err(core_error)
}

async fn cancel(core: &Core) -> Result<LanguageCancelResponse, BridgeError> {
    core.cancel_language_download();
    // The core cannot reach a Web Worker: ask the driver to tear down whichever
    // fetch is in flight. The waiting download then observes cancellation.
    let installer = HostLanguageInstaller::new(core.host_rpc().clone());
    installer.cancel().await.map_err(core_error)?;
    Ok(LanguageCancelResponse { cancelled: true })
}

fn progress(core: &Core, payload: Value) -> Result<LanguageProgressResponse, BridgeError> {
    let request: LanguageProgressRequest = parse(LANGUAGE_DOWNLOAD_PROGRESS, payload)?;
    core.report_language_download_progress(&request.progress);
    Ok(LanguageProgressResponse {
        accepted: core.language_download().is_some(),
    })
}

fn parse<T: for<'de> Deserialize<'de>>(command: &str, payload: Value) -> Result<T, BridgeError> {
    serde_json::from_value(payload).map_err(|error| BridgeError::invalid_payload(command, error))
}

fn core_error(error: CoreError) -> BridgeError {
    BridgeError::new(&error.code, error.message)
}

/// The driver's worker downloads over host calls.
pub struct HostLanguageInstaller {
    rpc: Arc<HostRpc>,
}

impl HostLanguageInstaller {
    /// Creates the installer over the core's host-call registry.
    pub fn new(rpc: Arc<HostRpc>) -> Self {
        Self { rpc }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[async_trait]
impl LanguageDataInstaller for HostLanguageInstaller {
    async fn download_stt(
        &self,
        language_id: &str,
        progress: &dyn DownloadProgressSink,
        _token: &CancelToken,
    ) -> Result<(), CoreError> {
        // Progress arrives out of band through `language.download_progress`
        // while this host call is waiting, so the sink is unused here.
        let _ = progress;
        call(
            &self.rpc,
            "language.download_stt",
            json!({ "languageId": language_id }),
        )
        .await
    }

    async fn download_voice(
        &self,
        voice_id: &str,
        progress: &dyn DownloadProgressSink,
        _token: &CancelToken,
    ) -> Result<(), CoreError> {
        let _ = progress;
        call(
            &self.rpc,
            "language.download_voice",
            json!({ "voiceId": voice_id }),
        )
        .await
    }

    async fn cancel(&self) -> Result<(), CoreError> {
        call(&self.rpc, "language.cancel", json!({})).await
    }
}

#[cfg(target_arch = "wasm32")]
#[async_trait(?Send)]
impl LanguageDataInstaller for HostLanguageInstaller {
    async fn download_stt(
        &self,
        language_id: &str,
        progress: &dyn DownloadProgressSink,
        _token: &CancelToken,
    ) -> Result<(), CoreError> {
        let _ = progress;
        call(
            &self.rpc,
            "language.download_stt",
            json!({ "languageId": language_id }),
        )
        .await
    }

    async fn download_voice(
        &self,
        voice_id: &str,
        progress: &dyn DownloadProgressSink,
        _token: &CancelToken,
    ) -> Result<(), CoreError> {
        let _ = progress;
        call(
            &self.rpc,
            "language.download_voice",
            json!({ "voiceId": voice_id }),
        )
        .await
    }

    async fn cancel(&self) -> Result<(), CoreError> {
        call(&self.rpc, "language.cancel", json!({})).await
    }
}

async fn call(rpc: &HostRpc, method: &str, payload: Value) -> Result<(), CoreError> {
    rpc.call(method, payload).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use onspot_app::CoreConfig;

    #[test]
    fn readiness_dispatch_reports_french_and_persian() {
        let core = Core::new(CoreConfig {
            app_version: String::from("0.2.4"),
        });
        let french = futures::executor::block_on(dispatch(
            &core,
            LANGUAGE_READINESS,
            json!({ "languageId": "fr" }),
        ))
        .expect("readiness is handled")
        .expect("readiness for fr succeeds");
        assert_eq!(french["readiness"]["stt"]["status"], "ready");
        assert_eq!(french["readiness"]["tts"]["status"], "ready");

        let persian = futures::executor::block_on(dispatch(
            &core,
            LANGUAGE_READINESS,
            json!({ "languageId": "fa" }),
        ))
        .expect("readiness is handled")
        .expect("readiness for fa succeeds");
        assert_eq!(persian["readiness"]["stt"]["status"], "blocked");
        assert_eq!(persian["readiness"]["complete"], false);
    }

    #[test]
    fn readiness_dispatch_rejects_an_unknown_language() {
        let core = Core::new(CoreConfig {
            app_version: String::from("0.2.4"),
        });
        let response = futures::executor::block_on(dispatch(
            &core,
            LANGUAGE_READINESS,
            json!({ "languageId": "xx" }),
        ))
        .expect("readiness is handled")
        .expect("readiness for an unknown language succeeds");
        assert_eq!(response["readiness"]["stt"]["status"], "blocked");
        assert_eq!(response["readiness"]["complete"], false);
    }

    #[test]
    fn plan_dispatch_prices_missing_parts_and_is_ready_when_installed() {
        let core = Core::new(CoreConfig {
            app_version: String::from("0.2.4"),
        });
        let missing = json!({ "input": {
            "languageId": "fr",
            "instructionLanguageId": "en",
            "native": true,
            "required": { "stt": true, "voice": true, "explanationVoice": false },
            "installed": { "stt": false, "voice": false, "explanationVoice": false },
            "voiceId": "supertonic-fr-f1"
        }});
        let plan = futures::executor::block_on(dispatch(&core, LANGUAGE_PLAN, missing))
            .expect("plan is handled")
            .expect("planning succeeds");
        assert_eq!(plan["ready"], false);
        assert!(plan["pending"]["stt"].as_u64().unwrap() > 0);
        assert!(plan["pending"]["voice"].as_u64().unwrap() > 0);

        let installed = json!({ "input": {
            "languageId": "fr",
            "instructionLanguageId": "en",
            "native": true,
            "required": { "stt": true, "voice": true, "explanationVoice": false },
            "installed": { "stt": true, "voice": true, "explanationVoice": false },
            "voiceId": "supertonic-fr-f1"
        }});
        let ready = futures::executor::block_on(dispatch(&core, LANGUAGE_PLAN, installed))
            .expect("plan is handled")
            .expect("planning succeeds");
        assert_eq!(ready["ready"], true);
        assert_eq!(ready["pending"]["storage"], 0);
    }

    #[test]
    fn download_response_keeps_the_snapshot_fields() {
        let response = LanguageDownloadResponse::from(LanguageDownloadSnapshot {
            status: String::from("ready"),
            progress: 100.0,
            pending: onspot_app::PendingBytes {
                stt: 0,
                voice: 0,
                explanation_voice: 0,
                storage: 0,
                transfer: 0,
            },
            ready: true,
            label: String::from("done"),
        });
        assert_eq!(response.status, "ready");
        assert!(response.ready);
        assert_eq!(response.progress, 100.0);
    }
}
