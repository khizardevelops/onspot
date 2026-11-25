// SPDX-License-Identifier: AGPL-3.0-or-later

//! The heading a Feedback card shows for one correction.
//!
//! Models sometimes repeat metadata the card already shows (its category tag
//! and severity colour) as a prefix of the label ("Grammar: past tense",
//! "Register — casual greeting"), or give a label that says nothing
//! ("Incorrect"). The heading drops such a prefix and replaces an empty label
//! with an action. A category word that is part of the phrase is kept:
//! "Filler before the first point" stays whole.

use once_cell::sync::Lazy;
use regex::Regex;

use onspot_domain::Correction;

/// A metadata word followed by a separator (`:`, `·`, a dash), at the start.
static TAGGED_PREFIX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)^(?:grammar|register|filler(?:\s+word)?|style|error|warning|suggestion|correction)\s*[:·—–-]\s*",
    )
    .expect("tagged prefix regex")
});

/// A label that is nothing but metadata or a generic word.
static METADATA_ONLY: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)^(?:grammar|register|filler(?:\s+word)?|style|error|warning|suggestion|correction|issue|inappropriate|incorrect|mistake)$",
    )
    .expect("metadata-only regex")
});

/// How many stacked prefixes ("Error: Grammar: …") are removed at most.
const MAX_PREFIXES: usize = 3;

/// The card heading for `correction`: an action for a pure deletion or
/// insertion, otherwise its label without repeated metadata, or a fallback
/// named after its category when the label says nothing.
pub fn correction_title(correction: &Correction) -> String {
    let original = correction.original.trim();
    let replacement = correction.replacement.trim();

    let is_deletion = !original.is_empty() && replacement.is_empty();
    if is_deletion {
        let removes_phrase = original.contains(char::is_whitespace);
        return String::from(if removes_phrase {
            "Omit this phrase"
        } else {
            "Omit this word"
        });
    }
    let is_insertion = original.is_empty() && !replacement.is_empty();
    if is_insertion {
        return String::from("Add the missing phrase");
    }

    let label = without_tagged_prefixes(correction.label.trim());
    if label.is_empty() || METADATA_ONLY.is_match(&label) {
        return String::from(fallback_title(&correction.category));
    }
    if label.eq_ignore_ascii_case("vocabulary") {
        return String::from("Stronger word choice");
    }
    if label.eq_ignore_ascii_case("connector") {
        return String::from("Smoother connection");
    }
    with_capital_initial(&label)
}

/// Removes up to [`MAX_PREFIXES`] metadata prefixes that end in a separator.
fn without_tagged_prefixes(label: &str) -> String {
    let mut remaining = label.to_owned();
    for _ in 0..MAX_PREFIXES {
        let stripped = TAGGED_PREFIX.replace(&remaining, "").into_owned();
        if stripped == remaining {
            break;
        }
        remaining = stripped;
    }
    remaining.trim().to_owned()
}

/// The action a card shows when the label names no problem.
fn fallback_title(category: &str) -> &'static str {
    match category {
        "grammar" => "Grammar fix",
        "register" => "Better fit for this context",
        "filler" => "Smoother delivery",
        _ => "More natural phrasing",
    }
}

/// `text` with its first letter upper-cased ("past tense" → "Past tense").
fn with_capital_initial(text: &str) -> String {
    let mut characters = text.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn correction(category: &str, label: &str, original: &str, replacement: &str) -> Correction {
        Correction {
            id: String::from("c-1"),
            attempt_id: String::from("a-1"),
            category: category.to_owned(),
            severity: String::from("error"),
            label: label.to_owned(),
            original: original.to_owned(),
            replacement: replacement.to_owned(),
            replacement_translation: None,
            start: None,
            end: None,
            explanation: String::new(),
            speak_text: None,
            exam_status: None,
            formal_alternatives: Vec::new(),
            sort_order: 0,
            created_at: String::from("2026-11-22T00:00:00Z"),
        }
    }

    #[test]
    fn keeps_a_category_word_that_belongs_to_the_phrase() {
        let filler = correction(
            "filler",
            "Filler before the first point",
            "Bon, euh,",
            "Bon,",
        );
        assert_eq!(correction_title(&filler), "Filler before the first point");
    }

    #[test]
    fn drops_tagged_and_stacked_prefixes() {
        let tagged = correction("grammar", "Grammar: past tense", "est-il", "était-il");
        assert_eq!(correction_title(&tagged), "Past tense");
        let stacked = correction(
            "register",
            "Error — Register · casual greeting",
            "Allo",
            "Bonjour",
        );
        assert_eq!(correction_title(&stacked), "Casual greeting");
    }

    #[test]
    fn replaces_labels_that_say_nothing() {
        assert_eq!(
            correction_title(&correction("register", "Inappropriate", "a", "b")),
            "Better fit for this context"
        );
        assert_eq!(
            correction_title(&correction("grammar", "Grammar:", "a", "b")),
            "Grammar fix"
        );
        assert_eq!(
            correction_title(&correction("style", "vocabulary", "a", "b")),
            "Stronger word choice"
        );
    }

    #[test]
    fn names_deletions_and_insertions_by_their_action() {
        assert_eq!(
            correction_title(&correction("filler", "Filler", "euh", "")),
            "Omit this word"
        );
        assert_eq!(
            correction_title(&correction("filler", "Filler", "tu vois", "")),
            "Omit this phrase"
        );
        assert_eq!(
            correction_title(&correction("grammar", "Missing ne", "", "ne")),
            "Add the missing phrase"
        );
    }
}
