// SPDX-License-Identifier: AGPL-3.0-or-later

//! The bar's keys (PracticeScreen.svelte's `mainAction`, `desktopActions`
//! and `phoneRow` snippets): a new prompt or the discard of a take, the main
//! action, the mode before the first take, and the session menu.

use rune::{El, Icon, TextStyle, el, row};
use serde_json::Value;

use super::dialogs::{SESSION_MENU, SESSION_MENU_TRIGGER, ask_to_discard, forget_discard_question};
use super::progress::{recording_level, work_in_progress};
use super::{Session, setup};
use crate::app::{CANCEL_RECORDING, NEXT_PROMPT, START_RECORDING, STOP_AND_ANALYZE, Screen, State};
use crate::desk::controls::{Key, KeyShape, KeyVariant};
use crate::desk::lucide;
use crate::theme::Theme;
use crate::views::menu;
use crate::views::segmented::{SegmentOption, SegmentSize, SegmentTone, SegmentedControl};
use crate::views::session::{feedback, timeline};

/// The bar's labelled keys (`.bar-action`: 32px tall, 12px side padding,
/// 500 weight): 21px lines with 4.5px above and below inside the 1px edge.
const BAR_ACTION_FONT: TextStyle = TextStyle::new(14.0, 500.0).lh(21.0);
const BAR_ACTION_PADDING: [f32; 2] = [4.5, 12.0];

/// The main action on phones (`--main-action-size`): a round icon key, one
/// step above the touch floor of the tools beside it, so the thumb finds it first.
const MAIN_ACTION_SIZE: f32 = 40.0;

/// The main action's icons: Mic to start, a square to finish.
const START_ICON_SIZE: f32 = 16.0;
const FINISH_ICON_SIZE: f32 = 14.0;

/// The bar's square icon keys (`.icon-button`, `.bar-button`: 32 x 32, no padding).
const ICON_KEY: f32 = 32.0;

/// Feedback's key with the take's error count after its icon
/// (`.bar-button.with-count`: 32px tall, as wide as it needs, 8px side
/// padding; `.bar-count`: 12px mono, 500, tabular figures).
const COUNT_PADDING: [f32; 2] = [7.0, 8.0];
const COUNT: TextStyle = TextStyle::new(12.0, 500.0)
    .family(rune::Family::Mono)
    .lh(12.0)
    .features("'tnum' 1");

/// The rule before the mode switch (`.bar-divider`: 1 x 20, 4px each side).
const DIVIDER_HEIGHT: f32 = 20.0;
const DIVIDER_MARGIN: f32 = 4.0;

/// The modes, in the switch's order; Exam's chosen key is red.
pub(super) const MODE_OPTIONS: [SegmentOption; 3] = [
    SegmentOption {
        value: "exam",
        label: "Exam",
        tone: SegmentTone::Error,
    },
    SegmentOption {
        value: "casual",
        label: "Casual",
        tone: SegmentTone::Brand,
    },
    SegmentOption {
        value: "freeflow",
        label: "Free Flow",
        tone: SegmentTone::Brand,
    },
];

/// Desktop: the prompt's controls beside it in the one row.
pub(super) fn desktop(state: &State, theme: &Theme, session: &Session) -> El {
    let mut actions = row().key("bar-actions").center_y().gap(8.0);
    actions = if session.busy {
        actions.child(work_in_progress(theme, session))
    } else if session.recording {
        actions
            .child(recording_level(state, theme, session))
            .child(discard_key(theme))
    } else {
        actions.child(new_prompt_key(theme))
    };
    actions = actions.child(main_action(state, theme, session));

    // The mode switch is offered only where it can be used: a new session,
    // before its first take (the session line names the mode after that).
    // While that take is recorded or processed it makes room.
    if !session.locked && !session.recording && !session.busy {
        actions = actions
            .child(divider(theme))
            .child(mode_switch(theme, session));
    }
    if session.shows_menu() {
        actions = actions.child(session_menu_key(theme));
    }
    actions
}

/// Phones: the bar's second row, under the prompt: every button, the
/// recording or the progress when there is one, and the main action last,
/// under the thumb. (The navigation menu starts the row.)
pub(super) fn phone_row(state: &State, theme: &Theme, session: &Session) -> El {
    let mut tools = row()
        .key("phone-row")
        .grow(1.0)
        .min_w(0.0)
        .center_y()
        .gap(8.0);
    tools = if session.recording {
        tools
            .child(recording_level(state, theme, session))
            .child(discard_key(theme))
    } else if session.busy {
        tools.child(work_in_progress(theme, session))
    } else {
        tools.child(el().key("spacer").grow(1.0).min_w(0.0).a11y_hidden())
    };

    if !session.recording && !session.busy {
        tools = tools.child(new_prompt_key(theme));
    }
    if !session.practice.attempts.is_empty() {
        tools = tools.child(timeline_key(theme));
    }
    tools = tools.child(feedback_key(state, theme, session));
    if session.shows_menu() {
        tools = tools.child(session_menu_key(theme));
    }
    tools.child(main_action(state, theme, session))
}

/// The bar's one filled key: start speaking (or open setup first), finish
/// the take, or cancel the work in progress. Phones show it as a round icon.
fn main_action(state: &State, theme: &Theme, session: &Session) -> El {
    if session.busy {
        // A slow provider must not hold the learner hostage until its timeout.
        return bar_action(Key::new(KeyVariant::Text).label("Cancel"))
            .build(theme, |state: &mut State| {
                state.practice_command(CANCEL_RECORDING)
            })
            .key("cancel-take");
    }
    if session.recording {
        return take_key(session, &lucide::SQUARE, FINISH_ICON_SIZE, "Finish take")
            .build(theme, |state: &mut State| {
                state.practice_command(STOP_AND_ANALYZE)
            })
            .key("finish-take");
    }
    if session.ready {
        return take_key(session, &lucide::MIC, START_ICON_SIZE, "Start speaking")
            .build(theme, |state: &mut State| {
                forget_discard_question(state);
                state.practice_command(START_RECORDING);
            })
            .key("start-speaking");
    }

    // Until setup is done, the main action is the one way to it, and it
    // names where it goes.
    let missing = setup::missing(state);
    bar_action(Key::new(KeyVariant::Primary).label(setup::destination_label(&missing)))
        .build(theme, |state: &mut State| state.show(Screen::Settings))
        .key("open-settings")
}

/// A labelled key at the bar's height (`.bar-action`).
fn bar_action(key: Key) -> Key {
    let [vertical, horizontal] = BAR_ACTION_PADDING;
    key.font(BAR_ACTION_FONT).padding(vertical, horizontal)
}

/// Start speaking or finish the take: an icon and its words on a desktop,
/// the icon alone in a round key on phones (its words its name).
fn take_key(session: &Session, glyph: &'static Icon, icon_size: f32, words: &str) -> Key {
    let key = Key::new(KeyVariant::Primary)
        .icon(glyph)
        .icon_size(icon_size)
        .accessible_name(words);
    if session.phone {
        key.shape(KeyShape::Round)
            .size(MAIN_ACTION_SIZE, MAIN_ACTION_SIZE)
            .padding(0.0, 0.0)
    } else {
        bar_action(key.label(words))
    }
}

/// One of the bar's square icon keys, in muted ink (`.icon-button`).
fn icon_key(theme: &Theme, glyph: &'static Icon, name: &str) -> Key {
    Key::new(KeyVariant::Text)
        .icon(glyph)
        .size(ICON_KEY, ICON_KEY)
        .padding(0.0, 0.0)
        .touch_target()
        .ink(theme.palette.muted_foreground)
        .accessible_name(name)
}

fn new_prompt_key(theme: &Theme) -> El {
    icon_key(theme, &lucide::SKIP_FORWARD, "New prompt")
        .help("New prompt")
        .build(theme, |state: &mut State| {
            state.practice_command(NEXT_PROMPT)
        })
        .key("new-prompt")
}

/// Throws the take away: at once when it has just started, otherwise after asking.
fn discard_key(theme: &Theme) -> El {
    icon_key(theme, &lucide::X, "Discard this take")
        .help("Discard this take")
        .build(theme, ask_to_discard)
        .key("discard-take")
}

/// The session menu's trigger: rename and delete, or the mode on phones.
fn session_menu_key(theme: &Theme) -> El {
    icon_key(theme, &lucide::MORE_HORIZONTAL, "Session actions")
        .build(theme, |state: &mut State| menu::toggle(state, SESSION_MENU))
        .key(SESSION_MENU_TRIGGER)
}

/// Phones: the session's paper timeline opens from the bar.
fn timeline_key(theme: &Theme) -> El {
    icon_key(theme, &lucide::LAYERS, "Takes in this session")
        .build(theme, timeline::toggle)
        .key("timeline-toggle")
}

/// Phones: Feedback opens as a sheet from the bar, its key carrying the
/// take on top's error count after the icon.
fn feedback_key(state: &State, theme: &Theme, session: &Session) -> El {
    let errors = feedback::error_count(state);
    let name = match errors {
        0 => String::from("Feedback"),
        1 => String::from("Feedback, 1 error"),
        count => format!("Feedback, {count} errors"),
    };
    let mut key = icon_key(theme, &lucide::MESSAGE_SQUARE_TEXT, &name);
    if errors > 0 {
        let [vertical, horizontal] = COUNT_PADDING;
        key = Key::new(KeyVariant::Text)
            .icon(&lucide::MESSAGE_SQUARE_TEXT)
            .label(errors.to_string())
            .font(COUNT)
            .padding(vertical, horizontal)
            .touch_target()
            .ink(theme.palette.muted_foreground)
            .accessible_name(name);
    }
    let window = session.window;
    key.build(theme, move |state: &mut State| {
        feedback::toggle(state, window)
    })
    .key("feedback-toggle")
}

/// The rule before the mode switch (`.bar-divider`).
fn divider(theme: &Theme) -> El {
    el().key("mode-divider")
        .w(1.0)
        .h(DIVIDER_HEIGHT)
        .ml(DIVIDER_MARGIN)
        .mr(DIVIDER_MARGIN)
        .fill(theme.palette.border)
        .a11y_hidden()
}

/// Exam / Casual / Free Flow, for a session with no takes yet.
fn mode_switch(theme: &Theme, session: &Session) -> El {
    SegmentedControl::new(
        "practice-mode",
        "Practice mode",
        &MODE_OPTIONS,
        &session.practice.mode,
    )
    .size(SegmentSize::Small)
    .phone(session.phone)
    .build(theme, choose_mode)
}

/// Switches a new session's mode (the switch, or the phone's menu): the
/// stored setting, which the practice loop follows.
pub(super) fn choose_mode(state: &mut State, mode: &'static str) {
    state.change_setting("mode", Value::from(mode));
}
