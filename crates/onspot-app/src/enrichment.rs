// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a stored take learns on demand: its three translations, the meaning
//! of each word, and the meaning of a phrase the learner selected. Each is
//! fetched once from the learner's model and saved on the take, so later
//! views are instant and work offline.

use onspot_domain::{Attempt, GlossedRange, PhraseGloss, TextGlosses, TranslationSet};
use onspot_dsp::gloss::{section_at_of, section_text, spans_from_utf16, word_spans, WordRange};
use onspot_dsp::segments::TextSpan;
use onspot_ports::{CancelToken, CoreError, GlossSection, LlmProvider, RecordsStore};

use crate::practice::PracticeConfig;
use crate::usage_ledger::hash_text;

/// The prefix of a word-gloss map key: `numbered:<hash>` (English) or
/// `numbered:<language>:<hash>`. Meanings saved before words were asked for
/// by number sit under older keys and are fetched again.
pub const GLOSS_KEY_PREFIX: &str = "numbered:";

/// The language of instruction whose gloss keys carry no language part.
const UNMARKED_INSTRUCTION_LANGUAGE: &str = "en";

/// Where a text's meanings are kept on its take: per language of instruction,
/// so a change of language fetches new ones.
pub fn gloss_key(text: &str, instruction_language: &str) -> String {
    let text_key = if instruction_language == UNMARKED_INSTRUCTION_LANGUAGE {
        hash_text(text)
    } else {
        format!("{instruction_language}:{}", hash_text(text))
    };
    format!("{GLOSS_KEY_PREFIX}{text_key}")
}

/// A selected phrase on one of a take's texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhraseSelection<'a> {
    /// The transcript or the correct version the phrase is in.
    pub text: &'a str,
    /// First and last word of the selection.
    pub start: i64,
    pub end: i64,
    pub phrase: &'a str,
}

/// The on-demand meanings of one stored take.
pub struct EnrichTake<'a> {
    records: &'a dyn RecordsStore,
    llm: &'a dyn LlmProvider,
    config: &'a PracticeConfig,
}

impl<'a> EnrichTake<'a> {
    /// Creates the use case over the repositories, the learner's model and
    /// the open session's languages.
    pub fn new(
        records: &'a dyn RecordsStore,
        llm: &'a dyn LlmProvider,
        config: &'a PracticeConfig,
    ) -> Self {
        Self {
            records,
            llm,
            config,
        }
    }

    /// Translates the take's correct version (the transcript itself when
    /// there was nothing to fix) into the three study views, and saves them.
    ///
    /// @param now The change time (RFC 3339).
    pub async fn translations(
        &self,
        attempt_id: &str,
        now: &str,
    ) -> Result<TranslationSet, CoreError> {
        const FAILED: &str = "translations.persistence_failed";

        let mut attempt = self.stored_attempt(attempt_id, FAILED).await?;
        let text = attempt
            .corrected_text
            .clone()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| attempt.transcript.clone());

        let mut translations = self
            .llm
            .translate(
                &text,
                &self.config.llm_endpoint,
                &self.config.target_language_name,
                &self.config.instruction_language_name,
                &CancelToken::new(),
            )
            .await?;
        translations.instruction_language = Some(self.config.instruction_language_id.clone());

        attempt.translation = Some(translations.idiomatic.clone());
        attempt.translations = Some(translations.clone());
        attempt.updated_at = now.to_owned();
        self.save(&attempt, FAILED).await?;
        Ok(translations)
    }

    /// The meanings around one word of a take's text: the section of whole
    /// sentences it belongs to, about a paragraph, in one request. A section
    /// already fetched for these meanings (and, when asked for, its
    /// part-of-speech labels) is read back instead of paid for again.
    ///
    /// @param word_index The pointed-at word; `None` glosses the whole text in
    ///   one request, as older callers did.
    /// @param page_words The words as the page cut them, `[start, end)` in
    ///   UTF-16 code units, for a script written without spaces (`None`: the
    ///   core's own word breaks). Indexes and the model's numbered words then
    ///   follow the page's words.
    /// @returns The key the meanings are stored under, and the merged meanings
    ///   for the whole text.
    pub async fn glosses(
        &self,
        attempt_id: &str,
        text: &str,
        word_index: Option<usize>,
        page_words: Option<&[[usize; 2]]>,
        with_pos: bool,
        now: &str,
    ) -> Result<(String, TextGlosses), CoreError> {
        const FAILED: &str = "glosses.persistence_failed";

        let mut attempt = self.stored_attempt(attempt_id, FAILED).await?;
        let key = gloss_key(text, &self.config.instruction_language_id);
        let mut glosses_by_text = attempt.word_glosses.clone().unwrap_or_default();
        let words = match page_words {
            Some(spans) => spans_from_utf16(text, spans).ok_or_else(|| {
                CoreError::new(
                    "glosses.invalid_word_spans",
                    "The word positions sent with the text do not fit it.",
                )
            })?,
            None => word_spans(text),
        };
        if words.is_empty() {
            return Ok((key, empty_glosses()));
        }

        let section = word_index
            .and_then(|index| section_at_of(text, &words, index))
            .unwrap_or(WordRange {
                start: 0,
                end: words.len() - 1,
            });
        let saved = glosses_by_text.get(&key).cloned();
        if let Some(existing) = &saved {
            if section_ready(existing, section, with_pos) {
                return Ok((key, existing.clone()));
            }
        }

        let fetched = self
            .llm
            .gloss(
                GlossSection {
                    text: section_text(text, &words, section),
                    words: &section_words(text, &words, section),
                },
                &self.config.llm_endpoint,
                &self.config.target_language_name,
                &self.config.instruction_language_name,
                with_pos,
                &CancelToken::new(),
            )
            .await?;
        let merged = merge_section(saved.as_ref(), &fetched, section, words.len());

        glosses_by_text.insert(key.clone(), merged.clone());
        attempt.word_glosses = Some(glosses_by_text);
        attempt.updated_at = now.to_owned();
        self.save(&attempt, FAILED).await?;
        Ok((key, merged))
    }

    /// The meaning of a phrase the learner selected, in the context of its
    /// text; a selection translated before is read back.
    pub async fn phrase(
        &self,
        attempt_id: &str,
        selection: &PhraseSelection<'_>,
        now: &str,
    ) -> Result<String, CoreError> {
        const FAILED: &str = "phrases.persistence_failed";

        let mut attempt = self.stored_attempt(attempt_id, FAILED).await?;
        let key = gloss_key(selection.text, &self.config.instruction_language_id);
        let mut glosses_by_text = attempt.word_glosses.clone().unwrap_or_default();
        let saved = glosses_by_text.get(&key).and_then(|glosses| {
            glosses.phrases.iter().find(|phrase| {
                phrase.origin == SELECTION_ORIGIN
                    && phrase.start == selection.start
                    && phrase.end == selection.end
            })
        });
        if let Some(saved) = saved {
            return Ok(saved.meaning.clone());
        }

        let meaning = self
            .llm
            .phrase(
                selection.phrase,
                selection.text,
                &self.config.llm_endpoint,
                &self.config.target_language_name,
                &self.config.instruction_language_name,
                &CancelToken::new(),
            )
            .await?;

        let glosses = glosses_by_text.entry(key).or_insert_with(empty_glosses);
        glosses.phrases.push(PhraseGloss {
            start: selection.start,
            end: selection.end,
            meaning: meaning.clone(),
            origin: String::from(SELECTION_ORIGIN),
        });
        attempt.word_glosses = Some(glosses_by_text);
        attempt.updated_at = now.to_owned();
        self.save(&attempt, FAILED).await?;
        Ok(meaning)
    }

    async fn stored_attempt(&self, attempt_id: &str, failed: &str) -> Result<Attempt, CoreError> {
        self.records
            .get_attempt(attempt_id)
            .await
            .map_err(|error| CoreError::new(failed, error.message))?
            .ok_or_else(|| {
                CoreError::new("practice.attempt_not_found", "the attempt is not stored")
            })
    }

    async fn save(&self, attempt: &Attempt, failed: &str) -> Result<(), CoreError> {
        self.records
            .put_attempt(attempt)
            .await
            .map_err(|error| CoreError::new(failed, error.message))
    }
}

/// Phrase meanings the learner asked for by selecting text, as opposed to
/// the expressions the word-meaning request finds.
const SELECTION_ORIGIN: &str = "selection";

fn empty_glosses() -> TextGlosses {
    TextGlosses {
        words: Vec::new(),
        phrases: Vec::new(),
        pos: None,
        pos_sections: None,
        sections: None,
    }
}

/// Whether the saved meanings already cover a section, including its
/// part-of-speech labels when the learner wants them.
/// The words of one section, in order: what the model numbers and glosses.
fn section_words(text: &str, words: &[TextSpan], section: WordRange) -> Vec<String> {
    words[section.start..=section.end]
        .iter()
        .map(|word| word.of(text).to_owned())
        .collect()
}

fn section_ready(existing: &TextGlosses, section: WordRange, with_pos: bool) -> bool {
    let meanings = match &existing.sections {
        Some(ranges) => ranges.iter().any(|range| covers(range, section.start)),
        // Meanings saved whole, before sections, cover every word.
        None => !existing.words.is_empty(),
    };
    if !meanings {
        return false;
    }
    if !with_pos {
        return true;
    }

    let labelled = existing
        .pos
        .as_ref()
        .and_then(|labels| labels.get(section.start))
        .is_some_and(|label| !label.trim().is_empty());
    labelled
        || existing
            .pos_sections
            .as_ref()
            .is_some_and(|ranges| ranges.iter().any(|range| covers(range, section.start)))
}

fn covers(range: &GlossedRange, index: usize) -> bool {
    range.start <= index as i64 && index as i64 <= range.end
}

/// Puts one fetched section into the meanings saved for the whole text:
/// meanings elsewhere and selections stay, and a legacy whole-text record
/// keeps its "covers every word" meaning instead of gaining sections.
fn merge_section(
    saved: Option<&TextGlosses>,
    fetched: &TextGlosses,
    section: WordRange,
    word_count: usize,
) -> TextGlosses {
    let mut words = vec![String::new(); word_count];
    if let Some(saved) = saved {
        for (index, word) in saved.words.iter().enumerate().take(word_count) {
            words[index] = word.clone();
        }
    }
    for (offset, word) in fetched.words.iter().enumerate() {
        if let Some(slot) = words.get_mut(section.start + offset) {
            *slot = word.clone();
        }
    }

    let mut phrases = saved
        .map(|glosses| glosses.phrases.clone())
        .unwrap_or_default();
    phrases.retain(|phrase| {
        phrase.origin == SELECTION_ORIGIN
            || phrase.end < section.start as i64
            || phrase.start > section.end as i64
    });
    phrases.extend(fetched.phrases.iter().map(|phrase| PhraseGloss {
        start: phrase.start + section.start as i64,
        end: phrase.end + section.start as i64,
        meaning: phrase.meaning.clone(),
        origin: phrase.origin.clone(),
    }));

    let mut pos_sections = saved.and_then(|glosses| glosses.pos_sections.clone());
    if fetched.pos.is_some() {
        replace_range(pos_sections.get_or_insert_with(Vec::new), section);
    }
    let pos = match (&fetched.pos, saved.and_then(|glosses| glosses.pos.clone())) {
        (Some(fetched_labels), saved_labels) => {
            let mut labels = saved_labels.unwrap_or_else(|| vec![String::new(); word_count]);
            labels.resize(word_count, String::new());
            for (offset, label) in fetched_labels.iter().enumerate() {
                if let Some(slot) = labels.get_mut(section.start + offset) {
                    *slot = label.clone();
                }
            }
            Some(labels)
        }
        (None, saved_labels) => saved_labels,
    };

    let sections = match saved.and_then(|glosses| glosses.sections.clone()) {
        Some(mut ranges) => {
            replace_range(&mut ranges, section);
            Some(ranges)
        }
        None if saved.is_some_and(|glosses| !glosses.words.is_empty()) => None,
        None => Some(vec![glossed_range(section)]),
    };

    TextGlosses {
        words,
        phrases,
        pos,
        pos_sections,
        sections,
    }
}

fn replace_range(ranges: &mut Vec<GlossedRange>, section: WordRange) {
    let section = glossed_range(section);
    ranges.retain(|range| range.start != section.start || range.end != section.end);
    ranges.push(section);
    ranges.sort_by_key(|range| range.start);
}

fn glossed_range(section: WordRange) -> GlossedRange {
    GlossedRange {
        start: section.start as i64,
        end: section.end as i64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(start: i64, end: i64) -> GlossedRange {
        GlossedRange { start, end }
    }

    fn meanings(words: &[&str], sections: Option<Vec<GlossedRange>>) -> TextGlosses {
        TextGlosses {
            words: words.iter().map(|word| String::from(*word)).collect(),
            phrases: Vec::new(),
            pos: None,
            pos_sections: None,
            sections,
        }
    }

    #[test]
    fn gloss_cache_keys_match_the_legacy_hash() {
        assert_eq!(hash_text("Bonjour je vais"), "ed9c0c8e-f");
        assert_eq!(hash_text("Bonjour je vais é"), "d966b3b9-h");
        assert_eq!(gloss_key("Bonjour je vais", "en"), "numbered:ed9c0c8e-f");
        assert_eq!(gloss_key("Bonjour je vais", "es"), "numbered:es:ed9c0c8e-f");
    }

    #[test]
    fn a_section_merges_into_a_full_text_array_and_keeps_earlier_sections() {
        let saved = meanings(&["hello", "", "", ""], Some(vec![range(0, 0)]));
        let fetched = meanings(&["there", "you", "are"], None);
        let merged = merge_section(Some(&saved), &fetched, WordRange { start: 1, end: 3 }, 4);
        assert_eq!(merged.words, ["hello", "there", "you", "are"]);
        assert_eq!(merged.sections, Some(vec![range(0, 0), range(1, 3)]));
    }

    #[test]
    fn a_legacy_whole_text_gloss_stays_whole() {
        let saved = meanings(&["hello", "there"], None);
        let fetched = meanings(&["there"], None);
        let merged = merge_section(Some(&saved), &fetched, WordRange { start: 1, end: 1 }, 2);
        assert_eq!(merged.words, ["hello", "there"]);
        assert_eq!(merged.sections, None);
    }

    #[test]
    fn fetching_pos_keeps_meanings_and_records_the_section() {
        let saved = meanings(&["hello", "there"], Some(vec![range(0, 1)]));
        let fetched = TextGlosses {
            words: vec![String::from("there")],
            phrases: Vec::new(),
            pos: Some(vec![String::from("adv")]),
            pos_sections: None,
            sections: Some(vec![range(0, 0)]),
        };
        let merged = merge_section(Some(&saved), &fetched, WordRange { start: 1, end: 1 }, 2);
        assert_eq!(merged.words, ["hello", "there"]);
        assert_eq!(merged.pos, Some(vec![String::new(), String::from("adv")]));
        assert_eq!(merged.pos_sections, Some(vec![range(1, 1)]));
    }

    #[test]
    fn a_section_with_meanings_but_no_pos_is_not_ready_when_pos_is_wanted() {
        let existing = meanings(&["hello", "", ""], Some(vec![range(0, 2)]));
        let section = WordRange { start: 1, end: 1 };
        assert!(section_ready(&existing, section, false));
        assert!(!section_ready(&existing, section, true));
    }

    #[test]
    fn a_section_whose_pos_was_fetched_is_ready_even_when_a_label_is_blank() {
        let existing = TextGlosses {
            words: vec![String::from("hello"), String::from("there")],
            phrases: Vec::new(),
            pos: Some(vec![String::from("intj"), String::new()]),
            pos_sections: Some(vec![range(0, 1)]),
            sections: Some(vec![range(0, 1)]),
        };
        assert!(section_ready(
            &existing,
            WordRange { start: 1, end: 1 },
            true
        ));
    }

    #[test]
    fn a_reselected_section_replaces_its_expressions_but_keeps_selections() {
        let saved = TextGlosses {
            words: vec![String::from("a"), String::from("b")],
            phrases: vec![
                PhraseGloss {
                    start: 0,
                    end: 1,
                    meaning: String::from("old expression"),
                    origin: String::from("expression"),
                },
                PhraseGloss {
                    start: 0,
                    end: 0,
                    meaning: String::from("chosen"),
                    origin: String::from(SELECTION_ORIGIN),
                },
            ],
            pos: None,
            pos_sections: None,
            sections: Some(vec![range(0, 1)]),
        };
        let fetched = TextGlosses {
            words: vec![String::from("a"), String::from("b")],
            phrases: vec![PhraseGloss {
                start: 0,
                end: 1,
                meaning: String::from("new expression"),
                origin: String::from("expression"),
            }],
            pos: None,
            pos_sections: None,
            sections: Some(vec![range(0, 0)]),
        };
        let merged = merge_section(Some(&saved), &fetched, WordRange { start: 0, end: 1 }, 2);
        assert_eq!(merged.phrases.len(), 2);
        assert!(merged
            .phrases
            .iter()
            .any(|phrase| phrase.meaning == "chosen"));
        assert!(merged
            .phrases
            .iter()
            .any(|phrase| phrase.meaning == "new expression"));
        assert!(!merged
            .phrases
            .iter()
            .any(|phrase| phrase.meaning == "old expression"));
    }
}
