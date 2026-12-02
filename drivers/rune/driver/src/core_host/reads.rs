// SPDX-License-Identifier: AGPL-3.0-or-later

//! Typed views of the bridge responses the screens read.
//!
//! Commands answer in the bridge's JSON (I3). Where the core's own type can be
//! deserialised (`AppSettings`, `Catalog`, `InsightsData`) the driver reads that
//! type; where the bridge only serialises (`history.list`), a private mirror
//! takes just the fields a screen shows.

use onspot_app::{
    AppSettings, Catalog, InsightsData, LanguagePlan, OfflineReadiness, PracticeSnapshot, Readiness,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::CoreError;

/// The driver-side code for a response that did not have the expected shape.
const UNEXPECTED_RESPONSE: &str = "driver.unexpected_response";

/// One past session as the History screen lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub mode: String,
    /// When the session began (RFC 3339, as stored).
    pub started_at: String,
    /// The studied language's id, when the session saved its setup.
    pub target_language: Option<String>,
    pub take_count: usize,
    pub speaking_seconds: f64,
    /// The first take's transcript, for a one-line preview.
    pub first_transcript: Option<String>,
}

/// Whether the studied language works fully offline: the Processing badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfflineBadge {
    /// Speech-to-text and read-back both run on this device.
    Complete,
    /// No local speech-to-text model exists for the language.
    MissingSpeechModel,
    /// No local read-back voice exists for the language.
    MissingReadBack,
}

/// `settings.load` → the normalised settings document.
pub(super) fn settings(response: Value) -> Result<AppSettings, CoreError> {
    decode_field(response, "settings")
}

/// `settings.patch` → the document after the patch.
pub(super) fn patched_settings(response: Value) -> Result<AppSettings, CoreError> {
    decode_field(response, "settings")
}

/// `language.catalog` → every study and instruction language.
pub(super) fn catalog(response: Value) -> Result<Catalog, CoreError> {
    decode(response)
}

/// `insights.build` → totals and repeated mistakes.
pub(super) fn insights(response: Value) -> Result<InsightsData, CoreError> {
    decode_field(response, "data")
}

/// `history.list` → sessions, newest first, as the core orders them.
pub(super) fn history(response: Value) -> Result<Vec<HistoryEntry>, CoreError> {
    let wire: HistoryWire = decode(response)?;
    Ok(wire.sessions.into_iter().map(HistoryEntry::from).collect())
}

/// Any `practice.*` command → the practice view after it.
pub(super) fn practice_snapshot(response: Value) -> Result<PracticeSnapshot, CoreError> {
    decode_field(response, "snapshot")
}

/// `language.readiness` → the badge the Processing section shows.
pub(super) fn offline_badge(response: Value) -> Result<OfflineBadge, CoreError> {
    let readiness: OfflineReadiness = decode_field(response, "readiness")?;
    let badge = match (&readiness.stt, &readiness.tts) {
        (Readiness::Ready, Readiness::Ready) => OfflineBadge::Complete,
        (Readiness::Blocked { .. }, _) => OfflineBadge::MissingSpeechModel,
        (Readiness::Ready, Readiness::Blocked { .. }) => OfflineBadge::MissingReadBack,
    };
    Ok(badge)
}

/// `language.plan` → the planner's missing bytes and readiness.
pub(super) fn language_plan(response: Value) -> Result<LanguagePlan, CoreError> {
    decode(response)
}

/// `audio.get` → the stored clip's MIME and bytes, or `None` when absent.
pub(super) fn audio_clip(response: Value) -> Result<Option<(String, Vec<u8>)>, CoreError> {
    #[derive(Deserialize)]
    struct Wire {
        asset: Option<Asset>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Asset {
        mime: String,
        data_base64: String,
    }

    let wire: Wire = decode(response)?;
    let Some(asset) = wire.asset else {
        return Ok(None);
    };
    let bytes = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        asset.data_base64,
    )
    .map_err(|error| CoreError::new("driver.audio_decode", error.to_string()))?;
    Ok(Some((asset.mime, bytes)))
}

#[derive(Deserialize)]
struct HistoryWire {
    sessions: Vec<HistorySessionWire>,
}

#[derive(Deserialize)]
struct HistorySessionWire {
    session: SessionWire,
    attempts: Vec<AttemptWire>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionWire {
    id: String,
    title: String,
    mode: String,
    started_at: String,
    setup: Option<SetupWire>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetupWire {
    target_language: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttemptWire {
    transcript: String,
    duration_sec: f64,
}

impl From<HistorySessionWire> for HistoryEntry {
    fn from(wire: HistorySessionWire) -> Self {
        let speaking_seconds = wire
            .attempts
            .iter()
            .map(|attempt| attempt.duration_sec)
            .sum();
        let first_transcript = wire
            .attempts
            .iter()
            .map(|attempt| attempt.transcript.trim())
            .find(|transcript| !transcript.is_empty())
            .map(str::to_owned);

        Self {
            id: wire.session.id,
            title: wire.session.title,
            mode: wire.session.mode,
            started_at: wire.session.started_at,
            target_language: wire.session.setup.map(|setup| setup.target_language),
            take_count: wire.attempts.len(),
            speaking_seconds,
            first_transcript,
        }
    }
}

fn decode<T: DeserializeOwned>(response: Value) -> Result<T, CoreError> {
    serde_json::from_value(response).map_err(|error| unexpected(error.to_string()))
}

fn decode_field<T: DeserializeOwned>(mut response: Value, field: &str) -> Result<T, CoreError> {
    match response.get_mut(field).map(Value::take) {
        Some(value) => decode(value),
        None => Err(unexpected(format!("the response has no `{field}`"))),
    }
}

fn unexpected(message: impl Into<String>) -> CoreError {
    CoreError::new(UNEXPECTED_RESPONSE, message)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_history_session_counts_its_takes_and_previews_the_first_spoken_one() {
        let response = json!({ "sessions": [{
            "session": {
                "id": "s1", "title": "Ma journée", "mode": "exam",
                "startedAt": "2026-11-30T09:00:00Z", "endedAt": null,
                "createdAt": "2026-11-30T09:00:00Z", "updatedAt": "2026-11-30T09:05:00Z",
                "setup": { "targetLanguage": "fr", "instructionLanguage": "en", "ttsMode": "local",
                           "ttsVoice": "", "explanationVoice": "", "targetSpeechPace": 1.0 }
            },
            "attempts": [
                { "id": "a1", "sessionId": "s1", "transcript": "  ", "durationSec": 4.0,
                  "audioKey": null, "createdAt": "2026-11-30T09:01:00Z" },
                { "id": "a2", "sessionId": "s1", "transcript": "Je suis allé", "durationSec": 6.5,
                  "audioKey": null, "createdAt": "2026-11-30T09:02:00Z" }
            ]
        }]});

        let entries = history(response).expect("history decodes");

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].take_count, 2);
        assert_eq!(entries[0].speaking_seconds, 10.5);
        assert_eq!(entries[0].first_transcript.as_deref(), Some("Je suis allé"));
        assert_eq!(entries[0].target_language.as_deref(), Some("fr"));
    }

    #[test]
    fn readiness_reads_as_the_svelte_badge_does() {
        let step = |status: &str| match status {
            "ready" => json!({ "status": "ready" }),
            _ => json!({ "status": "blocked", "reason": "fixture" }),
        };
        let verdict = |stt: &str, tts: &str| {
            json!({ "readiness": {
                "stt": step(stt),
                "tts": step(tts),
                "llm": { "status": "undecided", "reason": "fixture" },
                "complete": false
            }})
        };

        assert_eq!(
            offline_badge(verdict("ready", "ready")).unwrap(),
            OfflineBadge::Complete
        );
        assert_eq!(
            offline_badge(verdict("blocked", "ready")).unwrap(),
            OfflineBadge::MissingSpeechModel
        );
        assert_eq!(
            offline_badge(verdict("ready", "blocked")).unwrap(),
            OfflineBadge::MissingReadBack
        );
    }

    #[test]
    fn a_missing_field_is_an_unexpected_response_not_a_panic() {
        let error = settings(json!({ "rows": [] })).unwrap_err();

        assert_eq!(error.code, UNEXPECTED_RESPONSE);
    }
}
