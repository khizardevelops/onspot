// SPDX-License-Identifier: AGPL-3.0-or-later

//! The bar's pop-ups (PracticeScreen.svelte's session `Menu` and its two
//! `ConfirmDialog`s): the session menu, and the questions asked before a
//! take or the whole session is thrown away.
//!
//! Which one is open lives on `State`: the menu and the discard question in
//! `open_picker`, the delete question in `history_delete` (as History's).

use rune::El;
use rune_kit::Placement;

use super::actions::{MODE_OPTIONS, choose_mode};
use super::{Session, study_language};
use crate::app::{CANCEL_RECORDING, State};
use crate::desk::lucide;
use crate::theme::Theme;
use crate::views::confirm::{ConfirmDialog, ConfirmTone};
use crate::views::format;
use crate::views::menu::{self, Menu, MenuRow, RowTone};

/// The session menu's key (`State::open_picker`) and its trigger's.
pub(super) const SESSION_MENU: &str = "session-menu";
pub(super) const SESSION_MENU_TRIGGER: &str = "session-menu-trigger";

/// The discard question's key (`State::open_picker`).
const DISCARD_TAKE: &str = "discard-take-dialog";

/// The delete question's key.
const DELETE_SESSION: &str = "delete-session-dialog";

/// A take shorter than this is thrown away at once: nothing worth keeping
/// was said yet. A longer one asks first, since the × sits next to the timer
/// and one stray tap lost up to a minute of speech with no way back.
const DISCARD_WITHOUT_ASKING_SECONDS: f64 = 3.0;

/// The ×'s press: discards a take just started, otherwise asks first.
pub(super) fn ask_to_discard(state: &mut State) {
    let elapsed = state
        .practice
        .as_ref()
        .map_or(0.0, |practice| practice.elapsed_seconds);
    if elapsed < DISCARD_WITHOUT_ASKING_SECONDS {
        state.practice_command(CANCEL_RECORDING);
        return;
    }
    state.open_picker = Some(DISCARD_TAKE);
}

/// Forgets an unanswered discard question, so a take that ended on its own
/// (its time limit) does not ask again when the next one starts.
pub fn forget_discard_question(state: &mut State) {
    menu::close(state, DISCARD_TAKE);
}

/// The session menu. A session with takes can be renamed or deleted (one
/// rule keeps Delete apart); on phones those sit under the session's
/// language, level and mode, as there is no session line. A new session has
/// nothing to act on yet; on phones, where the mode switch does not fit the
/// bar, its menu offers the mode instead.
pub(super) fn session_menu(state: &State, theme: &Theme, session: &Session, layer: &mut Vec<El>) {
    if !session.shows_menu() {
        return;
    }

    let placement = if session.phone {
        Placement::TopEnd
    } else {
        Placement::BottomEnd
    };
    let menu = Menu::new(SESSION_MENU, SESSION_MENU_TRIGGER).placement(placement);
    let menu = match (session.locked, session.phone) {
        (true, false) => menu.rows(session_rows(session)),
        (true, true) => menu.section(session_summary(state, session), session_rows(session)),
        (false, _) => menu.section("Practice mode", mode_rows(session)),
    };
    menu.build(state, theme, layer);
}

/// Rename and Delete, for the open session.
fn session_rows(session: &Session) -> Vec<MenuRow> {
    let Some(session_id) = session.practice.session_id.clone() else {
        return Vec::new();
    };
    let rename_id = session_id.clone();
    let title = session.practice.prompt.title.clone();

    vec![
        MenuRow::new(
            "rename-session",
            "Rename session",
            move |state: &mut State, _| state.begin_rename(&rename_id, &title),
        )
        .icon(&lucide::PENCIL),
        MenuRow::new(
            "delete-session",
            "Delete session",
            move |state: &mut State, _| state.begin_delete(&session_id),
        )
        .icon(&lucide::TRASH_2)
        .tone(RowTone::Error)
        .divider_top(),
    ]
}

/// One radio row per mode, the session's own checked.
fn mode_rows(session: &Session) -> Vec<MenuRow> {
    MODE_OPTIONS
        .iter()
        .map(|option| {
            let value = option.value;
            MenuRow::new(
                format!("mode-{value}"),
                option.label,
                move |state: &mut State, _| choose_mode(state, value),
            )
            .radio(value == session.practice.mode)
        })
        .collect()
}

/// "French · B1 · Casual": the phone menu's heading over Rename and Delete.
fn session_summary(state: &State, session: &Session) -> String {
    [
        study_language(state),
        state.settings.level.as_str(),
        format::mode(&session.practice.mode),
    ]
    .join(" · ")
}

/// "Discard this take?", asked over a take still recording. A take that
/// reaches its time limit while it is asked goes on to be checked.
pub(super) fn discard_take(
    state: &State,
    theme: &Theme,
    session: &Session,
    window_width: f32,
    layer: &mut Vec<El>,
) {
    if !session.recording || !menu::is_open(state, DISCARD_TAKE) {
        return;
    }

    let recorded = format::clock(session.practice.elapsed_seconds);
    ConfirmDialog::new(
        DISCARD_TAKE,
        "Discard this take?",
        "Discard take",
        |state: &mut State, _| {
            forget_discard_question(state);
            state.practice_command(CANCEL_RECORDING);
        },
    )
    .description(format!(
        "{recorded} recorded so far. A discarded take is not checked or saved."
    ))
    .cancel_label("Keep recording")
    .tone(ConfirmTone::Destructive)
    .on_cancel(|state: &mut State, _| forget_discard_question(state))
    .build(theme, window_width, layer);
}

/// "Delete this session?", worded as History's delete, so the same
/// question reads the same wherever it is asked.
pub(super) fn delete_session(
    state: &State,
    theme: &Theme,
    session: &Session,
    window_width: f32,
    layer: &mut Vec<El>,
) {
    let Some(session_id) = session.practice.session_id.as_deref() else {
        return;
    };
    if state.history_delete.as_deref() != Some(session_id) {
        return;
    }

    ConfirmDialog::new(
        DELETE_SESSION,
        "Delete this session?",
        "Delete session",
        |state: &mut State, _| state.confirm_delete(),
    )
    .description(format!(
        "“{}” and all its takes, corrections and recordings will be removed. This cannot be undone.",
        session.title()
    ))
    .cancel_label("Keep session")
    .tone(ConfirmTone::Destructive)
    .on_cancel(|state: &mut State, _| state.cancel_delete())
    .build(theme, window_width, layer);
}
