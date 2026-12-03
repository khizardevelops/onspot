// SPDX-License-Identifier: AGPL-3.0-or-later

//! "Sentence playback" (the "…" menu's checkbox in AttemptCard.svelte): the
//! take a sentence at a time, each with its own play key, under a hairline.

use rune::{El, TextCase, col, icon, row, text};

use super::CardView;
use super::text::segments::split_sentences;
use crate::app::State;
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::{fonts, lucide};

/// `mt-3` above the list.
const LIST_TOP: f32 = 12.0;

/// `.segment-rule`: a 1px hairline in the card's ink at 20%, `margin-bottom: 0.625rem`.
const RULE_HEIGHT: f32 = 1.0;
const RULE_ALPHA: f32 = 0.2;
const RULE_BOTTOM: f32 = 10.0;

/// The eyebrow: `mb-2`, its icon `size-3.5` (the eyebrow's `gap: 0.375rem`).
const EYEBROW_BOTTOM: f32 = 8.0;
const EYEBROW_ICON_SIZE: f32 = 14.0;
const EYEBROW_GAP: f32 = 6.0;

/// `space-y-1` between sentences; each row `gap-2 rounded-xl px-1.5 py-1.5`.
const ROWS_GAP: f32 = 4.0;
const ROW_GAP: f32 = 8.0;
const ROW_RADIUS: f32 = 12.0;
const ROW_PADDING: f32 = 6.0;

/// `.card-icon-button.segment-button`: 32 square in the brand's ink, its
/// play icon 14, `mt-0.5`.
const PLAY_KEY_SIZE: f32 = 32.0;
const PLAY_ICON_SIZE: f32 = 14.0;
const PLAY_KEY_TOP: f32 = 2.0;

/// The sentence: `font-serif text-sm leading-relaxed`.
const SENTENCE_SIZE: f32 = 14.0;
const SENTENCE_LINE_HEIGHT: f32 = 1.625;

/// The take's sentences, while sentence playback is on and there are several.
pub fn view(card: &CardView) -> Option<El> {
    let attempt = &card.take.attempt;
    let source = attempt
        .corrected_text
        .as_deref()
        .filter(|text| !text.is_empty())
        .unwrap_or(&attempt.transcript);
    let sentences = split_sentences(source);
    if !card.ui.shows_sentences || sentences.len() < 2 {
        return None;
    }

    let palette = &card.theme.palette;
    let rule = rune::el()
        .key("segment-rule")
        .w_full()
        .h(RULE_HEIGHT)
        .mb(RULE_BOTTOM)
        .radius(RULE_HEIGHT)
        .fill(palette.foreground.alpha(palette.foreground.a * RULE_ALPHA));
    let eyebrow = row()
        .key("eyebrow")
        .center_y()
        .gap(EYEBROW_GAP)
        .mb(EYEBROW_BOTTOM)
        .child(icon(&lucide::LIST_MUSIC, EYEBROW_ICON_SIZE).color(palette.faint))
        .child(
            text("Sentence playback")
                .font(fonts::EYEBROW)
                .text_case(TextCase::Uppercase)
                .color(palette.faint),
        );
    let rows = sentences
        .iter()
        .enumerate()
        .map(|(position, sentence)| sentence_row(card, position, sentence));

    Some(
        col()
            .key("sentences")
            .w_full()
            .mt(LIST_TOP)
            .child(rule)
            .child(eyebrow)
            .child(col().key("rows").w_full().gap(ROWS_GAP).children(rows)),
    )
}

/// One sentence and its play key.
fn sentence_row(card: &CardView, position: usize, sentence: &str) -> El {
    let palette = &card.theme.palette;
    // Playing one sentence is a core request the Rune driver does not make
    // yet; the key is drawn so the list reads the same.
    let play = Key::new(KeyVariant::Text)
        .icon(&lucide::PLAY)
        .icon_size(PLAY_ICON_SIZE)
        .size(PLAY_KEY_SIZE, PLAY_KEY_SIZE)
        .radius(PLAY_KEY_SIZE / 2.0)
        .ink(palette.brand)
        .touch_target()
        .accessible_name(format!("Play sentence {}", position + 1))
        .build::<State>(card.theme, |_| {})
        .key("play")
        .mt(PLAY_KEY_TOP);
    let words = text(sentence)
        .key("sentence")
        .font(fonts::serif(
            SENTENCE_SIZE,
            400.0,
            SENTENCE_SIZE * SENTENCE_LINE_HEIGHT,
        ))
        .color(palette.foreground)
        .wrap()
        .grow(1.0)
        .min_w(0.0);

    row()
        .key(format!("sentence-{position}"))
        .w_full()
        .gap(ROW_GAP)
        .padding(ROW_PADDING)
        .radius(ROW_RADIUS)
        .hover_fill(palette.surface_2)
        .child(play)
        .child(words)
}
