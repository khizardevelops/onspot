// SPDX-License-Identifier: AGPL-3.0-or-later

//! A take's text with its marks (Transcript.svelte and CorrectedPassages.svelte).
//!
//! What was said marks each word a correction covers in the correction's
//! severity ink, underlined. The correct version marks each fix in bold on a
//! green wash, underlined, and shows the words it replaced or dropped where
//! they were said, struck through, small and quiet; without its marks it is
//! the clean text to say. Long correct versions show only their corrected
//! passages, as a numbered list.

use std::collections::BTreeSet;

use onspot_app::practice::CorrectionView;
use rune::{Color, El, Link, Span, TextStyle, col, rich, row, text};

use super::CardView;
use super::text::passages::CorrectedPassages;
use super::text::segments::TextSpan;
use super::text::words::{TextToken, byte_offset_of_utf16, is_right_to_left, tokenize_words};
use crate::app::State;
use crate::desk::fonts;
use crate::desk::palette::mix;
use crate::views::session::feedback;

/// The struck words a fix replaced: `font-size: 0.88em` (`.said-words`).
const STRUCK_SIZE: f32 = 0.88;

/// The struck words' ink: `color-mix(in srgb, var(--error) 80%, var(--muted-foreground))`.
const STRUCK_MUTED_SHARE: f32 = 0.2;

/// The fixes' wash: `color-mix(in srgb, var(--good) 15%, transparent)`.
const FIX_WASH_ALPHA: f32 = 0.15;

/// A word's highlight reaches a little past its letters (`--word-pad`) on
/// rounded corners (`rounded`).
const WORD_PAD: f32 = 2.0;
const WORD_RADIUS: f32 = 4.0;

/// The fixes are bold (`.changed-word`).
const FIX_WEIGHT: f32 = 600.0;

/// The corrected passages' numbers hang in a margin `1.9em` wide
/// (`.corrected-passages`), in the UI face at `0.8em`, `0.125em` apart.
const PASSAGE_INDENT_EM: f32 = 1.9;
const PASSAGE_NUMBER_EM: f32 = 0.8;
const PASSAGE_GAP_EM: f32 = 0.125;

/// The list marker's trailing space ("1. "), as a share of its size: Inter's
/// space is 0.28em wide.
const MARKER_SPACE_EM: f32 = 0.28;

/// The face the Arabic-script transcripts are set in (`--font-arabic-script`).
const ARABIC_SCRIPT: rune::Family = rune::Family::Named("Noto Naskh Arabic");

/// The size and leading a section's text is set in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextLook {
    pub size: f32,
    /// Line height as a multiple of the size.
    pub line_height: f32,
}

impl TextLook {
    /// The serif reading face at this size, or the Arabic-script face for a
    /// right-to-left text (`.transcript-text.rtl`).
    fn style(self, text: &str) -> TextStyle {
        let style = fonts::serif(self.size, 400.0, self.size * self.line_height);
        if is_right_to_left(text) {
            style.family(ARABIC_SCRIPT)
        } else {
            style
        }
    }
}

/// A text being assembled with its marks: the string drawn, its styled
/// ranges and its struck ranges, all by byte offsets of `content`.
#[derive(Default)]
struct MarkedText {
    content: String,
    spans: Vec<Span>,
    strikes: Vec<(usize, usize, Option<Color>)>,
}

impl MarkedText {
    /// Appends `piece`, styled by `span` when given; returns its range.
    fn push(&mut self, piece: &str, span: Option<Span>) -> TextSpan {
        let start = self.content.len();
        self.content.push_str(piece);
        let end = self.content.len();
        if let Some(span) = span {
            self.spans.push(Span {
                start: start as u32,
                end: end as u32,
                ..span
            });
        }
        start..end
    }

    fn into_el(self, key: &str, look: TextLook, ink: Color) -> El {
        let style = look.style(&self.content);
        rich(self.content, self.spans)
            .key(key)
            .font(style)
            .color(ink)
            .span_radius(WORD_RADIUS)
            .strikes(self.strikes)
            .w_full()
    }
}

// ------------------------------------------------------------ What was said

/// A correction's severity ink: colour signals severity, not category
/// (`SEVERITY_CLASS`).
fn severity_ink(card: &CardView, severity: &str) -> Color {
    let palette = &card.theme.palette;
    match severity {
        "error" => palette.error,
        "warning" => palette.warn,
        _ => palette.brand,
    }
}

/// A correction's byte range in `text`: its stored offsets (UTF-16, as the
/// core counts them), or for older rows without them the first unclaimed
/// occurrence of what was said (`rangeFor`).
fn correction_range(
    text: &str,
    correction: &CorrectionView,
    claimed: &[TextSpan],
) -> Option<TextSpan> {
    let correction = &correction.correction;
    if let (Some(start), Some(end)) = (correction.start, correction.end)
        && end > start
    {
        let start = byte_offset_of_utf16(text, usize::try_from(start).ok()?)?;
        let end = byte_offset_of_utf16(text, usize::try_from(end).ok()?)?;
        return Some(start..end);
    }

    let original = correction.original.as_str();
    if original.is_empty() {
        return None;
    }
    let mut from = 0;
    while let Some(found) = text[from..].find(original) {
        let range = from + found..from + found + original.len();
        let overlaps = claimed
            .iter()
            .any(|taken| range.start < taken.end && range.end > taken.start);
        if !overlaps {
            return Some(range);
        }
        from = range.end;
    }
    None
}

/// One word a correction covers, as the transcript marks it.
struct MarkedWord<'a> {
    /// The correction's id: pressing the word opens its note (`onSelect`).
    correction_id: &'a str,
    severity: &'a str,
    /// The correction drops the words and puts nothing in their place.
    is_deletion: bool,
}

/// "You said": the transcript, each word a correction covers in the
/// correction's ink with an underline; a word the fix drops is struck through.
/// Pressing a marked word opens its note in the Feedback notebook.
pub fn said_text(card: &CardView, look: TextLook) -> El {
    let transcript = card.take.attempt.transcript.as_str();
    let tokens = tokenize_words(transcript);
    let marked = mark_corrected_words(transcript, &tokens, &card.take.corrections);

    let mut links = Vec::new();
    let mut text = MarkedText::default();
    for (token, mark) in tokens.iter().zip(&marked) {
        let piece = token.text(transcript);
        let Some(mark) = mark else {
            text.push(piece, None);
            continue;
        };

        // Svelte underlines in a 1px dotted line; Rune underlines are solid.
        let ink = severity_ink(card, mark.severity);
        let span = Span::new(0, 0).color(ink);
        let range = text.push(
            piece,
            Some(Span {
                underline: Some(ink),
                ..span
            }),
        );
        if mark.is_deletion {
            text.strikes
                .push((range.start, range.end, Some(card.theme.palette.error)));
        }
        links.push(Link::new(range, mark.correction_id));
    }

    let attempt_id = card.take.attempt.id.clone();
    let take_index = card.number - 1;
    links
        .into_iter()
        .fold(
            text.into_el("said-text", look, card.theme.palette.foreground),
            El::link,
        )
        .on_link(move |state: &mut State, correction_id: &str, _| {
            feedback::select_correction(state, &attempt_id, take_index, correction_id, true);
        })
}

/// For each token, the correction covering it, if any: the first correction
/// wins, so the colour matches the correction a press opens.
fn mark_corrected_words<'a>(
    text: &str,
    tokens: &[TextToken],
    corrections: &'a [CorrectionView],
) -> Vec<Option<MarkedWord<'a>>> {
    let mut marks: Vec<Option<MarkedWord<'a>>> = tokens.iter().map(|_| None).collect();
    let mut claimed: Vec<TextSpan> = Vec::new();

    for correction in corrections {
        let Some(range) = correction_range(text, correction, &claimed) else {
            continue;
        };
        let item = &correction.correction;
        let is_deletion = !item.original.trim().is_empty() && item.replacement.trim().is_empty();
        for (token, mark) in tokens.iter().zip(marks.iter_mut()) {
            let overlaps = token.start < range.end && token.end > range.start;
            if token.is_word && mark.is_none() && overlaps {
                *mark = Some(MarkedWord {
                    correction_id: item.id.as_str(),
                    severity: item.severity.as_str(),
                    is_deletion,
                });
            }
        }
        claimed.push(range);
    }
    marks
}

// ------------------------------------------------------------ The correct version

/// The correct version's change marks; `None` draws it clean.
#[derive(Clone, Copy)]
pub struct ChangeMarks<'a> {
    pub passages: &'a CorrectedPassages,
}

/// The correct version, whole, with its change marks when given.
pub fn corrected_whole(
    card: &CardView,
    corrected: &str,
    marks: Option<ChangeMarks>,
    look: TextLook,
) -> El {
    corrected_text(card, corrected, None, marks, look).key("corrected-text")
}

/// "Did you mean to say?" as only its corrected passages: a numbered list
/// whose numbers hang in the margin, so every passage starts on the same line
/// and a wrapped line continues under its first word.
pub fn corrected_passages(
    card: &CardView,
    corrected: &str,
    passages: &CorrectedPassages,
    marks: Option<ChangeMarks>,
    look: TextLook,
) -> El {
    let rows = passages
        .passages
        .iter()
        .enumerate()
        .map(|(position, excerpt)| {
            let number = passage_number(card, position + 1, look);
            let passage = corrected_text(card, corrected, Some(excerpt.clone()), marks, look)
                .key("passage-text")
                .grow(1.0)
                .min_w(0.0);
            row()
                .key(format!("passage-{position}"))
                .w_full()
                .child(number)
                .child(passage)
        });
    col()
        .key("corrected-passages")
        .w_full()
        .gap(PASSAGE_GAP_EM * look.size)
        .children(rows)
}

/// A passage's number in its hanging margin: the card's quiet ink and the UI
/// face, so a number never reads as part of what to say (`.passage::marker`).
fn passage_number(card: &CardView, number: usize, look: TextLook) -> El {
    let size = PASSAGE_NUMBER_EM * look.size;
    let line = look.size * look.line_height;
    let style = TextStyle::new(size, 400.0).lh(line).features("'tnum' 1");
    let margin = PASSAGE_INDENT_EM * look.size;
    row()
        .key("number")
        .w(margin)
        .justify_end()
        .pr(MARKER_SPACE_EM * size)
        .child(
            text(format!("{number}."))
                .font(style)
                .color(card.theme.palette.faint)
                .nowrap(),
        )
}

/// The correct version, or the part of it in `excerpt`, with its marks. The
/// words keep their indexes in the whole text, so an excerpt's marks are the
/// whole text's.
fn corrected_text(
    card: &CardView,
    corrected: &str,
    excerpt: Option<TextSpan>,
    marks: Option<ChangeMarks>,
    look: TextLook,
) -> El {
    let tokens = numbered_tokens(corrected);
    let shown = shown_tokens(&tokens, excerpt.as_ref());
    let palette = &card.theme.palette;
    let empty = CorrectedPassages::default();
    let changes = marks.map_or(&empty, |marks| marks.passages);
    let changed_tokens = changed_token_positions(&tokens, &changes.changed_words);
    let last_word = tokens.iter().filter_map(|(_, word)| *word).next_back();

    let struck = Span::new(0, 0).size(STRUCK_SIZE * look.size).color(mix(
        palette.error,
        palette.muted_foreground,
        STRUCK_MUTED_SHARE,
    ));
    let fix = Span {
        bg: Some(palette.good.alpha(FIX_WASH_ALPHA)),
        bg_pad: WORD_PAD,
        underline: Some(palette.good),
        ..Span::new(0, 0).weight(FIX_WEIGHT)
    };

    let mut text = MarkedText::default();
    let mut fix_start: Option<usize> = None;
    let strike = |text: &mut MarkedText, said: &str| {
        let range = text.push(said, Some(struck.clone()));
        text.strikes
            .push((range.start, range.end, Some(palette.error)));
    };

    for position in shown {
        let (token, word_index) = tokens[position];

        // What was said before this word that the correct version does not keep.
        if let Some(said) = word_index.and_then(|index| said_before(changes, index)) {
            close_fix(&mut text, &mut fix_start, &fix);
            strike(&mut text, &said);
            text.push(" ", None);
        }

        let is_changed = changed_tokens.contains(&position);
        if is_changed && fix_start.is_none() {
            fix_start = Some(text.content.len());
        }
        if !is_changed {
            close_fix(&mut text, &mut fix_start, &fix);
        }
        text.push(token.text(corrected), None);

        // Words dropped after the last word.
        let dropped_at_end = word_index
            .filter(|index| Some(*index) == last_word)
            .and_then(|index| changes.removed_before.get(&(index + 1)));
        if let Some(dropped) = dropped_at_end {
            close_fix(&mut text, &mut fix_start, &fix);
            text.push(" ", None);
            strike(&mut text, dropped);
        }
    }
    close_fix(&mut text, &mut fix_start, &fix);

    text.into_el("corrected", look, palette.foreground)
}

/// Ends the fix being marked, if one is open, at the end of the text so far.
fn close_fix(text: &mut MarkedText, fix_start: &mut Option<usize>, fix: &Span) {
    if let Some(start) = fix_start.take() {
        let end = text.content.len();
        if end > start {
            text.spans.push(Span {
                start: start as u32,
                end: end as u32,
                ..fix.clone()
            });
        }
    }
}

/// The text's tokens, each word with its index among the words.
fn numbered_tokens(text: &str) -> Vec<(TextToken, Option<usize>)> {
    let mut next_word = 0;
    tokenize_words(text)
        .into_iter()
        .map(|token| {
            let index = token.is_word.then(|| {
                next_word += 1;
                next_word - 1
            });
            (token, index)
        })
        .collect()
}

/// The positions of the tokens on screen: all of them, or the excerpt's.
fn shown_tokens(
    tokens: &[(TextToken, Option<usize>)],
    excerpt: Option<&TextSpan>,
) -> std::ops::Range<usize> {
    let Some(excerpt) = excerpt else {
        return 0..tokens.len();
    };
    let Some(from) = tokens
        .iter()
        .position(|(token, _)| token.start >= excerpt.start)
    else {
        return 0..0;
    };
    let to = tokens
        .iter()
        .position(|(token, _)| token.end > excerpt.end)
        .unwrap_or(tokens.len());
    from..to.max(from)
}

/// The positions of the tokens marked as changed: the changed words, and a
/// space or punctuation between two of them (`isInsideChange`).
fn changed_token_positions(
    tokens: &[(TextToken, Option<usize>)],
    changed_words: &BTreeSet<usize>,
) -> BTreeSet<usize> {
    let is_changed_word = |position: usize| {
        tokens
            .get(position)
            .and_then(|(_, word)| *word)
            .is_some_and(|index| changed_words.contains(&index))
    };
    (0..tokens.len())
        .filter(|&position| {
            let is_inside_change = position > 0
                && tokens[position].1.is_none()
                && is_changed_word(position - 1)
                && is_changed_word(position + 1);
            is_changed_word(position) || is_inside_change
        })
        .collect()
}

/// What the learner said right before word `index` that the correct version
/// does not keep: words it drops, then the words this fix replaces.
fn said_before(changes: &CorrectedPassages, index: usize) -> Option<String> {
    let dropped = changes.removed_before.get(&index);
    let replaced = changes.replaced_before.get(&index);
    let said: Vec<&str> = [dropped, replaced]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}
