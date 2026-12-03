// SPDX-License-Identifier: AGPL-3.0-or-later

//! Sentence and clause boundaries in a take's text (`lib/utils/segments.ts`):
//! a sentence ends after one of [`SENTENCE_END_MARKS`] (and its repeats,
//! `!?`), keeping the mark; a clause ends after one of [`CLAUSE_END_MARKS`].
//! Simple and language-agnostic, as in Svelte: enough to show a correction in
//! its sentence or to replay one sentence of a take.

use std::ops::Range;

/// Punctuation that ends a sentence, in every script onspot shows: `.!?…`,
/// the full-width `。！？`, the Arabic-script `؟`, the Urdu `۔`, the
/// Devanagari `।` and `॥`, and the Greek question mark U+037E.
pub const SENTENCE_END_MARKS: &[char] = &[
    '.', '!', '?', '…', '。', '！', '？', '؟', '۔', '।', '॥', '\u{037e}',
];

/// Punctuation that ends a clause: commas, semicolons, colons, dashes, the
/// Japanese `、` and the Arabic-script `،` and `؛`.
pub const CLAUSE_END_MARKS: &[char] = &[',', ';', ':', '—', '–', '、', '،', '؛'];

/// A part of a text by byte offsets, `end` exclusive.
pub type TextSpan = Range<usize>;

fn ends_sentence(character: char) -> bool {
    SENTENCE_END_MARKS.contains(&character)
}

/// Where each sentence of `text` starts and ends, without the spaces around
/// it: `[^marks]+[marks]+|[^marks]+$`.
pub fn sentence_spans(text: &str) -> Vec<TextSpan> {
    let characters: Vec<(usize, char)> = text.char_indices().collect();
    let byte_at = |position: usize| {
        characters
            .get(position)
            .map_or(text.len(), |&(byte, _)| byte)
    };
    let mut spans = Vec::new();
    let mut position = 0;

    while position < characters.len() {
        let start = position;
        while position < characters.len() && !ends_sentence(characters[position].1) {
            position += 1;
        }

        // A mark with no sentence before it (a leading "…") is skipped, as the regex skips it.
        let has_words = position > start;
        if !has_words {
            position += 1;
            continue;
        }

        while position < characters.len() && ends_sentence(characters[position].1) {
            position += 1;
        }
        if let Some(span) = trimmed_span(text, byte_at(start), byte_at(position)) {
            spans.push(span);
        }
    }
    spans
}

/// Where each clause of one sentence starts and ends, its own punctuation
/// kept with it; the sentence itself when it has one clause.
pub fn clause_spans(text: &str, sentence: &TextSpan) -> Vec<TextSpan> {
    let sentence_text = &text[sentence.clone()];
    let mut spans = Vec::new();
    let mut clause_start = 0;
    let mut characters = sentence_text.char_indices().peekable();

    while let Some((byte, character)) = characters.next() {
        if !CLAUSE_END_MARKS.contains(&character) {
            continue;
        }
        // A run of marks (`,—`) ends one clause.
        let mut clause_end = byte + character.len_utf8();
        while let Some(&(next_byte, next)) = characters.peek()
            && CLAUSE_END_MARKS.contains(&next)
        {
            clause_end = next_byte + next.len_utf8();
            characters.next();
        }

        let clause = sentence.start + clause_start..sentence.start + clause_end;
        if let Some(span) = trimmed_span(text, clause.start, clause.end) {
            spans.push(span);
        }
        clause_start = clause_end;
    }

    if let Some(last) = trimmed_span(text, sentence.start + clause_start, sentence.end) {
        spans.push(last);
    }
    spans
}

/// `start..end` of `text` without the spaces around it, or `None` when only
/// spaces are left.
fn trimmed_span(text: &str, start: usize, end: usize) -> Option<TextSpan> {
    let piece = &text[start..end];
    let leading = piece.len() - piece.trim_start().len();
    let trailing = piece.len() - piece.trim_end().len();
    let span = start + leading..end - trailing;
    (span.start < span.end).then_some(span)
}

/// The text's sentences, trimmed, in order (`splitSentences`): what sentence
/// playback offers one by one.
pub fn split_sentences(text: &str) -> Vec<&str> {
    sentence_spans(text)
        .into_iter()
        .map(|span| &text[span])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentences_keep_their_marks_and_lose_their_spaces() {
        assert_eq!(
            split_sentences("Bonjour ! Ça va ?! Oui… merci"),
            ["Bonjour !", "Ça va ?!", "Oui…", "merci"]
        );
        assert!(split_sentences("   ").is_empty());
    }

    #[test]
    fn clauses_end_after_their_commas() {
        let text = "Le soir, nous avons dîné; c'était bon.";
        let sentence = sentence_spans(text)[0].clone();
        let clauses: Vec<&str> = clause_spans(text, &sentence)
            .into_iter()
            .map(|span| &text[span])
            .collect();
        assert_eq!(clauses, ["Le soir,", "nous avons dîné;", "c'était bon."]);
    }
}
