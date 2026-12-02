// SPDX-License-Identifier: AGPL-3.0-or-later

//! The History screen: past sessions, newest first, with a search over their
//! titles and takes (`history.list`, `history.search`).
//!
//! Opening, renaming and deleting a session live here (R4).

use rune::{El, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, TextInput};

use super::parts::{Tone, badge, caption, empty_state, page, sheet};
use super::{failure, format};
use crate::app::{Loaded, State};
use crate::core_host::HistoryEntry;
use crate::theme::{Theme, space};

/// The most of a take's transcript a row previews, in characters.
const PREVIEW_CHARACTERS: usize = 140;

pub fn view(state: &State, theme: &Theme) -> El {
    let search = TextInput::new(&state.history_query)
        .label("Search history")
        .placeholder("Search titles and takes")
        .leading_icon(&rune_kit::glyphs::SEARCH)
        .clear_button()
        .width(None)
        .on_edit(|state: &mut State| &mut state.history_query)
        .on_change(|state: &mut State, _: &mut Tx| state.search_history())
        .build(&theme.kit)
        .key("history-search");

    let list = match &state.history {
        Loaded::Loading => caption(theme, "loading", "Reading your sessions…"),
        Loaded::Failed(error) => failure::inline(theme, "history-failed", error),
        Loaded::Ready(entries) if entries.is_empty() => empty(state, theme),
        Loaded::Ready(entries) => col()
            .key("sessions")
            .gap(12.0)
            .children(entries.iter().map(|entry| session(state, theme, entry))),
    };

    page(theme, "history", "History", [search, list])
}

fn empty(state: &State, theme: &Theme) -> El {
    let query = state.history_query.text.trim();
    if query.is_empty() {
        empty_state(
            theme,
            "history-empty",
            "No sessions yet",
            "Your practice sessions appear here once you record a take.",
        )
    } else {
        empty_state(
            theme,
            "history-no-match",
            "Nothing matches",
            &format!("No session title or take contains “{query}”."),
        )
    }
}

fn session(state: &State, theme: &Theme, entry: &HistoryEntry) -> El {
    let takes = match entry.take_count {
        1 => String::from("1 take"),
        count => format!("{count} takes"),
    };
    let mut facts = vec![format::date(&entry.started_at), takes];
    if entry.speaking_seconds > 0.0 {
        facts.push(format::duration(entry.speaking_seconds));
    }

    let heading = row()
        .key("heading")
        .w_full()
        .gap(10.0)
        .center_y()
        .child(
            text(entry.title.as_str())
                .key("title")
                .max_lines(1)
                .font(theme.kit.ty.body_medium)
                .color(theme.desk.ink)
                .grow(1.0)
                .min_w(0.0),
        )
        .child(badge(
            theme,
            "mode",
            format::mode(&entry.mode),
            Tone::Neutral,
        ));

    let preview = entry.first_transcript.as_deref().map(|transcript| {
        text(format::clip(transcript, PREVIEW_CHARACTERS))
            .key("preview")
            .w_full()
            .wrap()
            .max_lines(2)
            .font(theme.kit.ty.text_small)
            .color(theme.desk.muted)
    });

    let card = sheet(theme, &format!("session-{}", entry.id))
        .py(space::SHEET_PADDING)
        .gap(6.0)
        .child(heading)
        .child(caption(theme, "facts", &facts.join(" · ")))
        .children(preview);

    if let Some((_, draft)) = state
        .history_rename
        .as_ref()
        .filter(|(id, _)| id == &entry.id)
    {
        let input = TextInput::new(draft)
            .label("Session title")
            .width(None)
            .on_edit(|state: &mut State| state.edit_history_rename())
            .on_submit(|state: &mut State, _: &mut Tx| state.commit_rename())
            .build(&theme.kit)
            .key(format!("rename-title-{}", entry.id));
        let controls = row()
            .key("rename-controls")
            .gap(8.0)
            .child(
                Button::new("Save")
                    .on_press(|state: &mut State| state.commit_rename())
                    .build(&theme.kit)
                    .key("rename-save"),
            )
            .child(
                Button::new("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .on_press(|state: &mut State| state.cancel_rename())
                    .build(&theme.kit)
                    .key("rename-cancel"),
            );
        return card.child(input).child(controls);
    }

    if state.history_delete.as_deref() == Some(entry.id.as_str()) {
        let controls = row()
            .key("delete-controls")
            .gap(8.0)
            .child(
                Button::new("Delete session")
                    .on_press(|state: &mut State| state.confirm_delete())
                    .build(&theme.kit)
                    .key("delete-confirm"),
            )
            .child(
                Button::new("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .on_press(|state: &mut State| state.cancel_delete())
                    .build(&theme.kit)
                    .key("delete-cancel"),
            );
        return card
            .child(caption(
                theme,
                "delete-question",
                "Delete this session and all its takes?",
            ))
            .child(controls);
    }

    let id = entry.id.clone();
    let session_id = id.clone();
    let rename_id = id.clone();
    let title = entry.title.clone();
    let controls = row()
        .key("actions")
        .gap(8.0)
        .child(
            Button::new("Open")
                .on_press(move |state: &mut State| state.open_session(&session_id))
                .build(&theme.kit)
                .key(format!("open-{}", entry.id)),
        )
        .child(
            Button::new("Rename")
                .variant(ButtonVariant::Ghost)
                .on_press(move |state: &mut State| state.begin_rename(&rename_id, &title))
                .build(&theme.kit)
                .key(format!("rename-{}", entry.id)),
        )
        .child(
            Button::new("Delete")
                .variant(ButtonVariant::Ghost)
                .on_press(move |state: &mut State| state.begin_delete(&id))
                .build(&theme.kit)
                .key(format!("delete-{}", entry.id)),
        );
    card.child(controls)
}
