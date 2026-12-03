// SPDX-License-Identifier: AGPL-3.0-or-later

//! The spoken explanation as text (ExplanationText.svelte), with its learner
//! highlights (the mistake as said, the correct form, words worth
//! remembering), then the follow-up question, framed by four corner marks
//! like a viewfinder. The question's translation stays hidden until the
//! learner asks for it, so they first try to understand it in the target
//! language.

use std::rc::Rc;

use onspot_adapter_llm_openai::explanation::{ExplanationPart, Highlight};
use rune::{Align, Color, El, Shape, Span, SpanBox, TextStyle, canvas_with, col, rich, row, text};

use super::CardView;
use super::pencil;
use super::text::fit::FitText;
use super::text::words::layout_length;
use crate::app::State;
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::fonts;
use crate::desk::lucide;
use crate::desk::palette::mix;

/// The explanation's type: 15px with relaxed leading (`.explanation-size`,
/// `leading-relaxed`).
pub const EXPLANATION_SIZE: f32 = 15.0;
pub const EXPLANATION_LINE_HEIGHT: f32 = 1.625;

/// A highlight's chip: `padding: 0 0.2em; border-radius: 0.3em` (`.learner-highlight`).
const HIGHLIGHT_PAD_EM: f32 = 0.2;
const HIGHLIGHT_RADIUS_EM: f32 = 0.3;

/// The correct form and the words worth remembering are bold.
const HIGHLIGHT_WEIGHT: f32 = 600.0;

/// The follow-up question sized to its length (`FOLLOW_UP_FIT`), measured
/// against a card at desktop width (`FOLLOW_UP_CONTAINER_PX`).
const FOLLOW_UP_FIT: FitText = FitText {
    min: 12.0,
    max: 22.0,
    target_height: 90.0,
    advance: 0.5,
    line_height: 1.6,
};
const FOLLOW_UP_CONTAINER: f32 = 480.0;

/// The translation is a gloss of the question, not a second question: smaller.
const FOLLOW_UP_GLOSS_RATIO: f32 = 0.78;

/// `.follow-up.after-explanation { margin-top: 0.75rem }`.
const FOLLOW_UP_TOP: f32 = 12.0;

/// `.follow-up { padding: 0.5rem 0.75rem 0.625rem }`.
const FOLLOW_UP_PADDING: [f32; 3] = [8.0, 12.0, 10.0];

/// The follow-up's heading row: `min-h-6`, `gap-x-1.5 gap-y-1`, its play key and label `gap-1`.
const FOLLOW_UP_HEADING_HEIGHT: f32 = 24.0;
const FOLLOW_UP_HEADING_GAP: [f32; 2] = [4.0, 6.0];
const FOLLOW_UP_LABEL_GAP: f32 = 4.0;

/// `.follow-up-label`: 11px, 600, `letter-spacing: 0.12em`, in capitals.
const FOLLOW_UP_LABEL: TextStyle = TextStyle::new(11.0, 600.0)
    .lh(16.5)
    .tracking(fonts::em(11.0, 0.12));

/// `color-mix(in srgb, var(--foreground) 62%, var(--muted-foreground))`.
const QUIET_INK_MUTED_SHARE: f32 = 0.38;

/// The translation's spacing: `padding-top: 0.25rem`, then the collapsible's
/// `padding-bottom: 0.625rem` inside its 1px clear border.
const TRANSLATION_TOP: f32 = 4.0;
const TRANSLATION_BOTTOM: f32 = 10.0;
const COLLAPSIBLE_BORDER: f32 = 1.0;

/// The play key: 28 by 28, its speaker 15 (`.track-play`).
const PLAY_KEY_SIZE: f32 = 28.0;
const PLAY_ICON_SIZE: f32 = 15.0;

/// The viewfinder's corner marks and the dotted line joining them
/// (`--mark-arm`, `--mark-stroke`, `--dot-gap`, the dots' 1.5px every 5px).
const MARK_ARM: f32 = 12.0;
const MARK_STROKE: f32 = 1.5;
const MARK_INK_SHARE: f32 = 0.6;
const DOT_GAP: f32 = 4.0;
const DOT_LENGTH: f32 = 1.5;
const DOT_PERIOD: f32 = 5.0;
const DOT_THICKNESS: f32 = 1.0;
const DOT_INK_SHARE: f32 = 0.32;

/// The explanation's paragraph, with its highlights as chips. Svelte sets the
/// chips in the serif face; Rune cannot change the face inside one
/// paragraph, so they keep the paragraph's.
pub fn paragraph(card: &CardView, parts: &[ExplanationPart]) -> El {
    let palette = &card.theme.palette;
    let size = EXPLANATION_SIZE;
    let chip = SpanBox::new()
        .pad(HIGHLIGHT_PAD_EM * size)
        .radius(HIGHLIGHT_RADIUS_EM * size);

    let mut content = String::new();
    let mut spans = Vec::new();
    let mut boxes = Vec::new();
    let mut strikes = Vec::new();

    for part in parts {
        let start = content.len();
        content.push_str(&part.text);
        let range = start..content.len();
        let Some(highlight) = part.highlight else {
            continue;
        };

        // Ink stays the foreground on every tint, so contrast never depends on it.
        let (wash, weight) = match highlight {
            Highlight::Wrong => (palette.error_soft, None),
            Highlight::Right => (palette.good_soft, Some(HIGHLIGHT_WEIGHT)),
            Highlight::Key | Highlight::Ask => (palette.brand_soft, Some(HIGHLIGHT_WEIGHT)),
        };
        boxes.push((range.clone(), chip.bg(wash)));
        if let Some(weight) = weight {
            spans.push(Span::new(range.start, range.end).weight(weight));
        }
        if highlight == Highlight::Wrong {
            strikes.push((range.start, range.end, Some(palette.error)));
        }
    }

    rich(content, spans)
        .key("explanation-text")
        .font(TextStyle::new(size, 400.0).lh(size * EXPLANATION_LINE_HEIGHT))
        .color(palette.foreground)
        .span_boxes(boxes)
        .strikes(strikes)
        .w_full()
}

/// The follow-up question in its viewfinder: a play key and its label, the
/// "Show English" toggle, the question in the target language's italic
/// serif, and its translation under it once asked for.
pub fn follow_up(
    card: &CardView,
    question: &str,
    translation: &str,
    after_explanation: bool,
    play: Rc<dyn Fn(&mut State)>,
) -> El {
    let palette = &card.theme.palette;
    let quiet_ink = mix(
        palette.foreground,
        palette.muted_foreground,
        QUIET_INK_MUTED_SHARE,
    );
    let question_size = FOLLOW_UP_FIT.font_size(layout_length(question), FOLLOW_UP_CONTAINER);
    let shows_translation = card
        .ui
        .shows_follow_up_translation
        .unwrap_or(card.shows_every_text);

    let heading = follow_up_heading(card, translation, shows_translation, quiet_ink, play);
    let question_text = text(question)
        .key("question")
        .font(
            fonts::serif(
                question_size,
                400.0,
                question_size * EXPLANATION_LINE_HEIGHT,
            )
            .italic(),
        )
        .color(palette.foreground)
        .align(Align::Center)
        .wrap()
        .w_full();
    let gloss = (shows_translation && !translation.is_empty()).then(|| {
        let size = question_size * FOLLOW_UP_GLOSS_RATIO;
        let line = text(translation)
            .font(TextStyle::new(size, 400.0).lh(size * EXPLANATION_LINE_HEIGHT))
            .color(quiet_ink)
            .align(Align::Center)
            .wrap()
            .w_full();
        col()
            .key("translation")
            .w_full()
            .pt(COLLAPSIBLE_BORDER + TRANSLATION_TOP)
            .pb(TRANSLATION_BOTTOM + COLLAPSIBLE_BORDER)
            .child(line)
    });

    let [top, side, bottom] = FOLLOW_UP_PADDING;
    col()
        .key("follow-up")
        .w_full()
        .mt(if after_explanation {
            FOLLOW_UP_TOP
        } else {
            0.0
        })
        .pt(top)
        .px(side)
        .pb(bottom)
        .child(viewfinder(palette.brand))
        .child(heading)
        .child(question_text)
        .children(gloss)
}

/// The follow-up's heading, centred: its play key and label, then the
/// translation toggle beside them.
fn follow_up_heading(
    card: &CardView,
    translation: &str,
    shows_translation: bool,
    quiet_ink: Color,
    play: Rc<dyn Fn(&mut State)>,
) -> El {
    let play_key = Key::new(KeyVariant::Text)
        .icon(&lucide::VOLUME_2)
        .icon_size(PLAY_ICON_SIZE)
        .size(PLAY_KEY_SIZE, PLAY_KEY_SIZE)
        .radius(PLAY_KEY_SIZE / 2.0)
        .ink(card.theme.palette.foreground)
        .accessible_name("Play the follow-up question")
        .help("Play the follow-up question")
        .build::<State>(card.theme, move |state| play(state))
        .key("play");
    let label = text("Follow-up")
        .key("label")
        .font(FOLLOW_UP_LABEL)
        .text_case(rune::TextCase::Uppercase)
        .color(quiet_ink)
        .nowrap();
    let labelled_key = row()
        .key("labelled-play")
        .center_y()
        .gap(FOLLOW_UP_LABEL_GAP)
        .child(play_key)
        .child(label);

    let toggle = (!translation.is_empty()).then(|| {
        let language = &card.instruction_name;
        let label = if shows_translation {
            format!("Hide {language}")
        } else {
            format!("Show {language}")
        };
        let attempt_id = card.attempt_id().to_owned();
        let link = pencil::link(
            card,
            "toggle-translation",
            &label,
            &label,
            move |state: &mut State| {
                let card = state.session.cards.card_mut(&attempt_id);
                card.shows_follow_up_translation = Some(!shows_translation);
            },
        );
        let dot = text("·")
            .key("dot")
            .font(fonts::BODY)
            .color(card.theme.palette.faint);
        [dot, link]
    });

    row()
        .key("heading")
        .w_full()
        .min_h(FOLLOW_UP_HEADING_HEIGHT)
        .flex_wrap()
        .center()
        .gaps(FOLLOW_UP_HEADING_GAP[0], FOLLOW_UP_HEADING_GAP[1])
        .child(labelled_key)
        .children(toggle.into_iter().flatten())
}

/// Four corner marks in the accent, joined by a faint dotted line that stops
/// short of the corners: background lines in Svelte, so they take no room.
fn viewfinder(accent: Color) -> El {
    let mark = accent.alpha(accent.a * MARK_INK_SHARE);
    let dot = accent.alpha(accent.a * DOT_INK_SHARE);

    canvas_with(move |[width, height], _scale| {
        let rect =
            |x: f32, y: f32, w: f32, h: f32| vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        let mut frame = Shape::new();

        // The corners: one arm along each edge.
        let corners = [
            (0.0, 0.0),
            (width - MARK_ARM, 0.0),
            (0.0, height - MARK_STROKE),
            (width - MARK_ARM, height - MARK_STROKE),
        ];
        for (x, y) in corners {
            frame = frame.fill(rect(x, y, MARK_ARM, MARK_STROKE), mark);
        }
        let uprights = [
            (0.0, 0.0),
            (width - MARK_STROKE, 0.0),
            (0.0, height - MARK_ARM),
            (width - MARK_STROKE, height - MARK_ARM),
        ];
        for (x, y) in uprights {
            frame = frame.fill(rect(x, y, MARK_STROKE, MARK_ARM), mark);
        }

        // The dots, centred along each edge between the corners.
        let inset = MARK_ARM + DOT_GAP;
        let mut along = inset;
        while along + DOT_LENGTH <= width - inset {
            frame = frame
                .fill(rect(along, 0.0, DOT_LENGTH, DOT_THICKNESS), dot)
                .fill(
                    rect(along, height - DOT_THICKNESS, DOT_LENGTH, DOT_THICKNESS),
                    dot,
                );
            along += DOT_PERIOD;
        }
        let mut down = inset;
        while down + DOT_LENGTH <= height - inset {
            frame = frame
                .fill(rect(0.0, down, DOT_THICKNESS, DOT_LENGTH), dot)
                .fill(
                    rect(width - DOT_THICKNESS, down, DOT_THICKNESS, DOT_LENGTH),
                    dot,
                );
            down += DOT_PERIOD;
        }
        frame
    })
    .key("viewfinder")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
}
