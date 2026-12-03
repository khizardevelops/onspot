// SPDX-License-Identifier: AGPL-3.0-or-later

//! The parts of an attempt card (AttemptCard.svelte and the components it
//! draws): its paper, header, spoken sections, marked text, explanation,
//! translation note and menus. `attempt_card` puts them together.

pub mod explanation;
pub mod header;
pub mod index_card;
pub mod marks;
pub mod memory;
pub mod menus;
pub mod pencil;
pub mod sentences;
pub mod text;
pub mod track;
pub mod translation_note;

use onspot_app::AttemptView;

use self::index_card::IndexInk;
use self::memory::{CardMenu, CardUi, TranslationView};
use crate::app::State;
use crate::theme::Theme;

/// Below this card width the window is a phone's (`@media (max-width:
/// 640px)`): the stack sets each card 94 points inside the stage (its 28pt
/// inset and the timeline's 66pt), and the stage is the window's width there.
const PHONE_CARD_WIDTH: f32 = 640.0 - 94.0;

/// Everything one card's parts read while they are drawn.
pub struct CardView<'a> {
    pub theme: &'a Theme,
    pub take: &'a AttemptView,
    /// The take's number in the session, from 1.
    pub number: usize,
    /// The take the session is on.
    pub active: bool,
    /// What the card remembers.
    pub ui: CardUi,
    pub ink: IndexInk,
    /// A sample session's card shows every text open and does no real work
    /// (`showsEveryText = !live`): the Rune still scenes have no core.
    pub shows_every_text: bool,
    /// The window is a phone's (`@media (max-width: 640px)`).
    pub phone: bool,
    /// The language of instruction's name, e.g. "English".
    pub instruction_name: String,
}

impl<'a> CardView<'a> {
    pub fn new(
        state: &State,
        theme: &'a Theme,
        number: usize,
        take: &'a AttemptView,
        active: bool,
    ) -> Self {
        let cards = &state.session.cards;
        let card_width = cards.card_width;
        Self {
            theme,
            take,
            number,
            active,
            ui: cards.card(&take.attempt.id),
            ink: IndexInk::new(theme.appearance),
            shows_every_text: shows_every_text(state),
            phone: card_width > 0.0 && card_width < PHONE_CARD_WIDTH,
            instruction_name: instruction_name(&state.settings.instruction_language),
        }
    }

    pub fn attempt_id(&self) -> &str {
        &self.take.attempt.id
    }

    /// The key a menu's trigger has on this card, which the menu opens beside.
    pub fn menu_anchor(&self, card_menu: CardMenu) -> String {
        menu_anchor(self.attempt_id(), card_menu)
    }

    /// The translation on the sticky note.
    pub fn translation_view(&self) -> TranslationView {
        self.ui.translation_view(self.shows_every_text)
    }

    /// "Each word" is open under the word-for-word translation.
    pub fn shows_word_breakdown(&self) -> bool {
        self.ui
            .shows_word_breakdown
            .unwrap_or(self.shows_every_text)
    }
}

/// A sample session (Settings → Text size's preview, and Rune's still
/// scenes) opens every text and does no real work.
pub fn shows_every_text(state: &State) -> bool {
    state.core.is_none()
}

/// The key of a card's menu trigger: unique across the stack, since the
/// menu finds its trigger by key from the root's overlays.
pub fn menu_anchor(attempt_id: &str, card_menu: CardMenu) -> String {
    format!("take-{attempt_id}-{}", card_menu.picker_key())
}

/// The language of instruction's name (`getInstructionLanguage(id).name`).
fn instruction_name(id: &str) -> String {
    onspot_app::language::catalog()
        .instruction_languages
        .iter()
        .find(|language| language.id == id)
        .map_or_else(|| "English".to_owned(), |language| language.name.clone())
}
