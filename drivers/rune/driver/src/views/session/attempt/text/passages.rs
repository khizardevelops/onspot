// SPDX-License-Identifier: AGPL-3.0-or-later

//! "Did you mean to say?" without repeating a long take
//! (`lib/utils/correctedPassages.ts`): the parts of the correct version that
//! differ from what was said, each in its context.
//!
//! The two texts are aligned word by word, ignoring case, apostrophe style
//! and punctuation (the recogniser and the LLM punctuate differently). Svelte
//! aligns them with jsdiff's `diffArrays`; here a longest-common-subsequence
//! alignment does the same work (see [`align_words`]). Each change is shown
//! in its sentence; a very long sentence is cut to the clauses around the
//! change, and a clause that is itself too long to a window of words.
//! Passages that overlap, touch, or are a few words apart become one.

use std::collections::{BTreeMap, BTreeSet};

use super::segments::{SENTENCE_END_MARKS, TextSpan, clause_spans, sentence_spans};
use super::words::{TextToken, comparable_word, word_tokens};

/// A sentence longer than this (in words) is cut to the clauses around the change.
const LONG_SENTENCE_WORDS: usize = 30;

/// Fewer words than this is too little context: neighbouring clauses are added.
const MIN_CONTEXT_WORDS: usize = 8;

/// Words kept on each side of a change inside a clause that is itself too long.
const WINDOW_SIDE_WORDS: usize = 8;

/// Passages this few words apart are joined: a gap hiding two words helps nobody.
const JOIN_GAP_WORDS: usize = 3;

/// Words `start..=end` by index among a text's word tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WordRange {
    start: usize,
    end: usize,
}

impl WordRange {
    fn count(self) -> usize {
        self.end - self.start + 1
    }
}

/// A sentence or a clause: where it is in the text, and which words it holds.
#[derive(Clone, Debug)]
struct TextUnit {
    span: TextSpan,
    words: WordRange,
}

/// The correct version against what was said.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CorrectedPassages {
    /// The excerpts to show, in order, by byte offsets of the correct version.
    pub passages: Vec<TextSpan>,
    /// Word indexes (among the correct version's words) that differ from what was said.
    pub changed_words: BTreeSet<usize>,
    /// Words the learner said that the correct version drops, as said, by the
    /// word index they stood before; the word count means "after the last word".
    pub removed_before: BTreeMap<usize, String>,
    /// Words a fix replaces, as said, by the index of the fix's first word.
    pub replaced_before: BTreeMap<usize, String>,
    /// True when one passage is the whole text: nothing would be left out.
    pub covers_whole_text: bool,
}

/// What a word-by-word alignment says about one stretch of the two texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Difference {
    /// `count` words said as in the correct version.
    Same(usize),
    /// `count` words of the correct version that were not said.
    Added(usize),
    /// `count` words said that the correct version does not have.
    Removed(usize),
}

impl Difference {
    fn is_added(self) -> bool {
        matches!(self, Self::Added(_))
    }

    fn count(self) -> usize {
        match self {
            Self::Same(count) | Self::Added(count) | Self::Removed(count) => count,
        }
    }
}

/// The parts of the correct version to show for "Did you mean to say?", and
/// the changed words to mark in them.
pub fn corrected_passages(said: &str, corrected: &str) -> CorrectedPassages {
    let correct_words = word_tokens(corrected);
    if correct_words.is_empty() {
        return CorrectedPassages::default();
    }

    let said_words = word_tokens(said);
    let comparison = compare_words(said, &said_words, corrected, &correct_words);

    let sentences = units_of(&sentence_spans(corrected), &correct_words);
    let sentence_of_word = index_words_by_unit(&sentences, correct_words.len());

    let context_ranges: Vec<WordRange> = comparison
        .changed_ranges
        .iter()
        .map(|change| {
            let first = &sentences[sentence_of_word[change.start]];
            let last = &sentences[sentence_of_word[change.end]];
            context_around(*change, first, last, corrected, &correct_words)
        })
        .collect();
    let joined_ranges = join_nearby(context_ranges);

    let passages = joined_ranges
        .iter()
        .map(|range| passage_of(*range, &sentences, &sentence_of_word, &correct_words))
        .collect();
    let last_word = correct_words.len() - 1;
    let covers_whole_text = joined_ranges.len() == 1
        && joined_ranges[0].start == 0
        && joined_ranges[0].end == last_word;

    CorrectedPassages {
        passages,
        changed_words: comparison.changed_words,
        removed_before: comparison.removed_before,
        replaced_before: comparison.replaced_before,
        covers_whole_text,
    }
}

/// The alignment's findings (`compareWords`).
struct Comparison {
    changed_words: BTreeSet<usize>,
    removed_before: BTreeMap<usize, String>,
    replaced_before: BTreeMap<usize, String>,
    /// Each change as a range of the correct version's words; dropped words
    /// as the word beside their gap.
    changed_ranges: Vec<WordRange>,
}

/// Adds words said at a position to a map of them, after any already there.
fn append_said(said_by_word: &mut BTreeMap<usize, String>, word_index: usize, said: &str) {
    said_by_word
        .entry(word_index)
        .and_modify(|before| {
            before.push(' ');
            before.push_str(said);
        })
        .or_insert_with(|| said.to_owned());
}

/// Aligns what was said with the correct version and reads off what changed.
fn compare_words(
    said: &str,
    said_words: &[TextToken],
    corrected: &str,
    correct_words: &[TextToken],
) -> Comparison {
    let comparable = |text: &str, words: &[TextToken]| -> Vec<String> {
        words
            .iter()
            .map(|token| comparable_word(token.text(text)))
            .collect()
    };
    let differences = align_words(
        &comparable(said, said_words),
        &comparable(corrected, correct_words),
    );

    let mut comparison = Comparison {
        changed_words: BTreeSet::new(),
        removed_before: BTreeMap::new(),
        replaced_before: BTreeMap::new(),
        changed_ranges: Vec::new(),
    };
    let last_word = correct_words.len() - 1;
    let mut said_index = 0;
    let mut correct_index = 0;

    for (position, difference) in differences.iter().enumerate() {
        match *difference {
            Difference::Same(count) => {
                said_index += count;
                correct_index += count;
            }
            Difference::Added(count) => {
                let range = WordRange {
                    start: correct_index,
                    end: correct_index + count - 1,
                };
                comparison.changed_words.extend(range.start..=range.end);
                comparison.changed_ranges.push(range);
                correct_index += count;
            }
            Difference::Removed(count) => {
                let said_text =
                    &said[said_words[said_index].start..said_words[said_index + count - 1].end];

                // Words said in place of others stand before the fix that replaces them.
                let next = differences.get(position + 1).copied();
                let previous = position
                    .checked_sub(1)
                    .and_then(|before| differences.get(before).copied());
                let is_replaced_by_next = next.is_some_and(Difference::is_added);
                let is_replaced_by_previous =
                    !is_replaced_by_next && previous.is_some_and(Difference::is_added);
                if is_replaced_by_next {
                    append_said(&mut comparison.replaced_before, correct_index, said_text);
                }
                if let Some(previous) = previous.filter(|_| is_replaced_by_previous) {
                    let fix_start = correct_index - previous.count();
                    append_said(&mut comparison.replaced_before, fix_start, said_text);
                }

                let is_dropped = !is_replaced_by_next && !is_replaced_by_previous;
                if is_dropped {
                    append_said(&mut comparison.removed_before, correct_index, said_text);
                    let beside_gap =
                        word_beside_dropped(said, said_words, said_index, correct_index, last_word);
                    comparison.changed_ranges.push(WordRange {
                        start: beside_gap,
                        end: beside_gap,
                    });
                }
                said_index += count;
            }
        }
    }
    comparison
}

/// The correct version's word that dropped words are shown beside: the next
/// one when they started a sentence ("… merci. Ouais, franchement" belongs
/// with "Franchement"), or when nothing comes before; otherwise the last.
fn word_beside_dropped(
    said: &str,
    said_words: &[TextToken],
    said_index: usize,
    correct_index: usize,
    last_word: usize,
) -> usize {
    let text_before_dropped = match said_index {
        0 => "",
        _ => &said[said_words[said_index - 1].end..said_words[said_index].start],
    };
    let dropped_start_sentence =
        said_index == 0 || text_before_dropped.contains(SENTENCE_END_MARKS);
    let has_word_after = correct_index <= last_word;
    let has_word_before = correct_index > 0;
    let belongs_after = has_word_after && (dropped_start_sentence || !has_word_before);

    if belongs_after {
        correct_index
    } else {
        correct_index - 1
    }
}

/// Aligns two word lists on their longest common subsequence, as jsdiff's
/// `diffArrays` does: shared words are `Same`, and each stretch between them
/// is what was said (`Removed`) before what replaces it (`Added`). The common
/// start and end are matched first, so a take with a few fixes far apart
/// compares only the stretch between its first and last fix.
fn align_words(said: &[String], correct: &[String]) -> Vec<Difference> {
    let common_start = said.iter().zip(correct).take_while(|(a, b)| a == b).count();
    let common_end = said[common_start..]
        .iter()
        .rev()
        .zip(correct[common_start..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let said_middle = &said[common_start..said.len() - common_end];
    let correct_middle = &correct[common_start..correct.len() - common_end];

    let mut steps = vec![Step::Same; common_start];
    steps.extend(middle_steps(said_middle, correct_middle));
    steps.extend(vec![Step::Same; common_end]);
    group_steps(&steps)
}

/// One word's step through the alignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Same,
    Added,
    Removed,
}

/// The alignment of two word lists by dynamic programming: `lengths[i][j]` is
/// the longest common subsequence of `said[i..]` and `correct[j..]`.
fn middle_steps(said: &[String], correct: &[String]) -> Vec<Step> {
    let columns = correct.len() + 1;
    let mut lengths = vec![0_u32; (said.len() + 1) * columns];
    for i in (0..said.len()).rev() {
        for j in (0..correct.len()).rev() {
            lengths[i * columns + j] = if said[i] == correct[j] {
                lengths[(i + 1) * columns + j + 1] + 1
            } else {
                lengths[(i + 1) * columns + j].max(lengths[i * columns + j + 1])
            };
        }
    }

    let mut steps = Vec::with_capacity(said.len() + correct.len());
    let (mut i, mut j) = (0, 0);
    while i < said.len() && j < correct.len() {
        if said[i] == correct[j] {
            steps.push(Step::Same);
            i += 1;
            j += 1;
        } else if lengths[(i + 1) * columns + j] >= lengths[i * columns + j + 1] {
            // What was said goes before what replaces it.
            steps.push(Step::Removed);
            i += 1;
        } else {
            steps.push(Step::Added);
            j += 1;
        }
    }
    steps.extend(vec![Step::Removed; said.len() - i]);
    steps.extend(vec![Step::Added; correct.len() - j]);
    order_removals_first(steps)
}

/// Within each stretch between shared words, puts the removals before the
/// additions, as one replacement reads.
fn order_removals_first(steps: Vec<Step>) -> Vec<Step> {
    let mut ordered = Vec::with_capacity(steps.len());
    for stretch in steps.split_inclusive(|step| *step == Step::Same) {
        let (changes, shared) = match stretch.last() {
            Some(Step::Same) => (&stretch[..stretch.len() - 1], Some(Step::Same)),
            _ => (stretch, None),
        };
        ordered.extend(changes.iter().filter(|step| **step == Step::Removed));
        ordered.extend(changes.iter().filter(|step| **step == Step::Added));
        ordered.extend(shared);
    }
    ordered
}

/// Runs of the same step, counted.
fn group_steps(steps: &[Step]) -> Vec<Difference> {
    steps
        .chunk_by(|a, b| a == b)
        .map(|run| match run[0] {
            Step::Same => Difference::Same(run.len()),
            Step::Added => Difference::Added(run.len()),
            Step::Removed => Difference::Removed(run.len()),
        })
        .collect()
}

/// Pairs each span (sentence or clause) with the words inside it; spans
/// without words are dropped.
fn units_of(spans: &[TextSpan], words: &[TextToken]) -> Vec<TextUnit> {
    let first_start = spans.first().map_or(0, |span| span.start);
    let Some(mut word_index) = words.iter().position(|word| word.start >= first_start) else {
        return Vec::new();
    };

    let mut units = Vec::new();
    for span in spans {
        while word_index < words.len() && words[word_index].start < span.start {
            word_index += 1;
        }
        let first_word = word_index;
        while word_index < words.len() && words[word_index].end <= span.end {
            word_index += 1;
        }
        if word_index > first_word {
            units.push(TextUnit {
                span: span.clone(),
                words: WordRange {
                    start: first_word,
                    end: word_index - 1,
                },
            });
        }
    }
    units
}

/// For every word, the index of the unit (sentence) that holds it.
fn index_words_by_unit(units: &[TextUnit], word_count: usize) -> Vec<usize> {
    let mut unit_of_word = vec![0; word_count];
    for (unit_index, unit) in units.iter().enumerate() {
        for slot in &mut unit_of_word[unit.words.start..=unit.words.end] {
            *slot = unit_index;
        }
    }
    unit_of_word
}

/// The words to show around one change: its sentence (or sentences), or, in
/// a very long sentence, the clauses around it.
fn context_around(
    change: WordRange,
    first_sentence: &TextUnit,
    last_sentence: &TextUnit,
    text: &str,
    words: &[TextToken],
) -> WordRange {
    let sentence_words = WordRange {
        start: first_sentence.words.start,
        end: last_sentence.words.end,
    };
    let is_one_long_sentence =
        first_sentence.words == last_sentence.words && sentence_words.count() > LONG_SENTENCE_WORDS;
    if !is_one_long_sentence {
        return sentence_words;
    }
    clauses_around(change, first_sentence, text, words)
}

/// The clauses of a long sentence that hold a change, grown by the shorter
/// neighbouring clause until there is enough context; a window of words
/// around the change when even that is too long.
fn clauses_around(
    change: WordRange,
    sentence: &TextUnit,
    text: &str,
    words: &[TextToken],
) -> WordRange {
    let clauses = units_of(&clause_spans(text, &sentence.span), words);
    let first = clauses
        .iter()
        .position(|clause| clause.words.end >= change.start);
    let last = clauses
        .iter()
        .rposition(|clause| clause.words.start <= change.end);
    let (Some(mut first_clause), Some(mut last_clause)) = (first, last) else {
        return sentence.words;
    };

    let shown_words = |first: usize, last: usize| WordRange {
        start: clauses[first].words.start,
        end: clauses[last].words.end,
    };
    while shown_words(first_clause, last_clause).count() < MIN_CONTEXT_WORDS {
        let words_before = first_clause
            .checked_sub(1)
            .map_or(usize::MAX, |before| clauses[before].words.count());
        let words_after = clauses
            .get(last_clause + 1)
            .map_or(usize::MAX, |after| after.words.count());
        let can_grow = words_before != usize::MAX || words_after != usize::MAX;
        if !can_grow {
            break;
        }
        if words_after <= words_before {
            last_clause += 1;
        } else {
            first_clause -= 1;
        }
    }

    let clause_words = shown_words(first_clause, last_clause);
    if clause_words.count() <= LONG_SENTENCE_WORDS {
        return clause_words;
    }
    WordRange {
        start: sentence
            .words
            .start
            .max(change.start.saturating_sub(WINDOW_SIDE_WORDS)),
        end: sentence.words.end.min(change.end + WINDOW_SIDE_WORDS),
    }
}

/// Joins ranges that overlap, touch, or leave only a few words between them.
fn join_nearby(mut ranges: Vec<WordRange>) -> Vec<WordRange> {
    ranges.sort_by_key(|range| range.start);
    let mut joined: Vec<WordRange> = Vec::new();
    for range in ranges {
        match joined.last_mut() {
            Some(previous) if range.start <= previous.end + 1 + JOIN_GAP_WORDS => {
                previous.end = previous.end.max(range.end);
            }
            _ => joined.push(range),
        }
    }
    joined
}

/// The bytes a range of words covers: a range that starts or ends with a
/// sentence takes the sentence's own edges (its full stop, a French « ? »);
/// one cut out of a sentence starts and ends with its words.
fn passage_of(
    range: WordRange,
    sentences: &[TextUnit],
    sentence_of_word: &[usize],
    words: &[TextToken],
) -> TextSpan {
    let start_sentence = &sentences[sentence_of_word[range.start]];
    let end_sentence = &sentences[sentence_of_word[range.end]];
    let cut_before = range.start > start_sentence.words.start;
    let cut_after = range.end < end_sentence.words.end;

    let start = if cut_before {
        words[range.start].start
    } else {
        start_sentence.span.start
    };
    let end = if cut_after {
        words[range.end].end
    } else {
        end_sentence.span.end
    };
    start..end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replacement_marks_the_fix_and_keeps_what_was_said_before_it() {
        let said = "Samedi dernier, j'ai allé au marché.";
        let corrected = "Samedi dernier, je suis allé au marché.";
        let parts = corrected_passages(said, corrected);
        assert_eq!(parts.changed_words, BTreeSet::from([2, 3]));
        assert_eq!(
            parts.replaced_before.get(&2).map(String::as_str),
            Some("j'ai")
        );
        assert!(parts.covers_whole_text);
    }

    #[test]
    fn a_long_take_shows_each_fix_in_its_own_sentence() {
        let said = "Le lendemain, nous avons monté à la colline. Il pleuvait très fort toute la matinée. Elle nous a raconté beaucoup des histoires.";
        let corrected = "Le lendemain, nous sommes montés sur la colline. Il pleuvait très fort toute la matinée. Elle nous a raconté beaucoup d'histoires.";
        let parts = corrected_passages(said, corrected);
        let shown: Vec<&str> = parts
            .passages
            .iter()
            .map(|span| &corrected[span.clone()])
            .collect();
        assert_eq!(
            shown,
            [
                "Le lendemain, nous sommes montés sur la colline.",
                "Elle nous a raconté beaucoup d'histoires."
            ]
        );
        assert_eq!(
            parts.replaced_before.get(&3).map(String::as_str),
            Some("avons monté à")
        );
        assert!(!parts.covers_whole_text);
    }

    #[test]
    fn fixes_a_few_words_apart_share_one_passage() {
        // "Il pleuvait." hides two words: a gap marker for them helps nobody (`JOIN_GAP_WORDS`).
        let said = "Le lendemain, nous avons monté à la colline. Il pleuvait. Elle nous a raconté beaucoup des histoires.";
        let corrected = "Le lendemain, nous sommes montés sur la colline. Il pleuvait. Elle nous a raconté beaucoup d'histoires.";
        let parts = corrected_passages(said, corrected);
        assert_eq!(parts.passages.len(), 1);
        assert!(parts.covers_whole_text);
    }

    #[test]
    fn dropped_words_are_kept_where_they_were_said() {
        let parts = corrected_passages("Je veux euh partir.", "Je veux partir.");
        assert_eq!(
            parts.removed_before.get(&2).map(String::as_str),
            Some("euh")
        );
        assert!(parts.changed_words.is_empty());
    }
}
