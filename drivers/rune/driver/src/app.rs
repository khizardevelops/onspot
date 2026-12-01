// SPDX-License-Identifier: AGPL-3.0-or-later

//! The app: its state, how the core's replies fold into it, and the frame
//! around the screens (a sidebar of screens beside the current one).

use std::collections::BTreeMap;

use std::time::Duration;

use onspot_app::{AppSettings, InsightsData, PracticePhase, PracticeSnapshot, UiEvent};
pub use onspot_bridge::practice::{
    PRACTICE_CANCEL_RECORDING as CANCEL_RECORDING, PRACTICE_NEW_SESSION as NEW_SESSION,
    PRACTICE_NEXT_PROMPT as NEXT_PROMPT, PRACTICE_OPEN_SESSION as OPEN_SESSION,
    PRACTICE_START_RECORDING as START_RECORDING, PRACTICE_STOP_AND_ANALYZE as STOP_AND_ANALYZE,
    PRACTICE_TICK as TICK,
};
use onspot_ports::{EngineMode, SpeechPiece, SpeechTrack};

/// How often a recording's clock is advanced (the core's own timer tick).
const TICK_INTERVAL: Duration = Duration::from_millis(250);
use rune::{AppSpec, Cx, El, Key, KeyEvent, TextEdit, Tx, Waker, col, row, text};
use rune_kit::shell::{Sidebar, SidebarRow};
use serde_json::Value;

use crate::core_host::{
    self, CoreClient, CoreError, DatabaseLocation, HistoryEntry, OfflineBadge, Reply, Request,
};
use crate::languages::LanguageChoices;
use crate::theme::{self, Theme};
use crate::{scenes, views};

/// The window's title.
pub const APP_NAME: &str = "onspot";

/// The window's first size, in points.
pub const WINDOW_SIZE: (f32, f32) = (960.0, 680.0);

/// The sidebar's width, in points.
const SIDEBAR_WIDTH: f32 = 200.0;

/// The app's screens, in sidebar order.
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

    /// The sidebar row's key, for scripts and tests.
    pub fn key(self) -> &'static str {
        match self {
            Self::Practice => "screen-practice",
            Self::Settings => "screen-settings",
            Self::History => "screen-history",
            Self::Insights => "screen-insights",
            Self::About => "screen-about",
        }
    }

    /// The screen Ctrl/Cmd + `digit` opens (1 to 5, in sidebar order).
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
    pub core: Option<CoreClient>,
    /// Why boot failed, shown in place of every screen.
    pub boot_error: Option<CoreError>,
    pub settings: AppSettings,
    pub languages: LanguageChoices,
    /// Whether the studied language works fully offline; `None` until the core answers.
    pub offline_badge: Option<OfflineBadge>,
    pub history: Loaded<Vec<HistoryEntry>>,
    pub history_query: TextEdit,
    pub insights: Loaded<InsightsData>,
    /// The pop-up list that is open, by its key; one at a time.
    pub open_picker: Option<&'static str>,
    /// The last write that failed, until the learner dismisses it.
    pub notice: Option<CoreError>,
    /// The practice loop as the core last described it; `None` until configured.
    pub practice: Option<PracticeSnapshot>,
    /// The live microphone level while a take records, 0–1.
    pub level: f32,
    /// Which API key slots hold a key (never the keys).
    pub key_status: BTreeMap<String, bool>,
    /// Keys being typed in Settings, by slot, until saved.
    pub key_drafts: BTreeMap<&'static str, TextEdit>,
    /// The languages the practice loop was last started in.
    pub practice_languages: Option<(String, String)>,
    /// The loop has been started once (a later language change opens a new session).
    pub practice_languages_seen: bool,
    /// When the last `practice.tick` went out (poll's clock).
    pub last_tick: Option<f64>,
}

impl State {
    /// Boots the core over this run's database: the learner's own file in a
    /// window, a throwaway one in a headless run (snapshots, scripts).
    pub fn boot() -> Self {
        let headless = rune::tooling::headless_run().is_some();
        Self::boot_at(&DatabaseLocation::resolve(rune::extra_args(), headless))
    }

    /// Boots the core over the database at `location`.
    pub fn boot_at(location: &DatabaseLocation) -> Self {
        match core_host::boot(location) {
            Ok((client, snapshot)) => Self::booted(client, snapshot),
            Err(error) => {
                eprintln!("[onspot-rune] boot failed ({location:?}): {error}");
                Self::failed(error)
            }
        }
    }

    pub fn booted(client: CoreClient, snapshot: core_host::Snapshot) -> Self {
        let mut state = Self {
            core: Some(client),
            languages: LanguageChoices::from_catalog(&snapshot.catalog),
            settings: snapshot.settings,
            ..Self::default()
        };
        // History and insights load when their screen opens (`State::show`).
        state.send(Request::LoadOfflineBadge {
            language_id: state.settings.target_language.clone(),
        });
        state.send(Request::LoadKeyStatus);
        state.follow_languages();
        state
    }

    /// Hands the practice loop the current settings (and, through the host,
    /// the key the endpoint needs).
    pub fn configure_practice(&self) {
        self.send(Request::ConfigurePractice(Box::new(self.settings.clone())));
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

    /// Reads one track of a take aloud: the corrected text, the explanation or
    /// the follow-up, each in its own language's voice.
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
            Screen::Practice | Screen::Settings | Screen::About => {}
        }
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
        if let Some(changed) = with_field(&self.settings, field, &value) {
            // Choosing what is already chosen writes nothing (and touches no
            // row's sync timestamp).
            if changed == self.settings {
                return;
            }
            self.settings = changed;
        }
        let patch = BTreeMap::from([(field.to_owned(), value.to_string())]);
        self.send(Request::PatchSettings(patch));
    }

    /// Studies another language, and asks whether it works offline.
    pub fn change_target_language(&mut self, language_id: &str) {
        self.change_setting("targetLanguage", Value::from(language_id));
        self.offline_badge = None;
        self.send(Request::LoadOfflineBadge {
            language_id: language_id.to_owned(),
        });
    }

    /// Folds one core reply into the view.
    pub fn apply(&mut self, reply: Reply) {
        match reply {
            Reply::Settings(Ok(settings)) => {
                self.settings = *settings;
                self.follow_languages();
            }
            Reply::Settings(Err(error)) => {
                eprintln!("[onspot-rune] a settings write failed: {error}");
                self.notice = Some(error);
                // Show what is actually stored rather than the change that failed.
                self.send(Request::LoadSettings);
            }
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
            }
            Reply::Spoken(Err(error)) => {
                eprintln!("[onspot-rune] read-back failed: {error}");
                self.notice = Some(error);
            }
            Reply::Spoken(Ok(())) => {}
            Reply::Keys(Err(error)) => {
                eprintln!("[onspot-rune] the key store failed: {error}");
                self.notice = Some(error);
            }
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

    /// Adopts the core's practice snapshot.
    fn take_practice(&mut self, snapshot: PracticeSnapshot) {
        if snapshot.phase != PracticePhase::Recording {
            self.level = 0.0;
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
            UiEvent::AudioLevel { level } => self.level = level,
            UiEvent::HistoryChanged { .. } => self.search_history(),
            other => {
                if cfg!(debug_assertions) {
                    eprintln!("[onspot-rune] core event: {other:?}");
                }
            }
        }
    }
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
        ..AppSpec::new(APP_NAME, WINDOW_SIZE, State::boot, view)
    }
}

/// Lets the core thread wake the window when a reply lands.
fn setup(state: &mut State, waker: Waker) {
    if let Some(core) = &state.core {
        core.set_waker(waker);
    }
}

/// Folds the core's replies into the state, and keeps a recording's clock
/// running with `practice.tick`; true when anything landed.
fn poll(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    let Some(core) = &state.core else {
        return false;
    };
    let replies = core.drain();
    let landed = !replies.is_empty();
    for reply in replies {
        state.apply(reply);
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
    landed
}

/// Ctrl/Cmd + 1–5 opens a screen; Escape dismisses the notice; on Practice,
/// Space starts a take and stops it for checking.
fn on_key(state: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if state.screen == Screen::Practice
        && tx.focused().is_none()
        && matches!(&event.key, Key::Text(typed) if typed == " ")
    {
        let phase = state.practice.as_ref().map(|practice| practice.phase);
        match phase {
            Some(PracticePhase::Recording) => state.practice_command(STOP_AND_ANALYZE),
            Some(PracticePhase::Idle | PracticePhase::Error) if state.llm_ready() => {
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
    if event.key == Key::Escape && state.notice.is_some() {
        state.notice = None;
        return true;
    }
    false
}

pub fn view(state: &State, cx: &mut Cx<State>) -> El {
    let theme = theme::theme(cx.system_dark());
    let mut overlays = Vec::new();

    let screen = match &state.boot_error {
        Some(error) => views::failure::boot_failed(theme, error),
        None => match state.screen {
            Screen::Practice => views::practice::view(state, theme),
            Screen::Settings => views::settings::view(state, theme, &mut overlays),
            Screen::History => views::history::view(state, theme),
            Screen::Insights => views::insights::view(state, theme),
            Screen::About => views::about::view(theme),
        },
    };

    let content = col()
        .key("content")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .children(
            state
                .notice
                .as_ref()
                .map(|error| views::failure::notice(theme, error)),
        )
        .child(screen);

    let frame = row()
        .key("frame")
        .w_full()
        .h_full()
        .fill(theme.desk.page)
        .child(sidebar(state, theme))
        .child(content);
    rune_kit::root(frame, overlays)
}

fn sidebar(state: &State, theme: &Theme) -> El {
    let screens = Screen::ALL.iter().fold(
        Sidebar::new().label("Screens").inset(8.0),
        |sidebar, &screen| {
            let row = SidebarRow::new(screen.title())
                .selected(state.screen == screen && state.boot_error.is_none())
                .on_select(move |state: &mut State, _| state.show(screen))
                .build(&theme.kit)
                .key(screen.key());
            sidebar.child(row)
        },
    );

    let wordmark = text(APP_NAME)
        .key("wordmark")
        .font(rune::TextStyle {
            size: 17.0,
            ..theme.kit.ty.ui_medium
        })
        .color(theme.desk.ink)
        .px(16.0)
        .pt(20.0)
        .pb(12.0);

    col()
        .key("sidebar")
        .w(SIDEBAR_WIDTH)
        .h_full()
        .fill(theme.desk.well)
        .child(wordmark)
        .child(screens.build(&theme.kit))
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
