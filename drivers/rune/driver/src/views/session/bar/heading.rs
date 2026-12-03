// SPDX-License-Identifier: AGPL-3.0-or-later

//! The bar's heading (PracticeScreen.svelte's `heading` snippet): the
//! prompt in the serif of the takes, up to two lines, and the session line
//! under it; or, while the session is being renamed, the rename form.

use rune::{El, Key as KeyName, KeyEvent, TextStyle, Tx, col, row, text};
use rune_kit::TextInput;

use super::{Session, instruction_language, study_language};
use crate::app::State;
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::{fonts, lucide};
use crate::theme::Theme;
use crate::views::format;

/// The prompt (`.prompt-text`: the serif, 600, 1.2 line height): 15px, 14px
/// on phones. Two 18px lines and the 12px session line fill the bar's 48px
/// band exactly, so a long prompt never makes the bar taller.
const PROMPT: TextStyle = fonts::serif(15.0, 600.0, 18.0);
const PHONE_PROMPT: TextStyle = fonts::serif(14.0, 600.0, 16.8);
const PROMPT_LINES: usize = 2;

/// Free flow's prompt (`.freeflow-prompt`: muted, 500).
const FREEFLOW_PROMPT: &str = "Talk about anything you like";
const FREEFLOW_WEIGHT: f32 = 500.0;

/// Why the prompt is in English (`.prompt-language-note`: 12px on 14px
/// lines, one line that never wraps); the prompt keeps to one line above it.
const NOTE: TextStyle = TextStyle::new(12.0, 400.0).lh(14.0);

/// Title · language · level · mode (`.session-line`: 12px on 12px lines).
const SESSION_LINE: TextStyle = TextStyle::new(12.0, 400.0).lh(12.0);

/// The dots between the session line's parts (`margin-inline: 6px`, faint ink).
const SEPARATOR: &str = "·";
const SEPARATOR_MARGIN: f32 = 6.0;

/// The title gives way first, but never to nothing (`min-width: 6ch`: six
/// of Inter's 12px digits).
const TITLE_MIN_WIDTH: f32 = 44.0;

/// Why a session with takes shows its mode but offers no switch.
const MODE_LOCKED_HINT: &str =
    "The mode is fixed once a session has takes. Start a new session to switch.";

/// The rename form (`.rename-form`: 4px apart, 16rem to 28rem wide).
const RENAME_GAP: f32 = 4.0;
const RENAME_MIN_WIDTH: f32 = 256.0;
const RENAME_MAX_WIDTH: f32 = 448.0;

/// The bar's square icon keys (`.icon-button`: 32 x 32).
const ICON_KEY: f32 = 32.0;

pub(super) fn view(state: &State, theme: &Theme, session: &Session) -> El {
    if let Some(form) = rename_form(state, theme, session) {
        return form;
    }

    let mut prompt = col().key("bar-prompt").w_full().min_w(0.0);
    prompt = if session.practice.mode == "freeflow" {
        prompt.child(freeflow_prompt(theme, session))
    } else {
        let fallback = session.practice.prompt.english_fallback;
        prompt
            .child(prompt_text(theme, session, fallback))
            .children(fallback.then(|| language_note(state, theme)))
    };
    if !session.phone {
        prompt = prompt.child(session_line(state, theme, session));
    }
    prompt
}

/// The prompt's style on this window.
fn prompt_style(session: &Session) -> TextStyle {
    if session.phone { PHONE_PROMPT } else { PROMPT }
}

/// The prompt, the page's heading: two lines at most, one with the note under it.
fn prompt_text(theme: &Theme, session: &Session, with_note: bool) -> El {
    let words = session.practice.prompt.text.as_str();
    text(words)
        .key("prompt")
        .role("heading")
        .font(prompt_style(session))
        .color(theme.palette.foreground)
        .w_full()
        .wrap()
        .max_lines(if with_note { 1 } else { PROMPT_LINES })
        .help(words)
}

fn freeflow_prompt(theme: &Theme, session: &Session) -> El {
    text(FREEFLOW_PROMPT)
        .key("prompt")
        .role("heading")
        .font(TextStyle {
            weight: FREEFLOW_WEIGHT,
            ..prompt_style(session)
        })
        .color(theme.palette.muted_foreground)
        .w_full()
        .max_lines(PROMPT_LINES)
}

/// "Shown in English: no prompt could be written in Urdu yet."
fn language_note(state: &State, theme: &Theme) -> El {
    let instruction = instruction_language(state).unwrap_or("your language");
    text(format!(
        "Shown in English: no prompt could be written in {instruction} yet."
    ))
    .key("prompt-language-note")
    .role("status")
    .font(NOTE)
    .color(theme.palette.muted_foreground)
    .w_full()
    .truncate()
}

/// Title · language · level · mode. The dots go between parts, so a short
/// line never starts with one.
fn session_line(state: &State, theme: &Theme, session: &Session) -> El {
    let palette = &theme.palette;
    let muted = |key: &'static str, words: &str| {
        text(words)
            .key(key)
            .font(SESSION_LINE)
            .color(palette.muted_foreground)
            .nowrap()
    };
    let dot = |key: &'static str| {
        text(SEPARATOR)
            .key(key)
            .font(SESSION_LINE)
            .color(palette.faint)
            .ml(SEPARATOR_MARGIN)
            .mr(SEPARATOR_MARGIN)
            .a11y_hidden()
    };

    let title = session.title();
    let mut mode = muted("mode", format::mode(&session.practice.mode));
    if session.locked {
        mode = mode.help(MODE_LOCKED_HINT);
    }

    row()
        .key("session-line")
        .w_full()
        .min_w(0.0)
        .center_y()
        .clip_soft(0.0)
        .child(
            muted("session-title", title)
                .truncate()
                .shrink()
                .min_w(TITLE_MIN_WIDTH)
                .help(title),
        )
        .child(dot("dot-language"))
        .child(muted("language", study_language(state)))
        .child(dot("dot-level"))
        .child(muted("level", &state.settings.level))
        .child(dot("dot-mode"))
        .child(mode)
}

/// The session's name being edited, in place of the prompt: the field, Save,
/// and a key that leaves it as it was. Enter saves and Escape cancels.
fn rename_form(state: &State, theme: &Theme, session: &Session) -> Option<El> {
    let session_id = session.practice.session_id.as_deref()?;
    let (_, draft) = state
        .history_rename
        .as_ref()
        .filter(|(id, _)| id == session_id)?;

    let field = TextInput::new(draft)
        .label("Session name")
        .width(None)
        .on_edit(|state: &mut State| state.edit_history_rename())
        .on_submit(|state: &mut State, _: &mut Tx| state.commit_rename())
        .on_key(|state: &mut State, event: &KeyEvent, _: &mut Tx| {
            let escape = matches!(event.key, KeyName::Escape);
            if escape {
                state.cancel_rename();
            }
            escape
        })
        .build(&theme.kit)
        .key("rename-input")
        .grow(1.0)
        .min_w(0.0)
        .autofocus();
    let save = Key::new(KeyVariant::Primary)
        .label("Save")
        .build(theme, |state: &mut State| state.commit_rename())
        .key("rename-save");
    let cancel = Key::new(KeyVariant::Text)
        .icon(&lucide::X)
        .size(ICON_KEY, ICON_KEY)
        .touch_target()
        .ink(theme.palette.muted_foreground)
        .accessible_name("Cancel rename")
        .build(theme, |state: &mut State| state.cancel_rename())
        .key("rename-cancel");

    Some(
        row()
            .key("rename-form")
            .grow(1.0)
            .min_w(RENAME_MIN_WIDTH)
            .max_w(RENAME_MAX_WIDTH)
            .center_y()
            .gap(RENAME_GAP)
            .child(field)
            .child(save)
            .child(cancel),
    )
}
