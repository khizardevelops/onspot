// SPDX-License-Identifier: AGPL-3.0-or-later

//! The card's two menus (AttemptCard.svelte's `translationItems` and
//! `actionItems`): the translation styles under the translation key, and
//! replay and sentence playback under "…". Like every menu they are drawn in
//! the root's overlays, beside the key that opened them.

use rune::El;
use rune_kit::Placement;

use super::memory::{CardMenu, TranslationView};
use crate::app::State;
use crate::desk::lucide;
use crate::theme::Theme;
use crate::views::menu::{self, Menu, MenuRow};

/// Opens `menu` on the card for `attempt_id`, or closes it when it is the
/// one open there. A press on another card's key moves the menu to that card.
pub fn toggle(state: &mut State, attempt_id: &str, card_menu: CardMenu) {
    let key = card_menu.picker_key();
    let on_this_card = state.session.cards.menu_owner.as_deref() == Some(attempt_id);
    if menu::is_open(state, key) && on_this_card {
        menu::close(state, key);
        return;
    }
    state.open_picker = Some(key);
    state.session.cards.menu_owner = Some(attempt_id.to_owned());
}

/// Mounts the open card menu, if any, into the root's overlays.
pub fn overlays(state: &State, theme: &Theme, layer: &mut Vec<El>) {
    let Some(attempt_id) = state.session.cards.menu_owner.as_deref() else {
        return;
    };
    let Some(take) = state.practice.as_ref().and_then(|practice| {
        practice
            .attempts
            .iter()
            .find(|take| take.attempt.id == attempt_id)
    }) else {
        return;
    };
    let ui = state.session.cards.card(attempt_id);
    let anchor = |card_menu: CardMenu| super::menu_anchor(attempt_id, card_menu);

    translation_menu(
        attempt_id,
        ui.translation_view(super::shows_every_text(state)),
        anchor(CardMenu::Translation),
    )
    .build(state, theme, layer);
    actions_menu(
        attempt_id,
        take.attempt.audio_key.is_some(),
        ui.shows_sentences,
        anchor(CardMenu::Actions),
    )
    .build(state, theme, layer);
}

/// "Translation style": the five views as radio rows, then regenerating.
fn translation_menu(attempt_id: &str, current: TranslationView, anchor: String) -> Menu {
    let styles = TranslationView::ALL
        .into_iter()
        .enumerate()
        .map(|(position, view)| {
            let id = attempt_id.to_owned();
            let row = MenuRow::new(format!("view-{position}"), view.label(), move |state, _| {
                let card = state.session.cards.card_mut(&id);
                card.translation_view = Some(view);
                card.idiomatic_page = 0;
            })
            .radio(view == current);
            if view == TranslationView::Off {
                row.divider_bottom()
            } else {
                row
            }
        })
        .collect();

    // Regenerating asks the core for new translations, which the Rune
    // driver cannot request yet; the row shows so the menu reads the same.
    let regenerate = MenuRow::new("regenerate", "Regenerate saved translations", |_, _| {})
        .icon(&lucide::ROTATE_CCW);

    Menu::new(CardMenu::Translation.picker_key(), anchor)
        .placement(Placement::BottomEnd)
        .section("Translation style", styles)
        .row(regenerate)
}

/// "…": the learner's own recording, and the take read a sentence at a time.
fn actions_menu(
    attempt_id: &str,
    has_recording: bool,
    shows_sentences: bool,
    anchor: String,
) -> Menu {
    let replay = has_recording.then(|| {
        let id = attempt_id.to_owned();
        MenuRow::new("replay", "Replay your recording", move |state, _| {
            if state.core.is_some() {
                state.play_recording(&id);
            }
        })
        .icon(&lucide::ROTATE_CCW)
    });
    let id = attempt_id.to_owned();
    let sentences = MenuRow::new("segments", "Sentence playback", move |state, _| {
        let card = state.session.cards.card_mut(&id);
        card.shows_sentences = !card.shows_sentences;
    })
    .icon(&lucide::LIST_MUSIC)
    .radio(shows_sentences);

    Menu::new(CardMenu::Actions.picker_key(), anchor)
        .placement(Placement::BottomEnd)
        .rows(replay)
        .row(sentences)
}
