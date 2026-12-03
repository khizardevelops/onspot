// SPDX-License-Identifier: AGPL-3.0-or-later

//! The index card's header (`.index-card-header` in AttemptCard.svelte): the
//! take's number on a small round tag, how long it ran and how many words
//! it had, then the translation key and the "…" key, over the red rule.

use rune::{El, TextCase, TextStyle, el, row, text};

use super::CardView;
use super::index_card::RED_RULE_WIDTH;
use super::memory::{CardMenu, TranslationView};
use crate::app::State;
use crate::desk::controls::{Key, KeyShape, KeyVariant};
use crate::desk::{fonts, lucide};

/// The header's padding: `px-4 pt-3 pb-2`, `sm:px-5 sm:pt-3.5` from 640px up.
const PADDING_X: f32 = 16.0;
const PADDING_X_WIDE: f32 = 20.0;
const PADDING_TOP: f32 = 12.0;
const PADDING_TOP_WIDE: f32 = 14.0;
const PADDING_BOTTOM: f32 = 8.0;

/// `gap-2` between the stats and the keys, `gap-1.5` inside the stats,
/// `gap-1` between the keys.
const HEADER_GAP: f32 = 8.0;
const STATS_GAP: f32 = 6.0;
const KEYS_GAP: f32 = 4.0;

/// `.take-pill`: 20 high, `padding: 0 8px` inside a clear 1px border,
/// round, 10px capitals `0.04em` apart on a 16px line.
const PILL_HEIGHT: f32 = 20.0;
const PILL_MIN_WIDTH: f32 = 20.0;
const PILL_PADDING_X: f32 = 8.0;
const PILL_BORDER: f32 = 1.0;
const PILL_TEXT: TextStyle = TextStyle::new(10.0, 400.0)
    .lh(16.0)
    .tracking(fonts::em(10.0, 0.04));

/// `.translate-trigger`: 32 high, `padding: 0 10px`, 12px at 500, on the
/// attempt stage's round keys (`--key-radius: 2rem`).
const TRANSLATE_KEY_HEIGHT: f32 = 32.0;
const TRANSLATE_KEY_PADDING_X: f32 = 10.0;
const TRANSLATE_KEY_RADIUS: f32 = 16.0;
const TRANSLATE_KEY_TEXT: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);
const TRANSLATE_ICON_SIZE: f32 = 14.0;
const TRANSLATE_CHEVRON_SIZE: f32 = 12.0;

/// `.card-icon-button`: 32 by 32, its ellipsis 16.
const ICON_KEY_SIZE: f32 = 32.0;
const ELLIPSIS_SIZE: f32 = 16.0;

/// The selected translation key's edge (`.is-selected`).
const SELECTED_EDGE: f32 = 1.0;

/// The header: the stats at the start, the keys at the end, the red rule under both.
pub fn view(card: &CardView) -> El {
    let (padding_x, padding_top) = if card.phone {
        (PADDING_X, PADDING_TOP)
    } else {
        (PADDING_X_WIDE, PADDING_TOP_WIDE)
    };
    let keys = row()
        .key("keys")
        .center_y()
        .gap(KEYS_GAP)
        .child(translation_key(card))
        .child(actions_key(card));

    row()
        .key("index-card-header")
        .w_full()
        .justify_between()
        .center_y()
        .gap(HEADER_GAP)
        .px(padding_x)
        .pt(padding_top)
        .pb(PADDING_BOTTOM)
        .border_sides([0.0, 0.0, RED_RULE_WIDTH, 0.0], card.ink.red_rule)
        .border_layout()
        .child(stats(card))
        .child(keys)
}

/// "TAKE 2 · 94 sec · 208 words", in the muted ink with faint dots.
fn stats(card: &CardView) -> El {
    let palette = &card.theme.palette;
    let attempt = &card.take.attempt;
    let words = |content: String, key: &str| {
        text(content)
            .key(key)
            .font(fonts::TEXT_XS)
            .color(palette.muted_foreground)
            .nowrap()
    };
    let dot = |key: &str| {
        text("·")
            .key(key)
            .font(fonts::TEXT_XS)
            .color(palette.faint)
            .nowrap()
    };

    row()
        .key("stats")
        .min_w(0.0)
        .center_y()
        .gap(STATS_GAP)
        .child(take_pill(card))
        .child(dot("dot-1"))
        .child(words(
            format!("{} sec", whole_seconds(attempt.duration_sec)),
            "duration",
        ))
        .child(dot("dot-2"))
        .child(words(format!("{} words", attempt.word_count), "word-count"))
}

/// The take's number on a small round tag: raised, and pressed into the
/// card in the accent's ink while it is the active take.
fn take_pill(card: &CardView) -> El {
    let palette = &card.theme.palette;
    let (relief, ink) = if card.active {
        (&card.theme.relief.inset_1, palette.primary)
    } else {
        (&card.theme.relief.raised_1, palette.muted_foreground)
    };

    let mut pill = row()
        .key("take-pill")
        .h(PILL_HEIGHT)
        .min_w(PILL_MIN_WIDTH)
        .px(PILL_PADDING_X + PILL_BORDER)
        .center()
        .radius(PILL_HEIGHT / 2.0)
        .child(
            text(format!("Take {}", card.number))
                .key("label")
                .font(PILL_TEXT)
                .text_case(TextCase::Uppercase)
                .color(ink)
                .nowrap(),
        );
    for shadow in relief {
        pill = pill.box_shadow(*shadow);
    }
    pill
}

/// The translation key: "Translate" until a translation is up, then that
/// translation's name on a raised key in the accent, edged as selected. It
/// opens the translation styles. At phone width only its icons show.
fn translation_key(card: &CardView) -> El {
    let palette = &card.theme.palette;
    let view = card.translation_view();
    let showing = view != TranslationView::Off;
    let (variant, ink) = if showing {
        (KeyVariant::Key, palette.primary)
    } else {
        (KeyVariant::Text, palette.muted_foreground)
    };

    let mut key = Key::new(variant)
        .shape(KeyShape::Rect)
        .icon(&lucide::LANGUAGES)
        .icon_size(TRANSLATE_ICON_SIZE)
        .trailing(&lucide::CHEVRON_DOWN, TRANSLATE_CHEVRON_SIZE)
        .font(TRANSLATE_KEY_TEXT)
        .padding(0.0, TRANSLATE_KEY_PADDING_X)
        .radius(TRANSLATE_KEY_RADIUS)
        .ink(ink)
        .accessible_name("Translation options");
    if !card.phone {
        key = key.label(view.key_label());
    }

    let attempt_id = card.attempt_id().to_owned();
    let key = key
        .build::<State>(card.theme, move |state| {
            super::menus::toggle(state, &attempt_id, CardMenu::Translation);
        })
        .key("key")
        .h(TRANSLATE_KEY_HEIGHT);

    // The selected edge goes over the key's face, which would cover a border of its own.
    let selected_ring = showing.then(|| {
        el().key("selected-edge")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(TRANSLATE_KEY_RADIUS)
            .border(SELECTED_EDGE, palette.primary)
    });
    row()
        .key(card.menu_anchor(CardMenu::Translation))
        .child(key)
        .children(selected_ring)
}

/// "…": replay the recording, sentence playback and the take's voice.
fn actions_key(card: &CardView) -> El {
    let attempt_id = card.attempt_id().to_owned();
    Key::new(KeyVariant::Text)
        .icon(&lucide::ELLIPSIS)
        .icon_size(ELLIPSIS_SIZE)
        .size(ICON_KEY_SIZE, ICON_KEY_SIZE)
        .radius(ICON_KEY_SIZE / 2.0)
        .ink(card.theme.palette.muted_foreground)
        .touch_target()
        .accessible_name("More attempt actions")
        .build::<State>(card.theme, move |state| {
            super::menus::toggle(state, &attempt_id, CardMenu::Actions);
        })
        .key(card.menu_anchor(CardMenu::Actions))
}

/// Whole seconds, rounded down (`wholeSeconds` in utils/clock.ts).
fn whole_seconds(seconds: f64) -> i64 {
    if seconds.is_finite() {
        seconds.max(0.0).floor() as i64
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_count_whole_seconds() {
        assert_eq!(whole_seconds(94.9), 94);
        assert_eq!(whole_seconds(-2.0), 0);
        assert_eq!(whole_seconds(f64::NAN), 0);
    }
}
