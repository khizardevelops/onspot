// SPDX-License-Identifier: AGPL-3.0-or-later

//! The session's bar: the app's bar (`views::header`) with Practice's own
//! heading and controls in it (PracticeScreen.svelte's `heading`,
//! `desktopActions` and `phoneRow` snippets).
//!
//! The prompt is the page's heading in every phase, with the session line
//! under it. On a desktop the prompt's controls sit beside it in the one
//! row: a new prompt, the main action, the mode before the first take, and
//! the session menu. On phones the bar is split in two rows: the prompt
//! above, every button below, the main action last, under the thumb.

mod actions;
mod dialogs;
pub use dialogs::forget_discard_question;
mod heading;
mod progress;
pub(super) mod setup;

use onspot_app::language;
use onspot_app::{PracticePhase, PracticeSnapshot};
use rune::El;

use super::{Viewport, stage_width};
use crate::app::State;
use crate::theme::Theme;
use crate::views::header::{AppHeader, BarSpace, Heading, navigation_menu};

/// The page's name while the practice loop is still starting.
const LOADING_TITLE: &str = "Practice";

/// Where the bar is drawn: across the stage, which shares a wide window
/// with the Feedback column while it is open.
pub fn bar_space(state: &State, viewport: &Viewport) -> BarSpace {
    BarSpace::new(stage_width(state, viewport), viewport.window[0])
}

/// The bar across the top of the stage (the bottom on phones).
pub fn view(state: &State, theme: &Theme, viewport: &Viewport) -> El {
    let space = bar_space(state, viewport);
    let Some(practice) = state.practice.as_ref() else {
        return AppHeader::new(space, Heading::Title(LOADING_TITLE.to_owned())).build(state, theme);
    };

    let session = Session::of(state, practice, space.phone, viewport.window);
    let header = AppHeader::new(
        space,
        Heading::Content(heading::view(state, theme, &session)),
    );
    let header = if session.phone {
        header.below(actions::phone_row(state, theme, &session))
    } else {
        header.actions(actions::desktop(state, theme, &session))
    };
    header.build(state, theme)
}

/// The bar's pop-ups, mounted into the root's overlays: the navigation
/// menu, the session menu, and the questions asked before a take or the
/// session is thrown away.
pub fn overlays(state: &State, theme: &Theme, viewport: &Viewport, layer: &mut Vec<El>) {
    let space = bar_space(state, viewport);
    navigation_menu(state, theme, space, layer);

    let Some(practice) = state.practice.as_ref() else {
        return;
    };
    let session = Session::of(state, practice, space.phone, viewport.window);
    let [window_width, _] = viewport.window;
    dialogs::session_menu(state, theme, &session, layer);
    dialogs::discard_take(state, theme, &session, window_width, layer);
    dialogs::delete_session(state, theme, &session, window_width, layer);
}

/// What the session is doing, as the bar reads it.
struct Session<'a> {
    practice: &'a PracticeSnapshot,
    /// The take is being transcribed or checked.
    busy: bool,
    recording: bool,
    /// The session has takes (and so an id): its mode is fixed, and it can
    /// be renamed or deleted.
    locked: bool,
    /// Everything a take needs is set up.
    ready: bool,
    /// A phone-wide window.
    phone: bool,
    /// The window, which decides where the Feedback notebook opens.
    window: [f32; 2],
}

impl<'a> Session<'a> {
    fn of(state: &State, practice: &'a PracticeSnapshot, phone: bool, window: [f32; 2]) -> Self {
        Self {
            practice,
            busy: matches!(
                practice.phase,
                PracticePhase::Transcribing | PracticePhase::Evaluating
            ),
            recording: practice.phase == PracticePhase::Recording,
            locked: practice.session_id.is_some(),
            ready: state.llm_ready() && state.speech_data_ready(),
            phone,
            window,
        }
    }

    /// Desktop shows the session menu once there is a session to rename;
    /// phones always need it for the mode. Renaming or deleting mid-take
    /// would race the take being saved into this session.
    fn shows_menu(&self) -> bool {
        (self.locked || self.phone) && !self.busy && !self.recording
    }

    /// The session's title, or what a new one is called.
    fn title(&self) -> &str {
        let title = self.practice.prompt.title.as_str();
        if title.is_empty() {
            "New session"
        } else {
            title
        }
    }
}

/// The name of the language being practised (`language?.name ?? 'Language'`).
fn study_language(state: &State) -> &'static str {
    language_name(&state.settings.target_language).unwrap_or("Language")
}

/// A study language's English name, from the bundled catalog.
fn language_name(id: &str) -> Option<&'static str> {
    language::language(id).map(|found| found.name.as_str())
}

/// The language the app explains in, by its English name.
fn instruction_language(state: &State) -> Option<&'static str> {
    let id = state.settings.instruction_language.as_str();
    language::catalog()
        .instruction_languages
        .iter()
        .find(|found| found.id == id)
        .map(|found| found.name.as_str())
}
