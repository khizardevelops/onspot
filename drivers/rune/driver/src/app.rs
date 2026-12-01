// SPDX-License-Identifier: AGPL-3.0-or-later

//! The app: its state, how the core's replies fold into it, and the frame
//! around the screens (a sidebar of screens beside the current one).

use std::collections::BTreeMap;

use onspot_app::{AppSettings, InsightsData};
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
    Settings,
    History,
    Insights,
    About,
}

impl Screen {
    pub const ALL: [Self; 4] = [Self::Settings, Self::History, Self::Insights, Self::About];

    pub fn title(self) -> &'static str {
        match self {
            Self::Settings => "Settings",
            Self::History => "History",
            Self::Insights => "Insights",
            Self::About => "About",
        }
    }

    /// The sidebar row's key, for scripts and tests.
    pub fn key(self) -> &'static str {
        match self {
            Self::Settings => "screen-settings",
            Self::History => "screen-history",
            Self::Insights => "screen-insights",
            Self::About => "screen-about",
        }
    }

    /// The screen Ctrl/Cmd + `digit` opens (1 to 4, in sidebar order).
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
        let state = Self {
            core: Some(client),
            languages: LanguageChoices::from_catalog(&snapshot.catalog),
            settings: snapshot.settings,
            ..Self::default()
        };
        // History and insights load when their screen opens (`State::show`).
        state.send(Request::LoadOfflineBadge {
            language_id: state.settings.target_language.clone(),
        });
        state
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
            Screen::Settings | Screen::About => {}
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
            Reply::Settings(Ok(settings)) => self.settings = *settings,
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
            Reply::Event(event) => {
                if cfg!(debug_assertions) {
                    eprintln!("[onspot-rune] core event: {event:?}");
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

/// Folds the core's replies into the state; true when anything landed.
fn poll(state: &mut State, _now: f64, _tx: &mut Tx) -> bool {
    let Some(core) = &state.core else {
        return false;
    };
    let replies = core.drain();
    if replies.is_empty() {
        return false;
    }
    for reply in replies {
        state.apply(reply);
    }
    true
}

/// Ctrl/Cmd + 1–4 opens a screen; Escape dismisses the notice.
fn on_key(state: &mut State, event: &KeyEvent, _tx: &mut Tx) -> bool {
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
