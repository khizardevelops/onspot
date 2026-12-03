// SPDX-License-Identifier: AGPL-3.0-or-later

//! One take as an index card (AttemptCard.svelte): the header, what was
//! said, the correct version, the explanation and its follow-up, sentence
//! playback and the translation note. The parts are in `attempt/`; this
//! module puts them on the card and keeps what the cards remember.

use std::collections::HashMap;
use std::rc::Rc;

use onspot_adapter_llm_openai::explanation::separate_follow_up;
use onspot_app::AttemptView;
use rune::{El, TextCase, TextStyle, col, icon, row, text};

use super::attempt::marks::{self, ChangeMarks, TextLook};
use super::attempt::memory::{CardUi, Extent, Section};
use super::attempt::text::fit::FitText;
use super::attempt::text::passages::corrected_passages;
use super::attempt::text::words::{layout_length, same_words};
use super::attempt::track::{self, Track};
use super::attempt::translation_note::{self, Translations};
use super::attempt::{CardView, explanation, header, index_card, menus, pencil, sentences};
use crate::app::State;
use crate::desk::{fonts, lucide};
use crate::theme::Theme;

/// What the cards remember between frames that the core does not: each
/// card's folds, views and measured sizes, which card a menu is open on, and
/// the widths their text is fitted to.
#[derive(Default, Debug)]
pub struct CardsUi {
    cards: HashMap<String, CardUi>,
    /// The card whose menu is open (`State::open_picker` says which menu).
    pub menu_owner: Option<String>,
    /// The width the takes' text is set in, as last laid out (`transcriptWidth`).
    pub text_width: f32,
    /// A card's width, as last laid out: it tells a phone's window.
    pub card_width: f32,
}

impl CardsUi {
    /// What the card for `attempt_id` remembers (its defaults before the learner chooses).
    pub fn card(&self, attempt_id: &str) -> CardUi {
        self.cards.get(attempt_id).cloned().unwrap_or_default()
    }

    pub fn card_mut(&mut self, attempt_id: &str) -> &mut CardUi {
        self.cards.entry(attempt_id.to_owned()).or_default()
    }
}

/// The card's body (`.index-card-lines`): `px-4 pt-3 pb-3.5`, `sm:px-5 sm:pb-4`.
const BODY_PADDING_X: f32 = 16.0;
const BODY_PADDING_X_WIDE: f32 = 20.0;
const BODY_PADDING_TOP: f32 = 12.0;
const BODY_PADDING_BOTTOM: f32 = 14.0;
const BODY_PADDING_BOTTOM_WIDE: f32 = 16.0;

/// `grid gap-3` between the sections.
const SECTIONS_GAP: f32 = 12.0;

/// "Answered: …" under the header (`.answered-prompt`): `pt-2`, serif `text-xs`.
const ANSWERED_TOP: f32 = 8.0;
const ANSWERED_TEXT: TextStyle = fonts::serif(12.0, 400.0, 16.0);

/// Takes run from a sentence to minutes of speech: short ones read large,
/// longer ones shrink toward the floor (`TRANSCRIPT_FIT`).
const TRANSCRIPT_FIT: FitText = FitText {
    min: 15.0,
    max: 24.0,
    target_height: 190.0,
    advance: 0.47,
    line_height: 1.6,
};

/// Narrow cards (phones) get smaller type and tighter lines (`COMPACT_TRANSCRIPT_FIT`).
const COMPACT_TRANSCRIPT_FIT: FitText = FitText {
    min: 15.0,
    max: 19.0,
    target_height: 120.0,
    advance: 0.47,
    line_height: 1.45,
};
const COMPACT_TEXT_WIDTH: f32 = 480.0;

/// A partly open section shows this many lines (`PEEK_TEXT_LINES`, `PEEK_EXPLANATION_LINES`).
const PEEK_TEXT_LINES: f32 = 6.0;
const PEEK_EXPLANATION_LINES: f32 = 5.0;

/// Why the explanation cannot be heard while the core says so.
const EXPLANATION_UNAVAILABLE: &str = "The explanation can't be read aloud right now.";

/// "Correct" beside what was said (`.correct-pill`): 18 high, `padding: 0
/// 7px`, `gap: 3px`, round, 10px capitals at 600 `0.04em` apart, its check 11.
const CORRECT_PILL_HEIGHT: f32 = 18.0;
const CORRECT_PILL_PADDING_X: f32 = 7.0;
const CORRECT_PILL_GAP: f32 = 3.0;
const CORRECT_PILL_ICON: f32 = 11.0;
const CORRECT_PILL_TEXT: TextStyle = TextStyle::new(10.0, 600.0)
    .lh(16.0)
    .tracking(fonts::em(10.0, 0.04));
/// Its edge (`currentcolor / 20%`) and face (`--background` with 2% of it).
const CORRECT_PILL_EDGE_ALPHA: f32 = 0.2;
const CORRECT_PILL_TINT: f32 = 0.02;

/// Two pencil links side by side read as two (`.view-toggle + .view-toggle`).
const VIEW_TOGGLE_GAP: f32 = 8.0;

/// The card's content at its natural height; the stack poses it.
pub fn card(state: &State, theme: &Theme, number: usize, take: &AttemptView, active: bool) -> El {
    let card = CardView::new(state, theme, number, take, active);
    let [stock, edges] = index_card::stock(theme.appearance, card.ink);

    col()
        .key("attempt-card")
        .w_full()
        .min_w(0.0)
        .padding(index_card::PAPER_MARGIN)
        .on_layout_tx(|state: &mut State, [_, _, width, _], tx| {
            if !record_width(&mut state.session.cards.card_width, width) {
                tx.live_only();
            }
        })
        .child(stock)
        .child(edges)
        .child(header::view(&card))
        .children(answered_prompt(state, &card))
        .child(body(state, &card))
}

/// Mounts the open card menu, if any, into the root's overlays.
pub fn overlays(state: &State, theme: &Theme, layer: &mut Vec<El>) {
    menus::overlays(state, theme, layer);
}

/// A take that answered an earlier prompt says which ("Answered: …").
fn answered_prompt(state: &State, card: &CardView) -> Option<El> {
    let asked = card.take.attempt.prompt_text.trim();
    let current = state
        .practice
        .as_ref()
        .map_or("", |practice| practice.prompt.text.trim());
    if asked.is_empty() || asked == current {
        return None;
    }

    let palette = &card.theme.palette;
    let content = format!("Answered: {asked}");
    let label = rune::Span::new(0, "Answered:".len()).color(palette.faint);
    Some(
        rune::rich(content, vec![label])
            .key("answered-prompt")
            .font(ANSWERED_TEXT)
            .color(palette.muted_foreground)
            .wrap()
            .w_full()
            .px(body_padding_x(card))
            .pt(ANSWERED_TOP),
    )
}

fn body_padding_x(card: &CardView) -> f32 {
    if card.phone {
        BODY_PADDING_X
    } else {
        BODY_PADDING_X_WIDE
    }
}

/// The ruled body: the three sections, then sentence playback and the note.
fn body(state: &State, card: &CardView) -> El {
    let translations = Translations::of(
        card.take.attempt.translations.as_ref(),
        &state.settings.instruction_language,
    );
    let bottom = if card.phone {
        BODY_PADDING_BOTTOM
    } else {
        BODY_PADDING_BOTTOM_WIDE
    };

    col()
        .key("index-card-lines")
        .w_full()
        .min_w(0.0)
        .px(body_padding_x(card))
        .pt(BODY_PADDING_TOP)
        .pb(bottom)
        .child(index_card::ruled_lines(card.ink))
        .child(sections(state, card))
        .children(sentences::view(card))
        .children(translation_note::view(card, &translations))
}

/// The three spoken sections, measured for the width their text is fitted to.
fn sections(state: &State, card: &CardView) -> El {
    let fit = text_fit(state.session.cards.text_width);
    let transcript = &card.take.attempt.transcript;
    let size = fit.font_size(layout_length(transcript), state.session.cards.text_width);
    let look = TextLook {
        size,
        line_height: fit.line_height,
    };

    // Measured here, always on screen: a hidden "You said" must not reset the text size.
    col()
        .key("sections")
        .w_full()
        .min_w(0.0)
        .gap(SECTIONS_GAP)
        .on_layout_tx(|state: &mut State, [_, _, width, _], tx| {
            if !record_width(&mut state.session.cards.text_width, width) {
                tx.live_only();
            }
        })
        .child(track::view(card, said_track(card, look)))
        .children(corrected_track(card, look).map(|track| track::view(card, track)))
        .children(explanation_track(state, card).map(|track| track::view(card, track)))
}

/// The fit for text this wide: compact on a narrow card.
fn text_fit(width: f32) -> FitText {
    if width > 0.0 && width < COMPACT_TEXT_WIDTH {
        COMPACT_TRANSCRIPT_FIT
    } else {
        TRANSCRIPT_FIT
    }
}

/// Records a laid-out width; returns whether it changed.
fn record_width(slot: &mut f32, width: f32) -> bool {
    /// Moves smaller than this are layout rounding, not a new width.
    const WIDTH_EPSILON: f32 = 0.5;

    let changed = width > 0.0 && (width - *slot).abs() > WIDTH_EPSILON;
    if changed {
        *slot = width;
    }
    changed
}

/// A few lines of text at this look (`peekHeight`).
fn peek_height(lines: f32, size: f32, line_height: f32) -> f32 {
    (lines * size * line_height).round()
}

/// Plays one of the take's tracks through the core.
fn speaker(attempt_id: &str, kind: &'static str) -> Rc<dyn Fn(&mut State)> {
    let attempt_id = attempt_id.to_owned();
    Rc::new(move |state: &mut State| state.speak_track(&attempt_id, kind))
}

/// "You said": the transcript, starting partly open; "Correct" beside its
/// label when there was nothing to fix.
fn said_track(card: &CardView, look: TextLook) -> Track {
    let attempt = &card.take.attempt;
    let corrected = attempt.corrected_text.as_deref().unwrap_or("");
    let differs = !corrected.is_empty() && !same_words(&attempt.transcript, corrected);
    let has_errors = card
        .take
        .corrections
        .iter()
        .any(|correction| correction.correction.severity == "error");
    let said_correctly = !differs && !has_errors;

    Track {
        section: Section::Said,
        label: "You said",
        audio_name: "what you said",
        unavailable_reason: None,
        play: speaker(card.attempt_id(), "said"),
        peek_height: peek_height(PEEK_TEXT_LINES, look.size, look.line_height),
        default_extent: Extent::Part,
        badge: said_correctly.then(|| correct_pill(card)),
        actions: Vec::new(),
        body: marks::said_text(card, look),
    }
}

/// "Correct": a flat tag tinted with the good ink.
fn correct_pill(card: &CardView) -> El {
    let palette = &card.theme.palette;
    let good = palette.good;
    row()
        .key("correct-pill")
        .h(CORRECT_PILL_HEIGHT)
        .px(CORRECT_PILL_PADDING_X + 1.0)
        .center_y()
        .gap(CORRECT_PILL_GAP)
        .radius(CORRECT_PILL_HEIGHT / 2.0)
        .fill(crate::desk::palette::mix(
            palette.background,
            good,
            CORRECT_PILL_TINT,
        ))
        .border(1.0, good.alpha(good.a * CORRECT_PILL_EDGE_ALPHA))
        .child(icon(&lucide::CHECK, CORRECT_PILL_ICON).color(good))
        .child(
            text("Correct")
                .font(CORRECT_PILL_TEXT)
                .text_case(TextCase::Uppercase)
                .color(good)
                .nowrap(),
        )
}

/// "Did you mean to say?": only when the correct version says something
/// different. It shows the fixed passages, or the whole text on request,
/// each with or without its change marks.
fn corrected_track(card: &CardView, look: TextLook) -> Option<Track> {
    let attempt = &card.take.attempt;
    let corrected = attempt.corrected_text.as_deref().unwrap_or("");
    if corrected.is_empty() || same_words(&attempt.transcript, corrected) {
        return None;
    }

    let passages = corrected_passages(&attempt.transcript, corrected);
    let can_show_parts = !passages.passages.is_empty() && !passages.covers_whole_text;
    let shows_parts = can_show_parts && !card.ui.shows_whole_correction;
    let change_marks = (!card.ui.hides_changes).then_some(ChangeMarks {
        passages: &passages,
    });
    let body = if shows_parts {
        marks::corrected_passages(card, corrected, &passages, change_marks, look)
    } else {
        marks::corrected_whole(card, corrected, change_marks, look)
    };

    Some(Track {
        section: Section::Corrected,
        label: "Did you mean to say?",
        audio_name: "the correct version",
        unavailable_reason: None,
        play: speaker(card.attempt_id(), "corrected"),
        peek_height: peek_height(PEEK_TEXT_LINES, look.size, look.line_height),
        default_extent: Extent::Full,
        badge: None,
        actions: correction_view_toggles(card, can_show_parts),
        body,
    })
}

/// "Hide changes" / "Show changes", and "Whole text" / "Fixes only" when the
/// fixes are only part of the text.
fn correction_view_toggles(card: &CardView, can_show_parts: bool) -> Vec<El> {
    let hides_changes = card.ui.hides_changes;
    let id = card.attempt_id().to_owned();
    let changes = pencil::link(
        card,
        "changes",
        if hides_changes {
            "Show changes"
        } else {
            "Hide changes"
        },
        if hides_changes {
            "Show what changed from what you said"
        } else {
            "Show the clean correct version"
        },
        move |state: &mut State| {
            state.session.cards.card_mut(&id).hides_changes = !hides_changes;
        },
    );

    let whole = can_show_parts.then(|| {
        let shows_whole = card.ui.shows_whole_correction;
        let id = card.attempt_id().to_owned();
        pencil::link(
            card,
            "whole",
            if shows_whole {
                "Fixes only"
            } else {
                "Whole text"
            },
            if shows_whole {
                "Show the fixes only"
            } else {
                "Show the whole text"
            },
            move |state: &mut State| {
                state.session.cards.card_mut(&id).shows_whole_correction = !shows_whole;
            },
        )
        .ml(VIEW_TOGGLE_GAP)
    });

    std::iter::once(changes).chain(whole).collect()
}

/// The explanation and its follow-up question, when the take has either.
fn explanation_track(state: &State, card: &CardView) -> Option<Track> {
    let attempt = &card.take.attempt;
    let markup = attempt.explanation.as_deref().unwrap_or("");
    let (parts, asked) = separate_follow_up(markup);
    let question = attempt
        .follow_up
        .as_ref()
        .map(|follow_up| follow_up.question.clone())
        .filter(|question| !question.is_empty())
        .or(asked)
        .unwrap_or_default();
    if parts.is_empty() && question.is_empty() {
        return None;
    }

    let translation = attempt
        .follow_up
        .as_ref()
        .map_or("", |follow_up| follow_up.translation.as_str());
    let paragraph = (!parts.is_empty()).then(|| explanation::paragraph(card, &parts));
    let follow_up = (!question.is_empty()).then(|| {
        explanation::follow_up(
            card,
            &question,
            translation,
            !parts.is_empty(),
            speaker(card.attempt_id(), "follow_up"),
        )
    });
    let explanation_heard = state
        .practice
        .as_ref()
        .is_none_or(|practice| practice.explanation_audio_available);
    let unavailable =
        (!card.shows_every_text && !explanation_heard).then(|| EXPLANATION_UNAVAILABLE.to_owned());

    Some(Track {
        section: Section::Explanation,
        label: "Explanation",
        audio_name: "the explanation",
        unavailable_reason: unavailable,
        play: speaker(card.attempt_id(), "explanation"),
        peek_height: peek_height(
            PEEK_EXPLANATION_LINES,
            explanation::EXPLANATION_SIZE,
            explanation::EXPLANATION_LINE_HEIGHT,
        ),
        default_extent: Extent::Full,
        badge: None,
        actions: Vec::new(),
        body: col()
            .key("explanation")
            .w_full()
            .min_w(0.0)
            .children(paragraph)
            .children(follow_up),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_card_sets_its_text_compact() {
        assert_eq!(text_fit(390.0), COMPACT_TRANSCRIPT_FIT);
        assert_eq!(text_fit(760.0), TRANSCRIPT_FIT);
        assert_eq!(text_fit(0.0), TRANSCRIPT_FIT);
    }

    #[test]
    fn peeks_are_whole_points() {
        assert_eq!(peek_height(5.0, 15.0, 1.625), 122.0);
        assert_eq!(peek_height(6.0, 21.5, 1.6), 206.0);
    }

    #[test]
    fn widths_change_only_past_rounding() {
        let mut width = 0.0;
        assert!(record_width(&mut width, 600.0));
        assert!(!record_width(&mut width, 600.2));
        assert!(!record_width(&mut width, 0.0));
        assert_eq!(width, 600.0);
    }
}
