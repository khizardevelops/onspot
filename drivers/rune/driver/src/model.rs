// SPDX-License-Identifier: AGPL-3.0-or-later

//! The driver's portable model: the requests it sends, the replies it folds
//! back, and the small values both the native and web cores share.
//!
//! Nothing here touches a native crate, so a wasm build can use the same app
//! and screens; `core_host` re-exports these names for the native driver.

use std::collections::BTreeMap;

use onspot_app::language::LanguagePlanInput;
use onspot_app::{
    AppSettings, Catalog, InsightsData, LanguagePlan, PracticeSnapshot, UsageSnapshot,
};
use onspot_bridge::BridgeError;
use onspot_bridge::UiEvent;
use onspot_ports::{SpeechPiece, SpeechTrack};
use rune::Waker;
use serde_json::Value;

use crate::data::{DataReply, DataRequest};

/// onspot's product version, as the About screen and the core report it.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The practice take limit, in seconds.
pub const MAX_RECORDING_SECONDS: u32 = 60;

/// A command that failed: a stable code the copy table words, and a
/// diagnostic for logs (never shown to a learner).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct CoreError {
    pub code: String,
    pub message: String,
}

impl CoreError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
        }
    }
}

impl From<BridgeError> for CoreError {
    fn from(error: BridgeError) -> Self {
        Self {
            code: error.code,
            message: error.message,
        }
    }
}

impl From<onspot_ports::CoreError> for CoreError {
    fn from(error: onspot_ports::CoreError) -> Self {
        Self {
            code: error.code,
            message: error.message,
        }
    }
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

/// What every screen needs, read while the app starts.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub settings: AppSettings,
    pub catalog: Catalog,
}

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
    /// Backs up, restores or syncs the learner's data (Settings → Your data).
    Data(DataRequest),
}

/// What the core answers, in request order, and the events it emits.
#[derive(Debug, Clone)]
pub enum Reply {
    /// The web core finished booting with the first snapshot.
    Boot(Result<Box<Snapshot>, CoreError>),
    /// A web request the page host does not answer (yet).
    Failed(Result<(), CoreError>),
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
    LanguagePlan(Result<LanguagePlan, CoreError>),
    LanguageDownload(LanguageDownloadOutcome),
    /// What each step has used and what is left.
    Usage(Result<UsageSnapshot, CoreError>),
    /// How a backup, restore or sync step ended.
    Data(DataReply),
    /// The host asks the window to open a page in the browser (Google's
    /// sign-in, which answers on a loopback address the host listens on).
    OpenPage(String),
    Event(UiEvent),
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
    pub(crate) fn ended(value: Value) -> Self {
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

/// The UI's end of a core, native or web.
pub trait CoreLink {
    /// Queues `request`; its reply arrives through [`CoreLink::drain`].
    fn send(&self, request: Request);
    /// Every reply that landed since the last drain, oldest first.
    fn drain(&self) -> Vec<Reply>;
    /// Lets the core wake the window when a reply lands.
    fn set_waker(&self, waker: Waker);
}
