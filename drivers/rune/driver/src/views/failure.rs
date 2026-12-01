// SPDX-License-Identifier: AGPL-3.0-or-later

//! How a failure reads: the copy table's words, and the code for a report.

use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant};

use super::parts::{body, caption, page, sheet};
use crate::app::State;
use crate::copy::error_copy;
use crate::core_host::CoreError;
use crate::theme::Theme;

/// The whole window when the core could not start.
pub fn boot_failed(theme: &Theme, error: &CoreError) -> El {
    page(
        theme,
        "boot-failed",
        "onspot could not start",
        [inline(theme, "boot-error", error)],
    )
}

/// A failure in place of what could not load.
pub fn inline(theme: &Theme, key: &str, error: &CoreError) -> El {
    let copy = error_copy(&error.code);
    sheet(theme, key)
        .py(20.0)
        .gap(6.0)
        .role("alert")
        .child(
            text(copy.title)
                .key("title")
                .w_full()
                .wrap()
                .font(theme.kit.ty.body_medium)
                .color(theme.desk.error),
        )
        .child(body(theme, "detail", copy.detail))
        .child(caption(theme, "code", &format!("Code: {}", error.code)).selectable(true))
}

/// A banner over the screen for a write that failed; Escape or Dismiss clears it.
pub fn notice(theme: &Theme, error: &CoreError) -> El {
    let copy = error_copy(&error.code);
    let words = col()
        .key("words")
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            text(copy.title)
                .key("title")
                .font(theme.kit.ty.ui_medium)
                .color(theme.desk.error),
        )
        .child(caption(theme, "detail", copy.detail));
    let dismiss = Button::new("Dismiss")
        .variant(ButtonVariant::Ghost)
        .on_press(|state: &mut State| state.notice = None)
        .build(&theme.kit)
        .key("dismiss");

    row()
        .key("notice")
        .w_full()
        .px(20.0)
        .py(10.0)
        .gap(12.0)
        .center_y()
        .fill(theme.desk.error_soft)
        .role("alert")
        .child(words)
        .child(dismiss)
}
