// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settings → Your data: where practice data lives, a backup of everything,
//! and restoring one (the Svelte `DataSettings` storage rows).

use rune::{El, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant};

use super::parts::{caption, section, setting_row, value};
use crate::app::State;
use crate::copy::error_copy;
use crate::data::{BackupStep, Outcome, RestoreStep};
use crate::theme::Theme;

pub fn section_view(state: &State, theme: &Theme) -> El {
    section(
        theme,
        "your-data",
        "Your data",
        None,
        vec![
            setting_row(
                theme,
                "row-database",
                "Database",
                Some("Sessions, takes, corrections, recordings and cached voice audio"),
                value(theme, "where", "On this device (SQLite)"),
            ),
            backup_row(state, theme),
            restore_row(state, theme),
        ],
    )
}

fn backup_row(state: &State, theme: &Theme) -> El {
    let step = state.data.backup.step;
    let words = match step {
        BackupStep::Idle => "Export .sqlite",
        BackupStep::ChoosingFile => "Choosing where…",
        BackupStep::Saving => "Exporting…",
    };
    let export = Button::new(words)
        .disabled(step != BackupStep::Idle)
        .on_press_tx(|state: &mut State, tx: &mut Tx| state.export_database(tx))
        .build(&theme.kit)
        .key("export-database");

    with_outcome(
        theme,
        "export",
        setting_row(
            theme,
            "row-export",
            "Export database",
            Some(
                "Everything in one .sqlite file: sessions, recordings, settings and cached \
                 voices. API keys and downloaded models stay out.",
            ),
            export,
        ),
        state.data.backup.outcome.as_ref(),
    )
}

fn restore_row(state: &State, theme: &Theme) -> El {
    let hint =
        "Replaces everything on this device with an onspot .sqlite backup. You confirm first.";
    let row_with = |control: El| {
        setting_row(
            theme,
            "row-restore",
            "Restore database",
            Some(hint),
            control,
        )
    };

    let restore = match &state.data.restore.step {
        RestoreStep::Staged { file_name } => return staged_restore(theme, file_name, hint),
        RestoreStep::Idle => row_with(restore_button(theme, "Restore .sqlite", false)),
        RestoreStep::ChoosingFile => row_with(restore_button(theme, "Choosing a file…", true)),
        RestoreStep::Checking => row_with(restore_button(theme, "Checking…", true)),
        RestoreStep::Restoring => row_with(restore_button(theme, "Restoring…", true)),
    };
    with_outcome(
        theme,
        "restore",
        restore,
        state.data.restore.outcome.as_ref(),
    )
}

fn restore_button(theme: &Theme, words: &str, busy: bool) -> El {
    Button::new(words)
        .disabled(busy)
        .on_press_tx(|state: &mut State, tx: &mut Tx| state.choose_restore(tx))
        .build(&theme.kit)
        .key("restore-database")
}

/// The question a checked backup waits on: replacing everything is not undone.
fn staged_restore(theme: &Theme, file_name: &str, hint: &str) -> El {
    let controls = row()
        .key("restore-controls")
        .gap(8.0)
        .child(
            Button::new("Replace everything")
                .on_press(|state: &mut State| state.confirm_restore())
                .build(&theme.kit)
                .key("restore-confirm"),
        )
        .child(
            Button::new("Keep my data")
                .variant(ButtonVariant::Ghost)
                .on_press(|state: &mut State| state.cancel_restore())
                .build(&theme.kit)
                .key("restore-cancel"),
        );

    col()
        .key("restore")
        .w_full()
        .py(10.0)
        .gap(8.0)
        .role("alert")
        .child(
            text("Restore database")
                .key("label")
                .font(theme.kit.ty.ui_medium)
                .color(theme.desk.ink),
        )
        .child(caption(theme, "hint", hint))
        .child(
            text(format!(
                "Replace everything on this device with {file_name}? Your current sessions, \
                 takes and settings go; export first if you may want them back."
            ))
            .key("question")
            .w_full()
            .wrap()
            .font(theme.kit.ty.body)
            .color(theme.desk.warn),
        )
        .child(controls)
}

/// A row with the line its last action ended on underneath it.
pub(super) fn with_outcome(theme: &Theme, key: &str, setting: El, outcome: Option<&Outcome>) -> El {
    let line = outcome.map(|outcome| match outcome {
        Outcome::Done(words) => text(words.as_str())
            .key("outcome")
            .w_full()
            .wrap()
            .font(theme.kit.ty.caption())
            .color(theme.desk.good)
            .role("status"),
        Outcome::Failed(error) => {
            let copy = error_copy(&error.code);
            col()
                .key("outcome")
                .w_full()
                .gap(2.0)
                .role("alert")
                .child(
                    text(copy.title)
                        .key("title")
                        .w_full()
                        .wrap()
                        .font(theme.kit.ty.caption())
                        .color(theme.desk.error),
                )
                .child(caption(theme, "detail", copy.detail))
        }
    });

    col()
        .key(key)
        .w_full()
        .pb(if line.is_some() { 10.0 } else { 0.0 })
        .child(setting)
        .children(line)
}
