// SPDX-License-Identifier: AGPL-3.0-or-later

//! How a text's words are glossed: consecutive sections of whole sentences,
//! each about a paragraph. Ported from `glossSections` in the archived
//! `glossary.ts`; the transcript asks for the section around the word the
//! learner points at, so a long take is never one huge request and the learner
//! only pays for the part they read.
//!
//! The sections depend only on the text, so they line up across requests and
//! with what was saved. A sentence longer than twice [`GLOSS_SECTION_WORDS`]
//! (speech recognised without punctuation) is cut into windows of that size.

use once_cell::sync::Lazy;
use regex::Regex;

use crate::segments::{sentence_spans, TextSpan};

/// Words glossed in one request: about a paragraph of speech.
pub const GLOSS_SECTION_WORDS: usize = 90;

static WORD: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[\p{L}\p{N}]+(?:['’\-\u{200c}][\p{L}\p{N}]+)*").expect("word regex"));

/// A run of word indexes in a text, `end` inclusive. Indexes are positions in
/// [`word_spans`], matching the numbered words sent to the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordRange {
    pub start: usize,
    pub end: usize,
}

impl WordRange {
    /// How many words the range holds.
    pub fn len(&self) -> usize {
        self.end - self.start + 1
    }

    /// Whether the range covers no word (only possible when constructed by hand).
    pub fn is_empty(&self) -> bool {
        self.end < self.start
    }

    /// Whether the word at `index` is inside the range.
    pub fn contains(&self, index: usize) -> bool {
        index >= self.start && index <= self.end
    }
}

/// The word tokens of a text, in order, as byte spans.
pub fn word_spans(text: &str) -> Vec<TextSpan> {
    WORD.find_iter(text)
        .map(|word| TextSpan {
            start: word.start(),
            end: word.end(),
        })
        .collect()
}

/// The text of one word range, from its first word's start to its last word's
/// end, with no surrounding spaces.
///
/// @returns An empty string when the range names no word.
pub fn section_text<'a>(text: &'a str, words: &[TextSpan], section: WordRange) -> &'a str {
    match (words.get(section.start), words.get(section.end)) {
        (Some(first), Some(last)) if last.end > first.start => &text[first.start..last.end],
        _ => "",
    }
}

/// How a text's words are glossed: consecutive sections of whole sentences,
/// each about [`GLOSS_SECTION_WORDS`] words. A sentence longer than twice that
/// is cut into windows of that size.
///
/// @returns Word index ranges, inclusive, in order, covering every word.
pub fn sections(text: &str) -> Vec<WordRange> {
    sections_of(text, &word_spans(text))
}

/// [`sections`] over words the caller cut: the page's own word breaks for a
/// script written without spaces (see [`spans_from_utf16`]).
pub fn sections_of(text: &str, words: &[TextSpan]) -> Vec<WordRange> {
    if words.is_empty() {
        return Vec::new();
    }

    let mut sections: Vec<WordRange> = Vec::new();
    let mut open: Option<WordRange> = None;

    for sentence in sentence_word_ranges(text, words) {
        if sentence.len() > GLOSS_SECTION_WORDS * 2 {
            sections.extend(open.take());
            let mut start = sentence.start;
            while start <= sentence.end {
                sections.push(WordRange {
                    start,
                    end: (start + GLOSS_SECTION_WORDS - 1).min(sentence.end),
                });
                start += GLOSS_SECTION_WORDS;
            }
            continue;
        }

        if let Some(range) = open.as_mut() {
            if sentence.end - range.start < GLOSS_SECTION_WORDS {
                range.end = sentence.end;
                continue;
            }
        }
        sections.extend(open.take());
        open = Some(sentence);
    }

    sections.extend(open);
    sections
}

/// The section the word at `index` belongs to, if the text has that word.
pub fn section_at(text: &str, index: usize) -> Option<WordRange> {
    section_at_of(text, &word_spans(text), index)
}

/// [`section_at`] over words the caller cut.
pub fn section_at_of(text: &str, words: &[TextSpan], index: usize) -> Option<WordRange> {
    sections_of(text, words)
        .into_iter()
        .find(|section| section.contains(index))
}

/// Word spans the page measured in UTF-16 code units (JavaScript string
/// offsets), as byte spans of `text`.
///
/// Japanese and Chinese are written without spaces: the page cuts their words
/// with the platform's dictionary segmenter (`Intl.Segmenter`), which this
/// crate has no data for, while [`word_spans`] keeps a whole run as one word.
/// Glossing with the page's words keeps the numbered words the model sees in
/// step with the words the learner points at.
///
/// @returns `None` when a span is empty, out of order, overlapping, past the
///   end of the text or not on a character boundary.
pub fn spans_from_utf16(text: &str, spans: &[[usize; 2]]) -> Option<Vec<TextSpan>> {
    // The byte offset of every UTF-16 position that starts a character, and of the end.
    let mut byte_at_utf16 = std::collections::HashMap::new();
    let mut utf16 = 0;
    for (byte, character) in text.char_indices() {
        byte_at_utf16.insert(utf16, byte);
        utf16 += character.len_utf16();
    }
    byte_at_utf16.insert(utf16, text.len());

    let mut converted = Vec::with_capacity(spans.len());
    let mut previous_end = 0;
    for &[start, end] in spans {
        let in_order = start < end && start >= previous_end;
        let (Some(&start_byte), Some(&end_byte)) =
            (byte_at_utf16.get(&start), byte_at_utf16.get(&end))
        else {
            return None;
        };
        if !in_order {
            return None;
        }
        converted.push(TextSpan {
            start: start_byte,
            end: end_byte,
        });
        previous_end = end;
    }
    Some(converted)
}

/// For each sentence, the range of word indexes inside it; sentences without
/// words are left out, and words after the last sentence close the text.
fn sentence_word_ranges(text: &str, words: &[TextSpan]) -> Vec<WordRange> {
    let mut ranges: Vec<WordRange> = Vec::new();
    let mut index = 0;

    for sentence in sentence_spans(text) {
        let start = index;
        while index < words.len() && words[index].start < sentence.end {
            index += 1;
        }
        if index > start {
            ranges.push(WordRange {
                start,
                end: index - 1,
            });
        }
    }

    if index < words.len() {
        ranges.push(WordRange {
            start: index,
            end: words.len() - 1,
        });
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_word_spans_in_utf16_become_byte_spans() {
        // 私は学生です: "私" "は" "学生" "です", as Intl.Segmenter cuts it.
        let text = "私は学生です。";
        let spans = spans_from_utf16(text, &[[0, 1], [1, 2], [2, 4], [4, 6]]).expect("valid spans");
        let words: Vec<&str> = spans.iter().map(|span| span.of(text)).collect();
        assert_eq!(words, ["私", "は", "学生", "です"]);
    }

    #[test]
    fn page_word_spans_survive_characters_outside_the_basic_plane() {
        // "𠮷" takes two UTF-16 code units and four bytes.
        let text = "𠮷野家";
        let spans = spans_from_utf16(text, &[[0, 2], [2, 4]]).expect("valid spans");
        let words: Vec<&str> = spans.iter().map(|span| span.of(text)).collect();
        assert_eq!(words, ["𠮷", "野家"]);
    }

    #[test]
    fn broken_page_word_spans_are_refused() {
        let text = "私は学生です";
        assert!(spans_from_utf16(text, &[[1, 1]]).is_none(), "empty");
        assert!(
            spans_from_utf16(text, &[[2, 4], [0, 1]]).is_none(),
            "out of order"
        );
        assert!(spans_from_utf16(text, &[[0, 9]]).is_none(), "past the end");
        assert!(
            spans_from_utf16("𠮷", &[[0, 1]]).is_none(),
            "inside a character"
        );
    }

    #[test]
    fn sections_follow_the_words_they_are_given() {
        let text = "私は学生です。毎日日本語を勉強します。";
        let page_words = spans_from_utf16(
            text,
            &[
                [0, 1],
                [1, 2],
                [2, 4],
                [4, 6],
                [7, 9],
                [9, 12],
                [12, 13],
                [13, 15],
                [15, 18],
            ],
        )
        .expect("valid spans");
        let section = section_at_of(text, &page_words, 6).expect("the word is in the text");
        assert_eq!(section, WordRange { start: 0, end: 8 });
        // The built-in tokenizer sees two runs here, so index 6 is not a word of it.
        assert!(section_at(text, 6).is_none());
    }

    fn sentence(words: usize) -> String {
        format!("{}.", vec!["mot"; words].join(" "))
    }

    #[test]
    fn words_are_letter_and_number_runs() {
        let text = "Bonjour, j'ai préféré 3 cafés.";
        let spans = word_spans(text);
        let words: Vec<&str> = spans.iter().map(|span| span.of(text)).collect();
        assert_eq!(words, ["Bonjour", "j'ai", "préféré", "3", "cafés"]);
    }

    #[test]
    fn short_sentences_share_one_section() {
        let text = format!("{} {}", sentence(40), sentence(40));
        assert_eq!(sections(&text), vec![WordRange { start: 0, end: 79 }]);
    }

    #[test]
    fn sentences_that_would_pass_the_cap_start_a_new_section() {
        let text = format!("{} {}", sentence(50), sentence(50));
        assert_eq!(
            sections(&text),
            vec![
                WordRange { start: 0, end: 49 },
                WordRange { start: 50, end: 99 }
            ]
        );
    }

    #[test]
    fn a_sentence_far_past_the_cap_is_cut_into_windows() {
        let text = sentence(200);
        assert_eq!(
            sections(&text),
            vec![
                WordRange { start: 0, end: 89 },
                WordRange {
                    start: 90,
                    end: 179
                },
                WordRange {
                    start: 180,
                    end: 199
                }
            ]
        );
    }

    #[test]
    fn every_word_belongs_to_exactly_one_section() {
        let text = format!("{} {} {}", sentence(30), sentence(170), sentence(10));
        let all = sections(&text);
        let count: usize = all.iter().map(WordRange::len).sum();
        assert_eq!(count, 210);
        for (index, section) in all.iter().enumerate() {
            if let Some(next) = all.get(index + 1) {
                assert_eq!(section.end + 1, next.start);
            }
            assert!(!section.is_empty());
        }
    }

    #[test]
    fn section_text_keeps_the_words_and_drops_surrounding_spaces() {
        let text = "Bonjour le monde. Comment ça va ?";
        let words = word_spans(text);
        assert_eq!(
            section_text(text, &words, WordRange { start: 0, end: 2 }),
            "Bonjour le monde"
        );
        assert_eq!(sections(text), vec![WordRange { start: 0, end: 5 }]);
        assert_eq!(section_at(text, 3), Some(WordRange { start: 0, end: 5 }));
        assert_eq!(section_at(text, 99), None);
    }

    #[test]
    fn a_blank_text_has_no_sections() {
        assert!(sections("   ").is_empty());
        assert!(sections("").is_empty());
    }
}
