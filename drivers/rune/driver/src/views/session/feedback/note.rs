// SPDX-License-Identifier: AGPL-3.0-or-later

//! One correction as a note taped into the notebook (`.feedback-card` in
//! FeedbackPanel.svelte): aged index stock in its severity's tint, a strip of
//! masking tape, the title with its type and a fold chevron, what was said
//! struck through and what to say, and the fix in the learner's language.
//! Open, its lower half holds the explanation, other ways to say it, the
//! exam status and "Hear it".

use std::f32::consts::PI;

use onspot_adapter_llm_openai::explanation::{Highlight, parse_explanation};
use onspot_app::practice::CorrectionView;
use onspot_ports::{EngineMode, SpeechPiece, SpeechTrack};
use rune::{Color, Curve, Easing, El, Span, col, el, icon, rich, row, text};

use super::BORDER_WIDTH;
use super::filter::{Severity, category_tag};
use super::inks::{NotebookInks, severity_ink};
use crate::app::State;
use crate::desk::lucide;
use crate::desk::palette::mix;
use crate::desk::{fonts, relief};
use crate::model::Request;
use crate::theme::Theme;

// ------------------------------------------------------------ Sizes (`.feedback-card` and its parts)

/// Space between two notes, and above the first (`margin: 0.625rem 0`).
pub const NOTE_GAP: f32 = 10.0;

/// Corners not quite evenly cut (`border-radius`), alternating notes the
/// other way round; top-left, top-right, bottom-right, bottom-left.
const ODD_CORNERS: [f32; 4] = [3.0, 5.0, 4.0, 6.0];
const EVEN_CORNERS: [f32; 4] = [5.0, 3.0, 6.0, 4.0];

/// The masking tape (`.feedback-card::before`): 48 x 15, 8 above the note,
/// centred and leaning left, or on even notes at 40% leaning right.
const TAPE_WIDTH: f32 = 48.0;
const TAPE_HEIGHT: f32 = 15.0;
const TAPE_RISE: f32 = 8.0;
const ODD_TAPE_CENTRE: f32 = 0.5;
const EVEN_TAPE_CENTRE: f32 = 0.4;
const ODD_TAPE_LEAN_DEGREES: f32 = -2.0;
const EVEN_TAPE_LEAN_DEGREES: f32 = 1.5;

/// The open note is lifted this far off the page (`translateY(-2px)`).
const OPEN_LIFT: f32 = 2.0;
/// `--motion-slide` on `--motion-ease-out`: the lift and the chevron's turn.
const SLIDE: Curve = Curve::tween(0.12, Easing::cubic(0.2, 0.0, 0.0, 1.0));

/// The ring round the correction picked in the transcript (`.linked`): a
/// graphite outline 2px off the note, in 45% of the ink.
const LINK_RING_WIDTH: f32 = 1.5;
const LINK_RING_OFFSET: f32 = 2.0;
const LINK_RING_INK: f32 = 0.45;

/// `.card-summary`: `padding: 0.5rem 0.75rem 0.5625rem`, rows 2px apart.
const SUMMARY_PADDING_TOP: f32 = 8.0;
const SUMMARY_PADDING_X: f32 = 12.0;
const SUMMARY_PADDING_BOTTOM: f32 = 9.0;
const SUMMARY_ROW_GAP: f32 = 2.0;
/// `.card-heading`'s gap, and the chevron's nudge down to the title's line.
const HEADING_GAP: f32 = 6.0;
const CHEVRON_SIZE: f32 = 16.0;
const CHEVRON_NUDGE: f32 = 1.0;
/// `.correction-line`'s gap and its arrow (`size-3.5`, `opacity-50`).
const LINE_GAP: f32 = 5.0;
const ARROW_SIZE: f32 = 14.0;
const ARROW_OPACITY: f32 = 0.5;
/// The strike through what was said is the error ink (`text-decoration-color`).
/// `.card-details`: `padding: 0.75rem 0.875rem`, its stock 5% deeper.
const DETAILS_PADDING_Y: f32 = 12.0;
const DETAILS_PADDING_X: f32 = 14.0;
const DETAILS_DEEPER: f32 = 0.05;
const DETAILS_RULE_SHARE: f32 = 0.15;
const DETAILS_CORNERS: [f32; 4] = [0.0, 0.0, 4.0, 4.0];
/// "Try instead" sits a line below the explanation (`margin-top: 0.5rem`).
const ALTERNATIVES_GAP: f32 = 8.0;
/// The exam status and "Hear it" (`mt-2 gap-3`).
const ACTIONS_GAP_ABOVE: f32 = 8.0;
const ACTIONS_GAP: f32 = 12.0;

/// `.tag`: a hairline-edged word, `padding: 0 6px`, `--radius-tag`.
const TAG_PADDING_X: f32 = 6.0;
const TAG_RADIUS: f32 = 4.0;

// ------------------------------------------------------------ Type

/// `.card-title`: 14px, 600, line height 1.3.
const TITLE: rune::TextStyle = rune::TextStyle::new(14.0, 600.0).lh(18.2);
/// `.tag`: 12px, 500, on an 18px line.
const TAG: rune::TextStyle = rune::TextStyle::new(12.0, 500.0).lh(18.0);
/// `.correction-line`: 13px, line height 1.3; the fix in 600.
const LINE: rune::TextStyle = rune::TextStyle::new(13.0, 400.0).lh(16.9);
const LINE_FIX: rune::TextStyle = rune::TextStyle::new(13.0, 600.0).lh(16.9);
/// `.card-gloss`: 12px on the page's 1.5 line.
const GLOSS: rune::TextStyle = rune::TextStyle::new(12.0, 400.0).lh(18.0);
/// `.card-details`: 13px, line height 1.45.
const DETAILS: rune::TextStyle = rune::TextStyle::new(13.0, 400.0).lh(18.85);
/// `.alternatives-label`: 12px.
const ALTERNATIVES_LABEL: rune::TextStyle = rune::TextStyle::new(12.0, 400.0).lh(18.85);
/// `.hear-link`: 12px, 500, line height 1.2, 4px above and below.
const HEAR: rune::TextStyle = rune::TextStyle::new(12.0, 500.0).lh(14.4);
const HEAR_PADDING_Y: f32 = 4.0;
const HEAR_ICON_SIZE: f32 = 14.0;
const HEAR_GAP: f32 = 4.0;

// ------------------------------------------------------------ Aged stock

/// A note's height for its foxing spots: CSS sizes them to the note, which
/// Rune lays out after this view is built; a closed note is about this tall.
const FOXING_NOTE_HEIGHT: f32 = 80.0;

/// One faint foxing spot (`--foxing-spots`): `radial-gradient(... at x y, foxing, transparent stop)`.
struct FoxingSpot {
    /// The spot's centre, as a share of the note.
    at: [f32; 2],
    /// Its size: a circle reaching the farthest corner, or an ellipse of these shares of the note.
    shape: SpotShape,
    /// Where the ink has faded out, as a share of the size.
    fades_by: f32,
}

enum SpotShape {
    FarthestCorner,
    Ellipse([f32; 2]),
}

/// Odd notes' spots, top right and bottom left; even notes' mirror them.
const ODD_SPOTS: [FoxingSpot; 2] = [
    FoxingSpot {
        at: [0.88, 0.18],
        shape: SpotShape::FarthestCorner,
        fades_by: 0.22,
    },
    FoxingSpot {
        at: [0.06, 0.92],
        shape: SpotShape::Ellipse([0.30, 0.45]),
        fades_by: 0.70,
    },
];
const EVEN_SPOTS: [FoxingSpot; 2] = [
    FoxingSpot {
        at: [0.12, 0.24],
        shape: SpotShape::FarthestCorner,
        fades_by: 0.18,
    },
    FoxingSpot {
        at: [0.94, 0.86],
        shape: SpotShape::Ellipse([0.35, 0.40]),
        fades_by: 0.70,
    },
];

/// `EXAM_BADGE`: the exam status's words; the two that forbid a phrase are
/// printed in the error ink.
fn exam_badge(status: &str) -> (&str, bool) {
    match status {
        "strictly-avoid" | "avoid" => ("Avoid in exam", true),
        "use-sparingly" => ("Use sparingly", false),
        "allowed" => ("Allowed", false),
        other => (other, false),
    }
}

// ------------------------------------------------------------ The note

/// Where a note sits and what it belongs to.
pub struct NotePlace<'a> {
    /// The take's id, and its index in the stack (oldest first).
    pub attempt_id: &'a str,
    pub attempt_index: usize,
    /// Its place in the list, from 0: even places are CSS's odd children.
    pub nth: usize,
    /// The note's width (the list's, less its padding).
    pub width: f32,
    pub expanded: bool,
    /// Picked here or in the transcript: ringed.
    pub linked: bool,
}

/// One correction, taped in.
pub fn note(
    state: &State,
    theme: &Theme,
    inks: &NotebookInks,
    correction: &CorrectionView,
    place: &NotePlace,
) -> El {
    let severity = Severity::of(correction);
    let stock = inks.stock(severity);
    let is_odd_child = place.nth.is_multiple_of(2);
    let corners = if is_odd_child {
        ODD_CORNERS
    } else {
        EVEN_CORNERS
    };

    let mut note = col()
        .key(format!("note-{}", correction.correction.id))
        .w_full()
        .corners(corners)
        .fill(stock)
        .offset(0.0, if place.expanded { -OPEN_LIFT } else { 0.0 })
        .offset_motion(SLIDE);

    // The stock's grain and age, under the writing.
    if let Some(paper) = &state.paper {
        note = note.child(
            paper
                .key_grain(theme.appearance, stock, 0.0, 0.0)
                .corners(corners),
        );
    }
    note = note
        .children(foxing(inks, corners, is_odd_child, place.width))
        .child(paper_depth(inks, corners));

    let shadows = if place.expanded {
        &inks.card_shadow_lifted
    } else {
        &inks.card_shadow
    };
    for shadow in shadows {
        note = note.box_shadow(*shadow);
    }
    if place.linked {
        let ring = theme
            .palette
            .foreground
            .alpha(theme.palette.foreground.a * LINK_RING_INK);
        note = note.outline(LINK_RING_WIDTH, LINK_RING_OFFSET, ring);
    }

    note = note.child(summary(theme, inks, correction, place));
    if place.expanded {
        note = note.child(details(state, theme, inks, correction, place));
    }
    note.child(tape(inks, is_odd_child, place.width))
}

/// The note's aged rim (`--paper-depth`), drawn over its grain and spots.
fn paper_depth(inks: &NotebookInks, corners: [f32; 4]) -> El {
    let mut depth = el()
        .key("paper-depth")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(corners);
    for shadow in inks.paper_depth() {
        depth = depth.box_shadow(shadow);
    }
    depth
}

/// Two faint foxing spots, placed as `--foxing-spots` places them.
fn foxing(inks: &NotebookInks, corners: [f32; 4], is_odd_child: bool, width: f32) -> Vec<El> {
    let spots = if is_odd_child {
        &ODD_SPOTS
    } else {
        &EVEN_SPOTS
    };
    let size = [width, FOXING_NOTE_HEIGHT];
    spots
        .iter()
        .enumerate()
        .map(|(index, spot)| {
            let radius = match spot.shape {
                SpotShape::FarthestCorner => {
                    let reach = farthest_corner(spot.at, size) * spot.fades_by;
                    [reach, reach]
                }
                SpotShape::Ellipse([across, down]) => [
                    size[0] * across * spot.fades_by,
                    size[1] * down * spot.fades_by,
                ],
            };
            el().key(format!("foxing-{index}"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .corners(corners)
                .radial_gradient(
                    spot.at,
                    radius,
                    [(0.0, inks.foxing), (1.0, inks.foxing.alpha(0.0))],
                )
        })
        .collect()
}

/// The distance from a point (as shares of `size`) to the box's farthest
/// corner: how far CSS's `circle` reaches by default.
fn farthest_corner([x, y]: [f32; 2], [width, height]: [f32; 2]) -> f32 {
    let across = x.max(1.0 - x) * width;
    let down = y.max(1.0 - y) * height;
    across.hypot(down)
}

/// The masking tape holding the note in, half on it and half on the page.
fn tape(inks: &NotebookInks, is_odd_child: bool, width: f32) -> El {
    let (centre, lean) = if is_odd_child {
        (ODD_TAPE_CENTRE, ODD_TAPE_LEAN_DEGREES)
    } else {
        (EVEN_TAPE_CENTRE, EVEN_TAPE_LEAN_DEGREES)
    };

    // A lit left edge and a shaded right one (`border-left`, `border-right`).
    let edge = |key: &str, color: Color| el().key(key).w(1.0).h_full().fill(color);
    row()
        .key("note-tape")
        .pin(
            Some(width * centre - TAPE_WIDTH / 2.0),
            Some(-TAPE_RISE),
            None,
            None,
        )
        .w(TAPE_WIDTH)
        .h(TAPE_HEIGHT)
        .fill(inks.tape)
        .box_shadow(relief::drop(0.0, 2.0, 4.0, 0.0, Color::BLACK.alpha(0.08)))
        .rotate(lean.to_radians())
        .child(edge("tape-lit-edge", Color::WHITE.alpha(0.4)))
        .child(el().key("tape-body").grow(1.0))
        .child(edge("tape-shaded-edge", Color::BLACK.alpha(0.05)))
}

// ------------------------------------------------------------ The summary (always shown)

/// The note's face, which folds it open or shut: title, type and chevron;
/// the correction; the gloss.
fn summary(
    theme: &Theme,
    inks: &NotebookInks,
    correction: &CorrectionView,
    place: &NotePlace,
) -> El {
    let palette = &theme.palette;
    let chevron_turn = if place.expanded { PI } else { 0.0 };

    let heading = row()
        .key("heading")
        .w_full()
        .items_start()
        .gap(HEADING_GAP)
        .child(
            text(correction.title.as_str())
                .key("title")
                .wrap()
                .font(TITLE)
                .color(palette.foreground)
                .grow(1.0)
                .min_w(0.0),
        )
        .child(tag(
            "type",
            category_tag(correction),
            palette.muted_foreground,
            inks.hairline,
        ))
        .child(
            icon(&lucide::CHEVRON_DOWN, CHEVRON_SIZE)
                .key("chevron")
                .color(palette.muted_foreground)
                .mt(CHEVRON_NUDGE)
                .rotate(chevron_turn)
                .rotate_motion(SLIDE),
        );

    let mut face = col()
        .key("summary")
        .w_full()
        .pt(SUMMARY_PADDING_TOP)
        .px(SUMMARY_PADDING_X)
        .pb(SUMMARY_PADDING_BOTTOM)
        .gap(SUMMARY_ROW_GAP)
        .child(heading)
        .child(correction_line(theme, correction));

    let change = Change::of(correction);
    if let Some(gloss) = &correction.correction.replacement_translation
        && change != Change::Remove
    {
        face = face.child(
            text(gloss.as_str())
                .key("gloss")
                .wrap()
                .font(GLOSS)
                .color(palette.muted_foreground),
        );
    }

    let correction_id = correction.correction.id.clone();
    let attempt_id = place.attempt_id.to_owned();
    let attempt_index = place.attempt_index;
    let opens = !place.expanded;
    let severity_word = Severity::of(correction).map_or("", Severity::label);
    face.role("button")
        .label(format!("{severity_word}: {}", correction.title))
        .on_press(move |state: &mut State| {
            super::press_note(state, &attempt_id, attempt_index, &correction_id, opens);
        })
}

/// What a correction asks for (`isDeletion`, `isInsertion`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    /// Words to drop: nothing replaces them.
    Remove,
    /// Words to add where nothing was said.
    Add,
    /// What was said, and what to say instead.
    Replace,
}

impl Change {
    fn of(correction: &CorrectionView) -> Self {
        let said = correction.correction.original.trim();
        let fix = correction.correction.replacement.trim();
        match (said.is_empty(), fix.is_empty()) {
            (false, true) => Self::Remove,
            (true, false) => Self::Add,
            _ => Self::Replace,
        }
    }
}

/// One line: what was said, struck through in the error ink, then what to
/// say. It reads in the direction of its own words, so "said → say" runs
/// the right way in Arabic or Hebrew.
fn correction_line(theme: &Theme, correction: &CorrectionView) -> El {
    let palette = &theme.palette;
    let said = correction.correction.original.as_str();
    let fix = correction.correction.replacement.as_str();
    let reads_right_to_left = reads_right_to_left(said);

    let struck = text(said)
        .key("said")
        .wrap()
        .font(LINE)
        .color(palette.muted_foreground)
        .strike(0, said.len(), Some(palette.error));
    let fixed = text(fix)
        .key("fix")
        .wrap()
        .font(LINE_FIX)
        .color(palette.foreground);
    let arrow = icon(&lucide::ARROW_RIGHT, ARROW_SIZE)
        .key("arrow")
        .color(palette.foreground)
        .opacity(ARROW_OPACITY)
        .rotate(if reads_right_to_left { PI } else { 0.0 });

    let mut parts = match Change::of(correction) {
        Change::Remove => vec![struck, remove_tag(theme, "remove", "Remove")],
        Change::Add => vec![add_tag(theme), fixed],
        Change::Replace => vec![struck, arrow, fixed],
    };
    if reads_right_to_left {
        parts.reverse();
    }

    let mut line = row()
        .key("correction-line")
        .w_full()
        .flex_wrap()
        .center_y()
        .gap(LINE_GAP)
        .children(parts);
    if reads_right_to_left {
        line = line.justify_end();
    }
    line
}

/// Whether `text` has Arabic-script or Hebrew letters (`directionForText`).
fn reads_right_to_left(text: &str) -> bool {
    text.chars().any(|character| {
        matches!(
            character,
            '\u{0590}'..='\u{08ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}'
        )
    })
}

/// A quiet word on the note (`.tag`): its type, Remove or Add, the exam status.
fn tag(key: &str, words: &str, ink: Color, edge: Color) -> El {
    text(words)
        .key(key)
        .font(TAG)
        .color(ink)
        .px(TAG_PADDING_X)
        .radius(TAG_RADIUS)
        .box_shadow(relief::inset(0.0, 0.0, 0.0, 1.0, edge))
}

/// `.tag-remove`: the error ink, a touch deeper so 12px keeps 4.5:1.
fn remove_tag(theme: &Theme, key: &str, words: &str) -> El {
    let palette = &theme.palette;
    tag(
        key,
        words,
        mix(palette.error, palette.foreground, 0.15),
        palette.error.alpha(palette.error.a * 0.35),
    )
}

/// `.tag-add`: the good ink, a touch deeper.
fn add_tag(theme: &Theme) -> El {
    let palette = &theme.palette;
    tag(
        "add",
        "Add",
        mix(palette.good, palette.foreground, 0.2),
        palette.good.alpha(palette.good.a * 0.35),
    )
}

// ------------------------------------------------------------ The details (open)

/// The note's lower half, the same stock a shade deeper: the explanation,
/// other ways to say it, the exam status and "Hear it".
fn details(
    state: &State,
    theme: &Theme,
    inks: &NotebookInks,
    correction: &CorrectionView,
    place: &NotePlace,
) -> El {
    let palette = &theme.palette;
    let severity = Severity::of(correction);
    let stock = inks.stock(severity);
    let ink = severity_ink(palette, severity);
    let rule = palette
        .muted_foreground
        .alpha(palette.muted_foreground.a * DETAILS_RULE_SHARE);

    let mut half = col()
        .key("details")
        .w_full()
        .pt(BORDER_WIDTH + DETAILS_PADDING_Y)
        .pb(DETAILS_PADDING_Y)
        .px(DETAILS_PADDING_X)
        .corners(DETAILS_CORNERS)
        .fill(mix(stock, ink, DETAILS_DEEPER))
        .border_sides([BORDER_WIDTH, 0.0, 0.0, 0.0], rule);

    let explanation = correction.correction.explanation.trim();
    if !explanation.is_empty() {
        half = half.child(explanation_text(theme, explanation));
    }
    if !correction.correction.formal_alternatives.is_empty() {
        half = half.child(alternatives(
            theme,
            &correction.correction.formal_alternatives,
        ));
    }
    half.child(note_actions(state, theme, inks, correction, place))
}

/// The explanation, its marked words shown as the card shows them: what was
/// wrong struck through, the words to use in ink and bold.
fn explanation_text(theme: &Theme, markup: &str) -> El {
    let palette = &theme.palette;
    let mut content = String::new();
    let mut spans = Vec::new();
    let mut strikes = Vec::new();

    for part in parse_explanation(markup) {
        let start = content.len();
        content.push_str(&part.text);
        let end = content.len();
        match part.highlight {
            Some(Highlight::Wrong) => strikes.push((start, end, Some(palette.error))),
            Some(_) => spans.push(Span::new(start, end).bold().color(palette.foreground)),
            None => {}
        }
    }

    rich(content, spans)
        .key("explanation")
        .font(DETAILS)
        .color(palette.muted_foreground)
        .strikes(strikes)
}

/// "Try instead": other ways to say it, written in the takes' serif.
fn alternatives(theme: &Theme, alternatives: &[String]) -> El {
    let palette = &theme.palette;
    let mut line = row()
        .key("alternatives")
        .w_full()
        .flex_wrap()
        .mt(ALTERNATIVES_GAP)
        .child(
            text("Try instead")
                .key("label")
                .font(ALTERNATIVES_LABEL)
                .color(palette.muted_foreground)
                .mr(6.0),
        );
    let last = alternatives.len().saturating_sub(1);
    for (index, alternative) in alternatives.iter().enumerate() {
        line = line.child(
            text(alternative.as_str())
                .key(format!("alternative-{index}"))
                .font(fonts::serif(13.0, 400.0, 18.85))
                .color(palette.foreground),
        );
        if index < last {
            line = line.child(
                text(", ")
                    .key(format!("separator-{index}"))
                    .font(DETAILS)
                    .color(palette.muted_foreground),
            );
        }
    }
    line
}

/// The exam status and "Hear it", on one line under the explanation.
fn note_actions(
    state: &State,
    theme: &Theme,
    inks: &NotebookInks,
    correction: &CorrectionView,
    place: &NotePlace,
) -> El {
    let palette = &theme.palette;
    let mut actions = row()
        .key("note-actions")
        .w_full()
        .flex_wrap()
        .center_y()
        .gap(ACTIONS_GAP)
        .mt(ACTIONS_GAP_ABOVE);

    if let Some(status) = &correction.correction.exam_status {
        let (words, forbids) = exam_badge(status);
        let badge = if forbids {
            remove_tag(theme, "exam", words)
        } else {
            tag("exam", words, palette.muted_foreground, inks.hairline)
        };
        actions = actions.child(badge);
    }

    let spoken = correction
        .correction
        .speak_text
        .clone()
        .unwrap_or_else(|| correction.correction.replacement.clone());
    if !spoken.trim().is_empty() {
        actions = actions.child(hear_link(state, theme, place.attempt_id, spoken));
    }
    actions
}

/// "Hear it": an ink link that reads the correction aloud. A still scene
/// (the sample session) plays nothing, as the Svelte sample does not.
fn hear_link(state: &State, theme: &Theme, attempt_id: &str, spoken: String) -> El {
    let palette = &theme.palette;
    let words = "Hear it";
    let underline = Span::new(0, words.len()).underline(palette.muted_foreground);
    let attempt_id = attempt_id.to_owned();
    let plays = !state.still;

    row()
        .key("hear-it")
        .center_y()
        .gap(HEAR_GAP)
        .py(HEAR_PADDING_Y)
        .child(
            icon(&lucide::VOLUME_2, HEAR_ICON_SIZE)
                .key("icon")
                .color(palette.foreground),
        )
        .child(
            rich(words, vec![underline])
                .key("words")
                .font(HEAR)
                .color(palette.foreground),
        )
        .role("button")
        .label("Hear it")
        .on_press(move |state: &mut State| {
            if plays {
                speak_correction(state, &attempt_id, &spoken);
            }
        })
}

/// Reads a correction aloud in the studied language's voice, as `speakText`
/// does (the same choices as `State::speak_track`).
fn speak_correction(state: &State, attempt_id: &str, words: &str) {
    let settings = &state.settings;
    let mode = if settings.tts_mode == "cloud" {
        EngineMode::Cloud
    } else {
        EngineMode::Local
    };
    let piece = SpeechPiece {
        text: words.to_owned(),
        language_id: settings.target_language.clone(),
        voice: settings.tts_voice.clone(),
        mode,
        pace: settings.target_speech_pace as f32,
        attempt_id: Some(attempt_id.to_owned()),
        force: false,
    };
    state.send(Request::Speak {
        piece: Box::new(piece),
        attempt_id: attempt_id.to_owned(),
        track: SpeechTrack::Correction,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_circle_spot_reaches_the_farthest_corner() {
        // From (88%, 18%) of a 300 x 80 note the farthest corner is the bottom left.
        let reach = farthest_corner([0.88, 0.18], [300.0, 80.0]);
        assert!((reach - (264.0_f32).hypot(65.6)).abs() < 0.01);
    }

    #[test]
    fn right_to_left_words_are_recognised() {
        assert!(reads_right_to_left("ذهبت"));
        assert!(reads_right_to_left("הלכתי"));
        assert!(!reads_right_to_left("je suis allé"));
    }
}
