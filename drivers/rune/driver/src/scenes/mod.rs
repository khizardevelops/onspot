// SPDX-License-Identifier: AGPL-3.0-or-later

//! Named states for headless snapshots (`--snap out.png --scene history`).
//!
//! A headless run boots the core over an in-memory database (fresh defaults,
//! no history), so every scene starts the same on every machine. A scene then
//! detaches from the core ([`still`]) and puts fixture data in the state, so no
//! reply landing a frame later can replace what the snapshot shows.

mod sample_session;

use std::collections::BTreeMap;

use onspot_app::insights::InsightsTotals;
use onspot_app::{
    InsightsData, Pattern, PracticePhase, PracticeSnapshot, RemoteFile, SyncComparison,
};
use serde_json::json;

use crate::app::{
    LanguageData, LanguageDataStatus, LanguageParts, Loaded, PendingBytes, Screen, State,
};
use crate::data::sync::{SyncPanel, WEBDAV, WEBDAV_PASSWORD_SLOT, WEBDAV_USERNAME_SLOT};
use crate::data::{Outcome, RestoreStep};
use crate::model::{CoreError, HistoryEntry, OfflineBadge};

/// A named change to the booted state.
pub type Scene = (&'static str, fn(&mut State));

/// Every scene, by name.
pub const SCENES: &[Scene] = &[
    ("practice", practice),
    ("practice-session", practice_session),
    ("practice-recording", practice_recording),
    ("practice-checking", practice_checking),
    ("practice-needs-key", practice_needs_key),
    ("practice-downloading", practice_downloading),
    ("settings", settings),
    ("settings-cloud", settings_cloud),
    ("settings-cloud-openai", settings_cloud_openai),
    ("settings-downloads", settings_downloads),
    ("settings-picker-open", settings_picker_open),
    ("settings-notice", settings_notice),
    ("settings-data", settings_data),
    ("settings-sync", settings_sync),
    ("settings-scale", settings_scale),
    ("history", history),
    ("history-empty", history_empty),
    ("insights", insights),
    ("insights-empty", insights_empty),
    ("about", about),
    ("boot-failed", boot_failed),
];

/// Detaches the scene from the core: its fixtures stay as set. Setup then
/// waits for the paper, so the snapshot shows it.
fn still(state: &mut State) {
    state.core = None;
    state.still = true;
}

/// A Groq key is stored (the scene's key status, not a real key).
fn with_key(state: &mut State) {
    state.key_status = BTreeMap::from([(String::from("groq"), true)]);
}

/// The local speech data is installed, so no download sheet or row appears.
fn with_language_data_ready(state: &mut State) {
    state.language_data = LanguageData {
        language_id: String::from("fr"),
        required: LanguageParts {
            stt: true,
            voice: true,
            explanation_voice: false,
        },
        installed: LanguageParts {
            stt: true,
            voice: true,
            explanation_voice: false,
        },
        status: LanguageDataStatus::Ready,
        label: String::from("Language data installed."),
        ..LanguageData::default()
    };
}

/// The usage snapshot a settled Settings shows (fixture meters, no network).
fn with_usage(state: &mut State) {
    let snapshot = json!({
        "services": [
            {
                "capability": "Speech-to-text", "provider": "Whisper", "subject": "this device",
                "scope": "device", "models": [], "meters": [], "estimate": null,
                "notes": ["Runs on this device."], "warnings": [], "balance": null,
                "dashboard": null, "loading": false, "error": null
            },
            {
                "capability": "LLM", "provider": "Groq", "subject": "Free-plan limits",
                "scope": "model",
                "models": [{
                    "model": "openai/gpt-oss-120b", "label": "GPT-OSS 120B", "inUse": true,
                    "meters": [{
                        "label": "Requests today", "unit": "requests", "used": 120.0,
                        "limit": 1000.0, "usedSource": "counted", "limitSource": "published",
                        "observedAt": null, "resetsAt": null, "span": "today", "period": "today"
                    }],
                    "estimate": "Enough for about 8 more takes today.",
                    "notes": [], "warnings": []
                }],
                "meters": [], "estimate": null, "notes": [], "warnings": [], "balance": null,
                "dashboard": { "label": "Groq limits", "url": "https://console.groq.com/settings/limits" },
                "loading": false, "error": null
            },
            {
                "capability": "Text-to-speech", "provider": "Piper", "subject": "this device",
                "scope": "device", "models": [], "meters": [], "estimate": null,
                "notes": [], "warnings": [], "balance": null, "dashboard": null,
                "loading": false, "error": null
            }
        ],
        "warnings": [], "accountsLoading": false, "accountsReadAt": null
    });
    state.usage = Loaded::Ready(serde_json::from_value(snapshot).expect("usage fixture"));
}

fn practice(state: &mut State) {
    still(state);
    with_key(state);
    with_language_data_ready(state);
    state.screen = Screen::Practice;
    state.practice = Some(fixture_practice(PracticePhase::Idle, true));
}

/// The Svelte sample session (two judged takes), for comparing the drivers.
fn practice_session(state: &mut State) {
    still(state);
    with_key(state);
    with_language_data_ready(state);
    state.screen = Screen::Practice;
    state.practice = Some(sample_session::snapshot());
}

fn practice_recording(state: &mut State) {
    still(state);
    with_key(state);
    with_language_data_ready(state);
    state.screen = Screen::Practice;
    let mut snapshot = fixture_practice(PracticePhase::Recording, false);
    snapshot.elapsed_seconds = 12.4;
    state.practice = Some(snapshot);
    state.level = 0.62;
}

fn practice_checking(state: &mut State) {
    still(state);
    with_key(state);
    with_language_data_ready(state);
    state.screen = Screen::Practice;
    let mut snapshot = fixture_practice(PracticePhase::Evaluating, false);
    snapshot.status_text = String::from("Checking what you said…");
    state.practice = Some(snapshot);
}

fn practice_needs_key(state: &mut State) {
    still(state);
    with_language_data_ready(state);
    state.screen = Screen::Practice;
    state.practice = Some(fixture_practice(PracticePhase::Idle, false));
}

/// A session on its first prompt, with one judged take when `with_take`.
fn fixture_practice(phase: PracticePhase, with_take: bool) -> PracticeSnapshot {
    let take = json!({
        "attempt": {
            "id": "a1", "sessionId": "s1", "promptId": "p1",
            "promptText": "Racontez votre dernier week-end.",
            "transcript": "Le week-end dernier je suis allé à la montagne avec mes amis et nous avons marché beaucoup.",
            "correctedText": "Le week-end dernier, je suis allé à la montagne avec mes amis et nous avons beaucoup marché.",
            "translation": null, "translations": null, "ttsVoice": null,
            "explanation": "Très bien ! You said <wrong>marché beaucoup</wrong>; with the passé composé say <right>beaucoup marché</right>. <key>Beaucoup</key> goes before the participle.",
            "followUp": { "question": "Qu'avez-vous vu là-haut ?", "translation": "What did you see up there?" },
            "wordGlosses": null, "durationSec": 23.0, "wordCount": 18, "audioKey": "attempt:a1",
            "createdAt": "2026-12-01T09:00:00Z", "updatedAt": "2026-12-01T09:00:30Z"
        },
        "corrections": [{
            "id": "c1", "attemptId": "a1", "category": "grammar", "severity": "warning",
            "label": "Adverb placement", "original": "marché beaucoup", "replacement": "beaucoup marché",
            "replacementTranslation": null, "start": null, "end": null,
            "explanation": "With the passé composé, short adverbs go before the past participle.",
            "speakText": null, "examStatus": null, "formalAlternatives": [], "sortOrder": 0,
            "createdAt": "2026-12-01T09:00:30Z", "title": "Adverb placement"
        }]
    });
    let snapshot = json!({
        "phase": "idle",
        "prompt": {
            "id": "p1", "title": "Le week-end",
            "text": "Racontez votre dernier week-end : où êtes-vous allé, avec qui, et qu'avez-vous fait ?",
            "englishFallback": false
        },
        "mode": "exam", "elapsedSeconds": 0.0, "level": 0.0, "progress": null, "statusText": "",
        "error": null, "sessionId": "s1",
        "attempts": if with_take { vec![take] } else { Vec::new() },
        "activeAttemptId": null, "explanationAudioAvailable": true
    });
    let mut snapshot: PracticeSnapshot =
        serde_json::from_value(snapshot).expect("the practice fixture is a snapshot");
    snapshot.phase = phase;
    snapshot
}

fn settings_downloads(state: &mut State) {
    still(state);
    with_usage(state);
    state.screen = Screen::Settings;
    state.offline_badge = Some(OfflineBadge::MissingReadBack);
    state.language_data = LanguageData {
        language_id: String::from("fr"),
        required: LanguageParts {
            stt: true,
            voice: true,
            explanation_voice: false,
        },
        pending: PendingBytes {
            stt: 181_000_000,
            voice: 145_000_000,
            explanation_voice: 0,
            storage: 326_000_000,
            transfer: 326_000_000,
        },
        status: LanguageDataStatus::Missing,
        label: String::from("Download it once to practise offline"),
        ..LanguageData::default()
    };
}

fn practice_downloading(state: &mut State) {
    still(state);
    with_key(state);
    state.screen = Screen::Practice;
    state.practice = Some(fixture_practice(PracticePhase::Idle, false));
    state.language_data = LanguageData {
        language_id: String::from("fr"),
        required: LanguageParts {
            stt: true,
            voice: true,
            explanation_voice: false,
        },
        progress: 46.0,
        status: LanguageDataStatus::Downloading,
        label: String::from("Downloading 150 / 326 MB"),
        ..LanguageData::default()
    };
}

fn settings(state: &mut State) {
    still(state);
    with_language_data_ready(state);
    with_usage(state);
    state.screen = Screen::Settings;
    // The readiness answer arrives a frame after boot; a snapshot shows it settled.
    state.offline_badge = Some(OfflineBadge::Complete);
}

fn settings_cloud(state: &mut State) {
    settings(state);
    state.settings.tts_mode = String::from("cloud");
    state.settings.tts_cloud_provider = String::from("elevenlabs");
    state.sync_setting_drafts();
}

fn settings_cloud_openai(state: &mut State) {
    settings_cloud(state);
    state.settings.tts_cloud_provider = String::from("openai");
    state.sync_setting_drafts();
}

/// Your data mid-way: a backup just saved, a restore waiting for its answer.
/// The section sits at the bottom; `snapshots.sh` renders this scene tall.
fn settings_data(state: &mut State) {
    settings(state);
    state.data.backup.outcome = Some(Outcome::Done(String::from(
        "Saved onspot-backup-2026-12-03.sqlite",
    )));
    state.data.restore.step = RestoreStep::Staged {
        file_name: String::from("onspot-backup-2026-11-30.sqlite"),
    };
}

/// Cloud sync to a WebDAV folder whose backup changed on both sides: the
/// learner picks the copy to keep. Rendered tall, like `settings-data`.
fn settings_sync(state: &mut State) {
    settings(state);
    state.settings.sync_provider = String::from(WEBDAV);
    state.settings.webdav_url = String::from("https://cloud.example.com/remote.php/dav/files/ana");
    state.settings.webdav_path = String::from("/onspot/onspot.sqlite");
    state.sync_setting_drafts();
    for slot in [WEBDAV_USERNAME_SLOT, WEBDAV_PASSWORD_SLOT] {
        state.key_status.insert(slot.to_owned(), true);
    }
    state.data.sync = SyncPanel {
        provider: String::from(WEBDAV),
        account: Some(String::from("cloud.example.com")),
        last_synced_at: Some(String::from("2026-11-28T18:20:00Z")),
        conflict: Some(SyncComparison {
            local_revision: 14,
            synced_revision: Some(11),
            local_size: Some(2_621_440),
            remote: Some(RemoteFile {
                id: String::from("/onspot/onspot.sqlite"),
                name: String::from("onspot.sqlite"),
                modified_at: String::from("2026-12-02T08:05:00Z"),
                etag: String::from("v7"),
                size: Some(3_145_728),
            }),
            last_synced_at: Some(String::from("2026-11-28T18:20:00Z")),
            has_local_changes: true,
            has_remote_changes: true,
        }),
        ..SyncPanel::default()
    };
}

/// The whole app at 125%: the picture shows Settings reading larger, and
/// the tree holds the scale's section (below the fold) with its Reset.
fn settings_scale(state: &mut State) {
    settings(state);
    state.set_ui_zoom(1.25);
}

fn settings_picker_open(state: &mut State) {
    settings(state);
    state.open_picker = Some("pick-study-language");
}

fn settings_notice(state: &mut State) {
    settings(state);
    state.notice = Some(CoreError::new(
        "storage.failed",
        "fixture: the disk is full",
    ));
}

fn history(state: &mut State) {
    still(state);
    state.screen = Screen::History;
    state.history = Loaded::Ready(fixture_history());
}

fn history_empty(state: &mut State) {
    still(state);
    state.screen = Screen::History;
    state.history = Loaded::Ready(Vec::new());
}

fn insights(state: &mut State) {
    still(state);
    state.screen = Screen::Insights;
    state.insights = Loaded::Ready(fixture_insights());
}

fn insights_empty(state: &mut State) {
    still(state);
    state.screen = Screen::Insights;
    state.insights = Loaded::Ready(InsightsData {
        totals: totals(0, 0, 0, 0.0),
        patterns: Vec::new(),
    });
}

fn about(state: &mut State) {
    still(state);
    state.screen = Screen::About;
}

fn boot_failed(state: &mut State) {
    *state = State::failed(CoreError::new(
        "storage.migration_failed",
        "fixture: schema 99 is newer than this build",
    ));
}

fn fixture_history() -> Vec<HistoryEntry> {
    let entry = |id: &str,
                 title: &str,
                 mode: &str,
                 day: &str,
                 takes: usize,
                 seconds: f64,
                 first: Option<&str>| {
        HistoryEntry {
            id: id.to_owned(),
            title: title.to_owned(),
            mode: mode.to_owned(),
            started_at: format!("{day}T09:00:00Z"),
            target_language: Some(String::from("fr")),
            take_count: takes,
            speaking_seconds: seconds,
            first_transcript: first.map(str::to_owned),
        }
    };
    vec![
        entry(
            "s3",
            "Un week-end à la montagne",
            "exam",
            "2026-11-30",
            3,
            164.0,
            Some(
                "Le week-end dernier, je suis allé à la montagne avec mes amis. Nous avons marché pendant des heures et le paysage était magnifique, même s'il faisait très froid le matin.",
            ),
        ),
        entry(
            "s2",
            "Mon plat préféré",
            "casual",
            "2026-11-28",
            1,
            48.0,
            Some("Mon plat préféré, c'est la ratatouille de ma grand-mère."),
        ),
        entry("s1", "Free talk", "freeflow", "2026-11-25", 2, 95.0, None),
    ]
}

fn fixture_insights() -> InsightsData {
    let pattern =
        |key: &str, label: &str, category: &str, severity: &str, count: u64, sessions: &[&str]| {
            Pattern {
                key: key.to_owned(),
                label: label.to_owned(),
                category: category.to_owned(),
                severity: severity.to_owned(),
                count,
                session_ids: sessions.iter().map(|id| (*id).to_owned()).collect(),
                occurrences: Vec::new(),
            }
        };
    InsightsData {
        totals: totals(3, 6, 412, 307.0),
        patterns: vec![
            pattern(
                "grammar|agreement",
                "Past participle agreement with être",
                "grammar",
                "error",
                4,
                &["s1", "s3"],
            ),
            pattern(
                "filler|euh",
                "Filler “euh” between clauses",
                "filler",
                "warning",
                3,
                &["s1", "s2"],
            ),
            pattern(
                "grammar|subjunctive",
                "Subjunctive after “il faut que”",
                "grammar",
                "suggestion",
                2,
                &["s3"],
            ),
        ],
    }
}

fn totals(sessions: u64, attempts: u64, words: i64, speaking_seconds: f64) -> InsightsTotals {
    InsightsTotals {
        sessions,
        attempts,
        words,
        speaking_seconds,
        errors: if attempts > 0 { 5 } else { 0 },
        warnings: if attempts > 0 { 3 } else { 0 },
        suggestions: if attempts > 0 { 4 } else { 0 },
    }
}
