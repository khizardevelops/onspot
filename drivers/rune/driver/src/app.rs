// SPDX-License-Identifier: AGPL-3.0-or-later

//! The app: its state, how the core's replies fold into it, and the frame
//! around the screens (the bar across the top of each, as in the Svelte app).

use std::collections::{BTreeMap, BTreeSet};

use std::time::Duration;

use onspot_app::language;
use onspot_app::language::LanguagePlanInput;
use onspot_app::{
    AppSettings, InsightsData, PracticePhase, PracticeSnapshot, UiEvent, UsageSnapshot,
    UsageWarning,
};
pub use onspot_bridge::practice::{
    PRACTICE_CANCEL_RECORDING as CANCEL_RECORDING, PRACTICE_NEW_SESSION as NEW_SESSION,
    PRACTICE_NEXT_PROMPT as NEXT_PROMPT, PRACTICE_OPEN_SESSION as OPEN_SESSION,
    PRACTICE_START_RECORDING as START_RECORDING, PRACTICE_STOP_AND_ANALYZE as STOP_AND_ANALYZE,
    PRACTICE_TICK as TICK,
};
use onspot_ports::{EngineMode, SpeechPiece, SpeechTrack};

/// How often a recording's clock is advanced (the core's own timer tick).
const TICK_INTERVAL: Duration = Duration::from_millis(250);
use rune::{AppSpec, Cx, El, Key, KeyEvent, TextEdit, Tx, Waker, col};

use crate::desk::{Accent, Appearance, Paper};
use rune::ImageCache;
use serde_json::Value;

#[cfg(not(target_arch = "wasm32"))]
use crate::core_host::{self, DatabaseLocation};
use crate::data::DataPanel;
#[cfg(not(target_arch = "wasm32"))]
use crate::device::PrefsHome;
use crate::device::{DEFAULT_UI_ZOOM, DevicePrefs};
use crate::languages::LanguageChoices;
use crate::model::{
    CoreError, CoreLink, HistoryEntry, LanguageDownloadOutcome, OfflineBadge, Reply, Request,
    Snapshot,
};
use crate::theme::{self, Theme};
use crate::{scenes, views};

/// The window's title.
pub const APP_NAME: &str = "onspot";

/// The window's first size, in points.
pub const WINDOW_SIZE: (f32, f32) = (960.0, 680.0);

/// The app's screens, in the navigation's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Practice,
    Settings,
    History,
    Insights,
    About,
}

impl Screen {
    pub const ALL: [Self; 5] = [
        Self::Practice,
        Self::Settings,
        Self::History,
        Self::Insights,
        Self::About,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Practice => "Practice",
            Self::Settings => "Settings",
            Self::History => "History",
            Self::Insights => "Insights",
            Self::About => "About",
        }
    }

    /// The navigation key's key, for scripts and tests.
    pub fn key(self) -> &'static str {
        match self {
            Self::Practice => "screen-practice",
            Self::Settings => "screen-settings",
            Self::History => "screen-history",
            Self::Insights => "screen-insights",
            Self::About => "screen-about",
        }
    }

    /// The screen Ctrl/Cmd + `digit` opens (1 to 5, in the navigation's order).
    fn for_digit(digit: char) -> Option<Self> {
        let index = digit.to_digit(10)?.checked_sub(1)?;
        Self::ALL.get(usize::try_from(index).ok()?).copied()
    }
}

/// What a screen that reads from the core has to show.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Loaded<T> {
    #[default]
    Loading,
    Ready(T),
    Failed(CoreError),
}

impl<T> From<Result<T, CoreError>> for Loaded<T> {
    fn from(result: Result<T, CoreError>) -> Self {
        match result {
            Ok(value) => Self::Ready(value),
            Err(error) => Self::Failed(error),
        }
    }
}

/// Everything the window shows.
#[derive(Default)]
pub struct State {
    pub screen: Screen,
    /// The core thread; `None` when boot failed.
    pub core: Option<Box<dyn CoreLink>>,
    /// Why boot failed, shown in place of every screen.
    pub boot_error: Option<CoreError>,
    pub settings: AppSettings,
    pub languages: LanguageChoices,
    /// Whether the studied language works fully offline; `None` until the core answers.
    pub offline_badge: Option<OfflineBadge>,
    pub history: Loaded<Vec<HistoryEntry>>,
    pub history_query: TextEdit,
    /// The session being renamed, and its title draft.
    pub history_rename: Option<(String, TextEdit)>,
    /// The session waiting for delete confirmation.
    pub history_delete: Option<String>,
    pub insights: Loaded<InsightsData>,
    /// The pop-up list that is open, by its key; one at a time.
    pub open_picker: Option<&'static str>,
    /// The last write that failed, until the learner dismisses it.
    pub notice: Option<CoreError>,
    /// A settings reload is in flight after a failed settings reply, so a
    /// failing read is not retried in a loop.
    settings_reloading: bool,
    /// Settings writes this window sent that have not answered yet. The core
    /// reports every change; while one of ours is in flight, its reply
    /// already carries the stored settings.
    settings_writes_in_flight: usize,
    /// The practice loop as the core last described it; `None` until configured.
    pub practice: Option<PracticeSnapshot>,
    /// The live microphone level while a take records, 0–1.
    pub level: f32,
    /// Which API key slots hold a key (never the keys).
    pub key_status: BTreeMap<String, bool>,
    /// Keys being typed in Settings, by slot, until saved.
    pub key_drafts: BTreeMap<&'static str, TextEdit>,
    /// Settings text fields being typed in, by camelCase field, until committed.
    pub setting_drafts: BTreeMap<&'static str, TextEdit>,
    /// The fields above the learner has typed in but not committed.
    pub setting_dirty: BTreeSet<&'static str>,
    /// The languages the practice loop was last started in.
    pub practice_languages: Option<(String, String)>,
    /// The loop has been started once (a later language change opens a new session).
    pub practice_languages_seen: bool,
    /// When the last `practice.tick` went out (poll's clock).
    pub last_tick: Option<f64>,
    /// The language data on this device, as the core's planner priced it (R4, slice 2).
    pub language_data: LanguageData,
    /// What each step of the setup has used and what is left (R4).
    pub usage: Loaded<UsageSnapshot>,
    /// Backups, restore and cloud sync (Settings → Your data, Cloud sync).
    pub data: DataPanel,
    /// A page the host asked to open in the browser (Google's sign-in),
    /// opened on the next frame: only a frame can reach the system.
    pub page_to_open: Option<String>,
    /// What this device keeps for itself (the interface scale).
    pub device: DevicePrefs,
    /// The scale a slider drag has reached, applied when the drag ends: a
    /// scale applied mid-drag would move the slider out from under the pointer.
    pub ui_zoom_preview: Option<f32>,
    /// Decodes the app's images; kept so their handles stay shared.
    pub images: Option<ImageCache>,
    /// The page and the card stock (see `desk::paper`); `None` until setup.
    pub paper: Option<Paper>,
    /// The Practice screen's own memory (folded sections, filters).
    pub session: views::session::SessionUi,
    /// A headless scene's fixtures, detached from the core (`scenes::still`):
    /// setup waits for the paper so the snapshot shows it.
    pub still: bool,
}

/// The local speech data for the studied language: what the current
/// processing choices need, what this machine already holds, and what the
/// core's planner priced the rest at.
///
/// The progress figure is the core's own (`download_progress`): the download
/// session folds the recognizer's and a voice's byte streams into one 0–100
/// number, so the screen never adds up workers itself.
#[derive(Debug, Clone, PartialEq)]
pub struct LanguageData {
    /// The study language this check priced (`""` until the first check lands).
    pub language_id: String,
    /// The parts the processing choices require.
    pub required: LanguageParts,
    /// The required parts already on this device.
    pub installed: LanguageParts,
    /// Bytes still to fetch, by part (the storage a missing part adds).
    pub pending: PendingBytes,
    /// 0–100 while a download runs.
    pub progress: f32,
    /// The core (or the worker) status line under the progress bar.
    pub label: String,
    pub status: LanguageDataStatus,
    pub error: Option<String>,
}

impl Default for LanguageData {
    fn default() -> Self {
        Self {
            language_id: String::new(),
            required: LanguageParts::default(),
            installed: LanguageParts::default(),
            pending: PendingBytes::default(),
            progress: 0.0,
            label: String::new(),
            status: LanguageDataStatus::default(),
            error: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LanguageDataStatus {
    /// The check went out; the plan is one core command away.
    #[default]
    Checking,
    /// Nothing the current choices need is missing.
    Ready,
    /// Required parts are missing; the loader offers them.
    Missing,
    Downloading,
    /// The learner stopped it; the loader is back to offering the rest.
    Cancelled,
    /// The download failed; `error` says why.
    Failed,
}

/// Which per-capability steps the learner's processing choices run on this device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LanguageParts {
    pub stt: bool,
    pub voice: bool,
    pub explanation_voice: bool,
}

/// Bytes still to download for the required parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PendingBytes {
    /// Required Whisper weights; 0 when not required or already cached.
    pub stt: u32,
    /// Required voice assets; 0 when not required or already cached.
    pub voice: u32,
    /// The chosen explanation voice; 0 when not chosen or already cached.
    pub explanation_voice: u32,
    /// Extra storage the missing parts take on this device.
    pub storage: u32,
    /// What downloading the missing parts costs over the network.
    pub transfer: u32,
}

impl State {
    /// Boots the core over this run's database: the learner's own file in a
    /// window, a throwaway one in a headless run (snapshots, scripts).
    pub fn boot() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let headless = rune::tooling::headless_run().is_some();
            Self::boot_at(&DatabaseLocation::resolve(rune::extra_args(), headless))
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::boot_state()
        }
    }

    /// Boots the core over the database at `location`; this device's own
    /// preferences sit beside it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn boot_at(location: &DatabaseLocation) -> Self {
        let mut state = match core_host::boot(location) {
            Ok((client, snapshot)) => Self::booted(client, snapshot),
            Err(error) => {
                eprintln!("[onspot-rune] boot failed ({location:?}): {error}");
                Self::failed(error)
            }
        };
        if let Some(database) = location.file() {
            state.device = DevicePrefs::load(PrefsHome::beside(database));
        }
        state
    }

    pub fn booted(client: impl CoreLink + 'static, snapshot: Snapshot) -> Self {
        let mut state = Self {
            core: Some(Box::new(client)),
            languages: LanguageChoices::from_catalog(&snapshot.catalog),
            settings: snapshot.settings,
            ..Self::default()
        };
        // History and insights load when their screen opens (`State::show`).
        state.send(Request::LoadOfflineBadge {
            language_id: state.settings.target_language.clone(),
        });
        state.send(Request::LoadKeyStatus);
        state.sync_setting_drafts();
        state.refresh_usage();
        state.check_language_data();
        state.follow_languages();
        state
    }

    /// Seeds the Settings text fields from the stored settings; a field the
    /// learner is still typing in keeps what they typed.
    pub(crate) fn sync_setting_drafts(&mut self) {
        let settings = self.settings.clone();
        let values = [
            ("elevenLabsModel", settings.eleven_labs_model.as_str()),
            ("elevenLabsVoiceId", settings.eleven_labs_voice_id.as_str()),
            ("ttsApiBaseUrl", settings.tts_api_base_url.as_str()),
            ("ttsApiModel", settings.tts_api_model.as_str()),
            ("ttsApiVoice", settings.tts_api_voice.as_str()),
            ("webdavUrl", settings.webdav_url.as_str()),
            ("webdavPath", settings.webdav_path.as_str()),
        ];
        for (field, value) in values {
            if !self.setting_dirty.contains(field) {
                self.setting_drafts
                    .insert(field, TextEdit::new(value.to_owned()));
            }
        }
    }

    /// The draft of one Settings text field, marked as being edited.
    pub fn edit_setting_text(&mut self, field: &'static str) -> &mut TextEdit {
        self.setting_dirty.insert(field);
        self.setting_drafts.entry(field).or_default()
    }

    /// Stores what was typed in one Settings text field.
    pub fn commit_setting_text(&mut self, field: &'static str) {
        self.setting_dirty.remove(field);
        let value = self
            .setting_drafts
            .get(field)
            .map(|draft| draft.text.clone())
            .unwrap_or_default();
        self.change_setting(field, Value::from(value));
    }

    /// Hands the practice loop the current settings (and, through the host,
    /// the key the endpoint needs).
    pub fn configure_practice(&self) {
        self.send(Request::ConfigurePractice(Box::new(self.settings.clone())));
    }

    /// Re-reads what each step has used, including the account probes the
    /// driver performs before the core prices them.
    pub fn refresh_usage(&self) {
        self.send(Request::LoadUsage {
            settings: Box::new(self.settings.clone()),
        });
    }

    /// Usage problems worth telling the learner before the next take, most
    /// urgent first.
    pub fn usage_warnings(&self) -> &[UsageWarning] {
        match &self.usage {
            Loaded::Ready(snapshot) => &snapshot.warnings,
            _ => &[],
        }
    }

    /// Runs one `practice.*` command.
    pub fn practice_command(&mut self, command: &'static str) {
        if command == START_RECORDING {
            self.last_tick = None;
        }
        self.send(Request::Practice {
            command,
            payload: Value::Null,
        });
    }

    /// Whether a take can be judged: the endpoint's key is stored, or a local
    /// or custom server is set (the core's `is_configured`, from key status).
    /// Light or dark: the learner's choice on this device, else the system's.
    pub fn appearance(&self, cx: &Cx<State>) -> Appearance {
        self.device.appearance().unwrap_or(if cx.system_dark() {
            Appearance::Dark
        } else {
            Appearance::Light
        })
    }

    /// The session mode's accent (`<html data-mode>`): Exam's red pen, or
    /// the app's aqua. Before a session exists, the default mode's.
    pub fn accent(&self) -> Accent {
        let mode = self
            .practice
            .as_ref()
            .map_or(self.settings.mode.as_str(), |practice| {
                practice.mode.as_str()
            });
        if mode == "exam" {
            Accent::Exam
        } else {
            Accent::Casual
        }
    }

    pub fn llm_ready(&self) -> bool {
        let settings = &self.settings;
        if settings.correction_mode == "local" {
            return !settings.local_llm_url.trim().is_empty()
                && !settings.local_llm_model.trim().is_empty();
        }
        match settings.llm_provider.as_str() {
            "groq" | "deepseek" => self
                .key_status
                .get(&settings.llm_provider)
                .copied()
                .unwrap_or(false),
            _ => {
                !settings.custom_base_url.trim().is_empty()
                    && !settings.custom_model.trim().is_empty()
            }
        }
    }

    /// Reads one track of a take aloud: what was said, the corrected text, the
    /// explanation or the follow-up, each in its own language's voice.
    pub fn speak_track(&self, attempt_id: &str, kind: &str) {
        let Some(take) = self.practice.as_ref().and_then(|practice| {
            practice
                .attempts
                .iter()
                .find(|take| take.attempt.id == attempt_id)
        }) else {
            return;
        };
        let attempt = &take.attempt;
        let settings = &self.settings;
        let (text, language, voice, track) = match kind {
            "said" => (
                Some(attempt.transcript.clone()),
                settings.target_language.clone(),
                settings.tts_voice.clone(),
                SpeechTrack::Said,
            ),
            "explanation" => (
                attempt
                    .explanation
                    .as_deref()
                    .map(onspot_adapter_llm_openai::explanation::speakable_explanation),
                settings.instruction_language.clone(),
                settings.explanation_voice.clone(),
                SpeechTrack::Explanation,
            ),
            "follow_up" => (
                attempt
                    .follow_up
                    .as_ref()
                    .map(|follow_up| follow_up.question.clone()),
                settings.target_language.clone(),
                settings.tts_voice.clone(),
                SpeechTrack::FollowUp,
            ),
            _ => (
                attempt.corrected_text.clone(),
                settings.target_language.clone(),
                settings.tts_voice.clone(),
                SpeechTrack::Corrected,
            ),
        };
        let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
            return;
        };
        let mode = if settings.tts_mode == "cloud" {
            EngineMode::Cloud
        } else {
            EngineMode::Local
        };
        let piece = SpeechPiece {
            text,
            language_id: language,
            voice,
            mode,
            pace: settings.target_speech_pace as f32,
            attempt_id: Some(attempt_id.to_owned()),
            force: false,
        };
        self.send(Request::Speak {
            piece: Box::new(piece),
            attempt_id: attempt_id.to_owned(),
            track,
        });
    }

    /// Replays one take's stored recording through the shared player.
    pub fn play_recording(&self, attempt_id: &str) {
        self.send(Request::PlayRecording {
            attempt_id: attempt_id.to_owned(),
        });
    }

    /// Stores (or, when blank, removes) the key typed for `slot`.
    pub fn save_key(&mut self, slot: &'static str) {
        let key = self
            .key_drafts
            .get(slot)
            .map(|draft| draft.text.clone())
            .unwrap_or_default();
        self.key_drafts.remove(slot);
        self.send(Request::SaveKey {
            slot: slot.to_owned(),
            key,
        });
    }

    pub fn failed(error: CoreError) -> Self {
        Self {
            boot_error: Some(error),
            ..Self::default()
        }
    }

    /// Queues a request on the core thread (nothing to do when boot failed).
    pub fn send(&self, request: Request) {
        if let Some(core) = &self.core {
            core.send(request);
        }
    }

    /// Opens `screen`, refreshing what it reads from the core.
    pub fn show(&mut self, screen: Screen) {
        self.screen = screen;
        self.open_picker = None;
        match screen {
            Screen::History => self.search_history(),
            Screen::Insights => self.send(Request::LoadInsights),
            Screen::Settings => {
                self.refresh_usage();
                self.refresh_sync();
            }
            Screen::Practice | Screen::About => {}
        }
    }

    /// Starts renaming `id`, with its current title as the draft.
    pub fn begin_rename(&mut self, id: &str, title: &str) {
        self.history_rename = Some((id.to_owned(), TextEdit::new(title.to_owned())));
        self.history_delete = None;
    }

    /// The draft of the open rename.
    pub fn edit_history_rename(&mut self) -> &mut TextEdit {
        &mut self.history_rename.as_mut().expect("a rename is open").1
    }

    /// Stores the rename; the core answers with a reloaded History.
    pub fn commit_rename(&mut self) {
        let Some((session_id, draft)) = self.history_rename.take() else {
            return;
        };
        let title = draft.text.trim().to_owned();
        if title.is_empty() {
            return;
        }
        self.send(Request::RenameSession { session_id, title });
    }

    pub fn cancel_rename(&mut self) {
        self.history_rename = None;
    }

    /// Asks before deleting `id` (deletion also removes its takes).
    pub fn begin_delete(&mut self, id: &str) {
        self.history_delete = Some(id.to_owned());
        self.history_rename = None;
    }

    /// Deletes the session waiting for confirmation.
    pub fn confirm_delete(&mut self) {
        let Some(session_id) = self.history_delete.take() else {
            return;
        };
        self.send(Request::DeleteSession { session_id });
    }

    pub fn cancel_delete(&mut self) {
        self.history_delete = None;
    }

    /// Re-reads the history list for the current search.
    pub fn search_history(&self) {
        let query = self.history_query.text.trim();
        if query.is_empty() {
            self.send(Request::LoadHistory);
        } else {
            self.send(Request::SearchHistory {
                query: query.to_owned(),
            });
        }
    }

    /// Shows a settings change at once and asks the core to store it.
    ///
    /// `field` is the settings document's camelCase name. The core answers
    /// with the normalised document, which then replaces this optimistic one.
    pub fn change_setting(&mut self, field: &str, value: Value) {
        let previous = match with_field(&self.settings, field, &value) {
            // Choosing what is already chosen writes nothing (and touches no
            // row's sync timestamp).
            Some(changed) if changed == self.settings => return,
            Some(changed) => Some(std::mem::replace(&mut self.settings, changed)),
            None => None,
        };
        let patch = BTreeMap::from([(field.to_owned(), value.to_string())]);
        self.settings_writes_in_flight += 1;
        self.send(Request::PatchSettings(patch));
        if let Some(previous) = previous {
            self.follow_settings(&previous);
        }
    }

    /// Re-derives what depends on the settings after they change, whoever
    /// changed them: this window, or the core's stored copy arriving (the web
    /// shell starts from the defaults until it does).
    fn follow_settings(&mut self, previous: &AppSettings) {
        let settings = &self.settings;
        let language_changed = previous.target_language != settings.target_language;
        let data_changed = language_data_choices(previous) != language_data_choices(settings);
        let usage_changed = usage_choices(previous) != usage_choices(settings);
        let sync_changed = sync_choices(previous) != sync_choices(settings);

        if language_changed {
            self.offline_badge = None;
            self.send(Request::LoadOfflineBadge {
                language_id: self.settings.target_language.clone(),
            });
        }
        if data_changed {
            self.check_language_data();
        }
        if usage_changed {
            self.refresh_usage();
        }
        if sync_changed {
            self.refresh_sync();
        }
    }

    /// Folds one core reply into the view.
    pub fn apply(&mut self, reply: Reply) {
        match reply {
            Reply::Settings(Ok(settings)) => {
                self.settings_reloading = false;
                self.settings_writes_in_flight = self.settings_writes_in_flight.saturating_sub(1);
                let previous = std::mem::replace(&mut self.settings, *settings);
                self.sync_setting_drafts();
                self.follow_settings(&previous);
                self.follow_languages();
            }
            Reply::Settings(Err(error)) => {
                self.settings_writes_in_flight = self.settings_writes_in_flight.saturating_sub(1);
                eprintln!("[onspot-rune] settings could not be read or written: {error}");
                self.notice = Some(error);
                // Show what is actually stored rather than the change that
                // failed, once: if reading fails too, asking again would spin.
                if !self.settings_reloading {
                    self.settings_reloading = true;
                    self.send(Request::LoadSettings);
                }
            }
            Reply::Boot(Ok(snapshot)) => {
                self.settings = snapshot.settings;
                self.languages = LanguageChoices::from_catalog(&snapshot.catalog);
            }
            Reply::Boot(Err(error)) => {
                self.core = None;
                self.boot_error = Some(error);
            }
            Reply::Failed(Ok(())) => {}
            Reply::Failed(Err(error)) => self.notice = Some(error),
            Reply::History(result) => self.history = result.into(),
            Reply::Insights(result) => self.insights = result.into(),
            Reply::OfflineBadge { language_id, badge } => {
                if language_id == self.settings.target_language {
                    self.offline_badge = badge
                        .inspect_err(|error| eprintln!("[onspot-rune] readiness: {error}"))
                        .ok();
                }
            }
            Reply::Practice(Ok(snapshot)) => self.take_practice(*snapshot),
            Reply::Practice(Err(error)) => {
                eprintln!("[onspot-rune] a practice command failed: {error}");
                self.notice = Some(error);
            }
            Reply::Keys(Ok(status)) => {
                self.key_status = status;
                self.configure_practice();
                self.refresh_usage();
                // The WebDAV login is kept with the keys.
                self.refresh_sync();
            }
            Reply::Spoken(Err(error)) => {
                eprintln!("[onspot-rune] read-back failed: {error}");
                self.notice = Some(error);
            }
            Reply::Spoken(Ok(())) => {}
            Reply::Played(Err(error)) => {
                eprintln!("[onspot-rune] a recording could not be played: {error}");
                self.notice = Some(error);
            }
            Reply::Played(Ok(())) => {}
            Reply::SessionChanged(Ok(())) => {
                self.history_rename = None;
                self.history_delete = None;
                self.search_history();
            }
            Reply::SessionChanged(Err(error)) => {
                eprintln!("[onspot-rune] a session change failed: {error}");
                self.notice = Some(error);
            }
            Reply::Keys(Err(error)) => {
                eprintln!("[onspot-rune] the key store failed: {error}");
                self.notice = Some(error);
            }
            Reply::LanguagePlan(Ok(plan)) => self.take_language_plan(plan),
            Reply::LanguagePlan(Err(error)) => {
                eprintln!("[onspot-rune] language planning failed: {error}");
            }
            Reply::LanguageDownload(outcome) => self.take_download_outcome(outcome),
            Reply::Usage(result) => self.usage = result.into(),
            Reply::Data(reply) => self.apply_data(reply),
            Reply::OpenPage(url) => self.page_to_open = Some(url),
            Reply::Event(event) => self.apply_event(event),
        }
    }

    /// Keeps the practice loop on the current languages: a language change
    /// starts afresh (a new session, then the latest session in the new
    /// languages or a new prompt); any other change only reconfigures.
    fn follow_languages(&mut self) {
        let languages = (
            self.settings.target_language.clone(),
            self.settings.instruction_language.clone(),
        );
        if self.practice_languages.as_ref() == Some(&languages) {
            self.configure_practice();
            return;
        }
        self.practice_languages = Some(languages);
        if self.practice_languages_seen {
            self.practice_command(NEW_SESSION);
        }
        self.practice_languages_seen = true;
        self.send(Request::StartPractice(Box::new(self.settings.clone())));
    }

    /// Reads everything on screen again after the database was replaced
    /// underneath it (a restore): the settings, then the practice loop opened
    /// afresh on the restored data's latest session, History and Insights.
    pub(crate) fn reload_replaced_database(&mut self) {
        // The open session may not exist any more; start clean, and let the
        // settings reply open the latest one (`follow_languages`).
        self.practice_command(NEW_SESSION);
        self.practice_languages = None;
        self.practice_languages_seen = false;
        self.send(Request::LoadSettings);
        self.search_history();
        self.send(Request::LoadInsights);
    }

    /// The local parts the processing choices need for a language.
    ///
    /// Only steps set to run on this device are required, and only for a
    /// language that offers a local engine of that kind (Persian has no
    /// recognizer). The explanation voice is not downloaded: the desktop app
    /// reads explanations with the studied language's Supertonic voice
    /// (`speech/supertonic.rs`).
    fn language_parts(&self, language_id: &str) -> LanguageParts {
        let speech = self
            .languages
            .study(language_id)
            .map(|choice| choice.on_device)
            .unwrap_or_default();
        let settings = &self.settings;

        LanguageParts {
            stt: settings.stt_mode == "local" && speech.speech_to_text,
            voice: settings.tts_mode == "local" && speech.read_back,
            explanation_voice: false,
        }
    }

    /// Re-reads what is already on this device for the studied language and
    /// asks the core's planner for the missing bytes (the Svelte driver's
    /// `refreshLanguageData`).
    ///
    /// The cache check is on a thread of its own so the first frame opens
    /// before any model file is touched; the plan comes back as a reply.
    pub fn check_language_data(&mut self) {
        let language_id = self.settings.target_language.clone();
        let required = self.language_parts(&language_id);
        let carries_over = self.language_data.language_id == language_id;
        let installed = if carries_over {
            self.language_data.installed
        } else {
            LanguageParts::default()
        };
        self.language_data = LanguageData {
            language_id: language_id.clone(),
            required,
            installed,
            status: LanguageDataStatus::Checking,
            ..LanguageData::default()
        };
        self.send(Request::PlanLanguageData {
            input: Box::new(plan_input(
                &self.settings,
                required,
                installed,
                self.native_voice_id(),
            )),
        });
    }

    /// Whether everything this setup needs to record and read back is on the
    /// device: cloud engines need nothing, local ones need their data ready.
    pub fn speech_data_ready(&self) -> bool {
        let required = self.language_data.required;
        if !required.stt && !required.voice {
            return true;
        }
        matches!(self.language_data.status, LanguageDataStatus::Ready)
    }

    /// The voice the native engine reads with: the current voice when it is
    /// Supertonic, else the language's first Supertonic voice (a Piper choice
    /// reads as Supertonic, as `speech/supertonic.rs` falls back).
    pub fn native_voice_id(&self) -> Option<String> {
        let voices: Vec<&language::Voice> = language::voices_for(&self.settings.target_language)
            .iter()
            .filter(|voice| voice.engine == "supertonic")
            .collect();
        let chosen = voices
            .iter()
            .find(|voice| voice.id == self.settings.tts_voice)
            .or_else(|| voices.first());
        chosen.map(|voice| voice.id.clone())
    }

    /// Fetches the missing parts the last check priced.
    pub fn download_language_data(&mut self) {
        if matches!(
            self.language_data.status,
            LanguageDataStatus::Downloading | LanguageDataStatus::Checking
        ) {
            return;
        }
        if !self.language_data.required.stt && !self.language_data.required.voice {
            return;
        }
        self.language_data.status = LanguageDataStatus::Downloading;
        self.language_data.progress = 0.0;
        self.language_data.error = None;
        let input = plan_input(
            &self.settings,
            self.language_data.required,
            self.language_data.installed,
            self.native_voice_id(),
        );
        self.send(Request::DownloadLanguageData {
            input: Box::new(input),
        });
    }

    /// Stops the download in flight (the screen waits for the core's answer).
    pub fn cancel_language_download(&self) {
        self.send(Request::CancelLanguageDownload);
    }

    /// Adopts the core planner's priced parts for the studied language.
    ///
    /// `LanguagePlan` is derived from the driver's own cache check and the
    /// settings, so the parts come back as this screen's types field by field.
    fn take_language_plan(&mut self, plan: onspot_app::LanguagePlan) {
        if self.language_data.language_id != self.settings.target_language {
            return; // A newer check replaced this one while it was in flight.
        }
        let required = LanguageParts {
            stt: plan.required.stt,
            voice: plan.required.voice,
            explanation_voice: plan.required.explanation_voice,
        };
        let installed = LanguageParts {
            stt: plan.installed.stt,
            voice: plan.installed.voice,
            explanation_voice: plan.installed.explanation_voice,
        };
        self.language_data.required = required;
        self.language_data.installed = installed;
        self.language_data.pending = PendingBytes {
            stt: plan.pending.stt,
            voice: plan.pending.voice,
            explanation_voice: plan.pending.explanation_voice,
            storage: plan.pending.storage,
            transfer: plan.pending.transfer,
        };
        self.language_data.status = if plan.ready {
            self.language_data.label = if !required.stt && !required.voice {
                String::from("No local speech data is needed for this setup.")
            } else {
                String::from("Language data installed.")
            };
            LanguageDataStatus::Ready
        } else {
            self.language_data.label = String::new();
            LanguageDataStatus::Missing
        };
    }

    /// Adopts how the core's download ended.
    fn take_download_outcome(&mut self, outcome: LanguageDownloadOutcome) {
        match outcome {
            LanguageDownloadOutcome::Ended { status, label } if status == "ready" => {
                self.language_data.status = LanguageDataStatus::Ready;
                self.language_data.progress = 100.0;
                self.language_data.label = label;
                self.language_data.installed = self.language_data.required;
                self.language_data.error = None;
            }
            LanguageDownloadOutcome::Ended { .. } => {
                self.language_data.status = LanguageDataStatus::Cancelled;
                self.language_data.progress = 0.0;
                self.language_data.label = String::new();
            }
            LanguageDownloadOutcome::Cancelled(result) => match result {
                Ok(()) => {
                    self.language_data.status = LanguageDataStatus::Cancelled;
                    self.language_data.progress = 0.0;
                    self.language_data.label = String::new();
                }
                Err(error) => {
                    eprintln!("[onspot-rune] the download could not be cancelled: {error}");
                    self.language_data.status = LanguageDataStatus::Failed;
                    self.language_data.error = Some(error.message);
                }
            },
            LanguageDownloadOutcome::Failed(error) => {
                if error.code == "language.cancelled" {
                    // The learner's own cancel, not a fault.
                    self.language_data.status = LanguageDataStatus::Cancelled;
                } else {
                    eprintln!("[onspot-rune] language data download failed: {error}");
                    self.language_data.status = LanguageDataStatus::Failed;
                    self.language_data.error = Some(error.message);
                }
                self.language_data.progress = 0.0;
                self.language_data.label = String::new();
            }
        }
    }

    /// Adopts the core's practice snapshot.
    fn take_practice(&mut self, snapshot: PracticeSnapshot) {
        if snapshot.phase != PracticePhase::Recording {
            self.level = 0.0;
            // A take that ended on its own (its time limit) is no longer
            // there to discard: the question closes.
            views::session::bar::forget_discard_question(self);
        }
        self.practice = Some(snapshot);
    }

    /// Opens a past session in Practice, where its takes can be read and heard.
    pub fn open_session(&mut self, session_id: &str) {
        self.send(Request::Practice {
            command: OPEN_SESSION,
            payload: serde_json::json!({ "sessionId": session_id }),
        });
        self.show(Screen::Practice);
    }

    /// Whether a take is recording.
    pub fn recording(&self) -> bool {
        self.practice
            .as_ref()
            .is_some_and(|practice| practice.phase == PracticePhase::Recording)
    }

    /// Folds one core event into the view.
    fn apply_event(&mut self, event: UiEvent) {
        match event {
            UiEvent::PracticeStateChanged { snapshot } => self.take_practice(*snapshot),
            UiEvent::SpeakTrack { attempt_id, kind } => self.speak_track(&attempt_id, &kind),
            UiEvent::PlayRecording { attempt_id } => self.play_recording(&attempt_id),
            UiEvent::AudioLevel { level } => self.level = level,
            UiEvent::DownloadProgress {
                progress, label, ..
            } => {
                self.language_data.progress = progress.clamp(0.0, 100.0);
                if !label.is_empty() {
                    self.language_data.label = label;
                }
            }
            UiEvent::HistoryChanged { .. } => self.search_history(),
            // A change this window did not make (a restore, a sync download):
            // read the stored settings, and `follow_settings` does the rest.
            UiEvent::SettingsChanged { .. } if self.settings_writes_in_flight == 0 => {
                self.send(Request::LoadSettings);
            }
            UiEvent::SettingsChanged { .. } => {}
            UiEvent::UsageChanged => self.refresh_usage(),
            other => {
                if cfg!(debug_assertions) {
                    eprintln!("[onspot-rune] core event: {other:?}");
                }
            }
        }
    }
}

/// What the core planner needs about a check: the choices, what this device
/// already holds, and the native voice that reads the language.
fn plan_input(
    settings: &AppSettings,
    required: LanguageParts,
    installed: LanguageParts,
    voice_id: Option<String>,
) -> LanguagePlanInput {
    LanguagePlanInput {
        language_id: settings.target_language.clone(),
        instruction_language_id: settings.instruction_language.clone(),
        native: true,
        required: language::LanguageParts {
            stt: required.stt,
            voice: required.voice,
            explanation_voice: required.explanation_voice,
        },
        installed: language::LanguageParts {
            stt: installed.stt,
            voice: installed.voice,
            explanation_voice: installed.explanation_voice,
        },
        voice_id,
        explanation_voice_id: None,
        cached_assets: Vec::new(),
    }
}

/// The choices the language-data check depends on (the Svelte store's
/// `refreshLanguageData` selection).
fn language_data_choices(settings: &AppSettings) -> [&str; 6] {
    [
        &settings.target_language,
        &settings.instruction_language,
        &settings.tts_voice,
        &settings.explanation_voice,
        &settings.stt_mode,
        &settings.tts_mode,
    ]
}

/// The choices the usage monitor prices by.
fn usage_choices(settings: &AppSettings) -> [&str; 15] {
    [
        &settings.stt_mode,
        &settings.tts_mode,
        &settings.tts_cloud_provider,
        &settings.correction_mode,
        &settings.llm_provider,
        &settings.llm_model,
        &settings.local_llm_url,
        &settings.local_llm_model,
        &settings.custom_base_url,
        &settings.custom_model,
        &settings.tts_api_base_url,
        &settings.tts_api_model,
        &settings.eleven_labs_model,
        &settings.target_language,
        &settings.instruction_language,
    ]
}

/// The choices the Cloud sync section reads its account by.
fn sync_choices(settings: &AppSettings) -> [&str; 3] {
    [
        &settings.sync_provider,
        &settings.webdav_url,
        &settings.webdav_path,
    ]
}

/// `settings` with one field replaced, if the value fits the field.
fn with_field(settings: &AppSettings, field: &str, value: &Value) -> Option<AppSettings> {
    let mut document = serde_json::to_value(settings).ok()?;
    *document.get_mut(field)? = value.clone();
    serde_json::from_value(document).ok()
}

/// The app's description for Rune: state, view, scenes and the core's hooks.
pub fn spec() -> AppSpec<State> {
    AppSpec {
        min_size: Some((640.0, 480.0)),
        scenes: scenes::SCENES,
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        // The Svelte app's own faces, in place of Rune's Inter.
        fonts: crate::desk::fonts::FACES,
        families: crate::desk::fonts::FAMILIES,
        ..AppSpec::new(APP_NAME, WINDOW_SIZE, State::boot, view)
    }
}

/// Lets the core thread wake the window when a reply lands, and starts
/// decoding the paper (each sheet wakes the window when it is ready; a
/// headless scene waits for them, as it draws once).
fn setup(state: &mut State, waker: Waker) {
    let images = ImageCache::new(waker.clone());
    let paper = Paper::load(&images);
    if state.still {
        paper.wait();
    }
    crate::desk::paper::install(&paper);
    state.paper = Some(paper);
    state.images = Some(images);
    if let Some(core) = &state.core {
        core.set_waker(waker);
    }
}

/// Folds the core's replies into the state, and keeps a recording's clock
/// running with `practice.tick`; true when anything landed.
fn poll(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    let stack_moved = views::session::card_stack::poll(state, now, tx);
    let Some(core) = &state.core else {
        return stack_moved;
    };
    let replies = core.drain();
    let landed = !replies.is_empty();
    for reply in replies {
        state.apply(reply);
    }
    if let Some(url) = state.page_to_open.take()
        && let Err(error) = tx.open_url(&url)
    {
        eprintln!("[onspot-rune] the browser could not be opened: {error}");
        state.notice = Some(CoreError::new("driver.browser_failed", error.to_string()));
    }
    if state.recording() {
        let due = state
            .last_tick
            .is_none_or(|last| now - last >= TICK_INTERVAL.as_secs_f64());
        if due {
            state.last_tick = Some(now);
            state.send(Request::Practice {
                command: TICK,
                payload: Value::Null,
            });
        }
        tx.wake_after(TICK_INTERVAL);
    }
    landed || stack_moved
}

/// The interface-scale keys, as a browser has them.
enum ZoomKey {
    Larger,
    Smaller,
    Reset,
}

impl ZoomKey {
    /// `=` and `+` (with or without Shift), `-`, and `0`.
    fn for_char(typed: char) -> Option<Self> {
        match typed {
            '=' | '+' => Some(Self::Larger),
            '-' => Some(Self::Smaller),
            '0' => Some(Self::Reset),
            _ => None,
        }
    }
}

impl State {
    /// Sets the interface scale on this device (snapped to 5% steps).
    pub fn set_ui_zoom(&mut self, zoom: f32) {
        self.ui_zoom_preview = None;
        self.device.set_ui_zoom(zoom);
    }

    /// One 5% step larger (`1`) or smaller (`-1`).
    pub fn step_ui_zoom(&mut self, direction: i8) {
        self.ui_zoom_preview = None;
        self.device.step_ui_zoom(direction);
    }

    /// Follows a slider drag without applying it yet.
    pub fn preview_ui_zoom(&mut self, zoom: f32) {
        self.ui_zoom_preview = Some(zoom);
    }
}

/// Ctrl/Cmd + 1–5 opens a screen; Ctrl/Cmd + `=`, `-` and `0` scale the
/// interface (on a desktop; a browser zooms the page itself); Escape dismisses
/// the notice; on Practice, Space starts a take and stops it for checking.
fn on_key(state: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if state.screen == Screen::Practice
        && tx.focused().is_none()
        && matches!(&event.key, Key::Text(typed) if typed == " ")
    {
        let phase = state.practice.as_ref().map(|practice| practice.phase);
        match phase {
            Some(PracticePhase::Recording) => state.practice_command(STOP_AND_ANALYZE),
            Some(PracticePhase::Idle | PracticePhase::Error)
                if state.llm_ready() && state.speech_data_ready() =>
            {
                state.practice_command(START_RECORDING);
            }
            _ => {}
        }
        return true;
    }
    if let Key::Command(digit) = event.key
        && let Some(screen) = Screen::for_digit(digit)
    {
        state.show(screen);
        return true;
    }
    if let Key::Command(typed) = event.key
        && !cfg!(target_arch = "wasm32")
        && let Some(zoom) = ZoomKey::for_char(typed)
    {
        match zoom {
            ZoomKey::Larger => state.step_ui_zoom(1),
            ZoomKey::Smaller => state.step_ui_zoom(-1),
            ZoomKey::Reset => state.set_ui_zoom(DEFAULT_UI_ZOOM),
        }
        return true;
    }
    if event.key == Key::Escape && state.notice.is_some() {
        state.notice = None;
        return true;
    }
    false
}

pub fn view(state: &State, cx: &mut Cx<State>) -> El {
    // Every run sets it; a run that doesn't is unzoomed.
    cx.zoom(state.device.ui_zoom());
    let theme = theme::theme(state.appearance(cx), state.accent());
    let mut overlays = Vec::new();

    // Keys keep a fingertip's floor on a touch screen (`@media (pointer:
    // coarse)`), and their titles show as the Svelte app's tooltips.
    crate::desk::controls::set_touch_controls(cx.touch_controls());
    cx.help_look(crate::desk::controls::tooltip_look(theme));

    // The page's paper, behind every screen (the layout's `.paper-page`).
    let paper = state
        .paper
        .as_ref()
        .map(|paper| paper.page(theme.appearance));
    let viewport = views::session::Viewport {
        window: cx
            .layout_size("frame")
            .unwrap_or([WINDOW_SIZE.0, WINDOW_SIZE.1]),
        stage: cx.layout_size(views::session::card_stack::STAGE_KEY),
    };
    crate::desk::paper::set_window(viewport.window);

    let frame = match (&state.boot_error, state.screen) {
        (None, Screen::Practice) => {
            // The session screen draws its own bar into its stage, as in Svelte.
            views::session::bar::overlays(state, theme, &viewport, &mut overlays);
            views::session::attempt_card::overlays(state, theme, &mut overlays);
            views::session::view(state, theme, &viewport)
        }
        (boot_error, screen) => {
            let content = match boot_error {
                Some(error) => views::failure::boot_failed(theme, error),
                None => match screen {
                    Screen::Practice => unreachable!("drawn above"),
                    Screen::Settings => views::settings::view(state, theme, &mut overlays),
                    Screen::History => views::history::view(state, theme),
                    Screen::Insights => views::insights::view(state, theme),
                    Screen::About => views::about::view(theme),
                },
            };
            screen_with_header(state, theme, &viewport, screen, content, &mut overlays)
        }
    };

    let page = col()
        .key("frame")
        .w_full()
        .h_full()
        .fill(theme.palette.background)
        .children(paper)
        .child(frame);
    rune_kit::root(page, overlays)
}

/// Every screen but Practice: the bar with the screen's title above its
/// content (below it on phones, under the thumb), and the last failed write's
/// notice over the content.
fn screen_with_header(
    state: &State,
    theme: &Theme,
    viewport: &views::session::Viewport,
    screen: Screen,
    content: El,
    overlays: &mut Vec<El>,
) -> El {
    let [window_width, _] = viewport.window;
    let space = views::header::BarSpace::new(window_width, window_width);
    views::header::navigation_menu(state, theme, space, overlays);
    let header = views::header::AppHeader::new(
        space,
        views::header::Heading::Title(screen.title().to_owned()),
    )
    .build(state, theme);

    let notice = state
        .notice
        .as_ref()
        .map(|error| views::failure::notice(theme, error));
    let content = col()
        .key("content")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .children(notice)
        .child(content);

    let parts = if space.phone {
        [content, header]
    } else {
        [header, content]
    };
    col()
        .key("screen-with-header")
        .w_full()
        .h_full()
        .children(parts)
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
