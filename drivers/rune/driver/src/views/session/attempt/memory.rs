// SPDX-License-Identifier: AGPL-3.0-or-later

//! What one attempt card remembers between frames that the core does not:
//! how far each section is open, which view of the correct version shows,
//! which translation is up, and the sizes its fitting is measured from.
//! Svelte keeps the same in each component's `$state`.

/// How much of a folding section is on screen (`Extent` in AttemptTrack.svelte).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extent {
    Hidden,
    /// A window of a few lines the text scrolls in.
    Part,
    Full,
}

/// The card's three spoken sections.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    /// "You said": the transcript.
    Said,
    /// "Did you mean to say?": the correct version.
    Corrected,
    /// The explanation and its follow-up question.
    Explanation,
}

impl Section {
    /// Its key part, for element keys.
    pub fn key(self) -> &'static str {
        match self {
            Self::Said => "said",
            Self::Corrected => "corrected",
            Self::Explanation => "explanation",
        }
    }
}

/// Which translation the sticky note shows (`TranslationView` in AttemptCard.svelte).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranslationView {
    /// No note: nothing is translated (or paid for) unasked.
    Off,
    Idiomatic,
    Literal,
    WordForWord,
    /// All three, compared.
    All,
}

impl TranslationView {
    /// The translation styles in the menu's order.
    pub const ALL: [Self; 5] = [
        Self::Idiomatic,
        Self::Literal,
        Self::WordForWord,
        Self::All,
        Self::Off,
    ];

    /// The menu's name for it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Hide translation",
            Self::Idiomatic => "Idiomatic",
            Self::Literal => "Literal",
            Self::WordForWord => "Word-for-word",
            Self::All => "Compare all three",
        }
    }

    /// What the card's translation key says while this view is up.
    pub fn key_label(self) -> &'static str {
        match self {
            Self::Off => "Translate",
            Self::All => "Compare",
            other => other.label(),
        }
    }
}

/// One card's memory. Each `Option` is `None` until the learner chooses, so
/// the card's own default applies (which can depend on the take).
#[derive(Clone, Debug, Default)]
pub struct CardUi {
    /// How far each section is open, as last chosen.
    pub said_extent: Option<Extent>,
    pub corrected_extent: Option<Extent>,
    pub explanation_extent: Option<Extent>,
    /// Each section's text height as last laid out (`contentHeight`), which
    /// decides whether a partial view is worth offering.
    pub said_height: f32,
    pub corrected_height: f32,
    pub explanation_height: f32,
    /// "Hide changes": the correct version as clean text, without its marks.
    pub hides_changes: bool,
    /// "Whole text": the whole correct version rather than its fixed parts.
    pub shows_whole_correction: bool,
    /// "Show/Hide English" under the follow-up question.
    pub shows_follow_up_translation: Option<bool>,
    /// The sticky note's translation.
    pub translation_view: Option<TranslationView>,
    /// Which idiomatic variant is on the note: the primary translation is page 0.
    pub idiomatic_page: usize,
    /// "Each word": the word-for-word breakdown under its translation.
    pub shows_word_breakdown: Option<bool>,
    /// "Sentence playback" from the card's menu.
    pub shows_sentences: bool,
    /// The voice list is open inside the card's menu.
    pub voice_list_open: bool,
}

impl CardUi {
    /// The extent the learner last chose for `section`.
    pub fn chosen_extent(&self, section: Section) -> Option<Extent> {
        match section {
            Section::Said => self.said_extent,
            Section::Corrected => self.corrected_extent,
            Section::Explanation => self.explanation_extent,
        }
    }

    pub fn set_extent(&mut self, section: Section, extent: Extent) {
        let slot = match section {
            Section::Said => &mut self.said_extent,
            Section::Corrected => &mut self.corrected_extent,
            Section::Explanation => &mut self.explanation_extent,
        };
        *slot = Some(extent);
    }

    /// The translation on the sticky note: the learner's choice, else every
    /// translation on a sample card and none on a live one (nothing is
    /// translated, or paid for, unasked).
    pub fn translation_view(&self, shows_every_text: bool) -> TranslationView {
        self.translation_view.unwrap_or(if shows_every_text {
            TranslationView::All
        } else {
            TranslationView::Off
        })
    }

    /// The section's text height as last laid out; 0 before its first layout.
    pub fn content_height(&self, section: Section) -> f32 {
        match section {
            Section::Said => self.said_height,
            Section::Corrected => self.corrected_height,
            Section::Explanation => self.explanation_height,
        }
    }

    /// Records the section's laid-out text height; returns whether it changed.
    /// A hidden section is not laid out, so a zero keeps the last height.
    pub fn record_content_height(&mut self, section: Section, height: f32) -> bool {
        /// Moves smaller than this are layout rounding, not a new height.
        const HEIGHT_EPSILON: f32 = 0.5;

        let slot = match section {
            Section::Said => &mut self.said_height,
            Section::Corrected => &mut self.corrected_height,
            Section::Explanation => &mut self.explanation_height,
        };
        let changed = height > 0.0 && (height - *slot).abs() > HEIGHT_EPSILON;
        if changed {
            *slot = height;
        }
        changed
    }
}

/// The card's two menus. One menu is open at a time in the whole app
/// (`State::open_picker`); `CardsUi::menu_owner` says on which card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardMenu {
    /// The translation styles, from the translation key.
    Translation,
    /// "…": replay, sentence playback and the take's voice.
    Actions,
}

impl CardMenu {
    /// Its key in `State::open_picker`.
    pub fn picker_key(self) -> &'static str {
        match self {
            Self::Translation => "attempt-translation-menu",
            Self::Actions => "attempt-actions-menu",
        }
    }
}
