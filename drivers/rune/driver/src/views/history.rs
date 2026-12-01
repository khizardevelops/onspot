// SPDX-License-Identifier: AGPL-3.0-or-later

//! The History screen: past sessions, newest first, with a search over their
//! titles and takes (`history.list`, `history.search`).
//!
//! Opening, renaming and deleting a session arrive with the practice loop (R4).

use rune::{El, Tx, col, row, text};
use rune_kit::TextInput;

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
            .children(entries.iter().map(|entry| session(theme, entry))),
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

fn session(theme: &Theme, entry: &HistoryEntry) -> El {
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

    let session_id = entry.id.clone();
    sheet(theme, &format!("session-{}", entry.id))
        .py(space::SHEET_PADDING)
        .gap(6.0)
        .role("button")
        .label(format!("Open {}", entry.title))
        .focusable(true)
        .hover(theme.kit.c.hover)
        .press(theme.kit.c.pressed)
        .on_press(move |state: &mut State| state.open_session(&session_id))
        .child(heading)
        .child(caption(theme, "facts", &facts.join(" · ")))
        .children(preview)
}
