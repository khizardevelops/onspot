// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the notebook shows (`filter` in FeedbackPanel.svelte): every
//! correction, those of one severity, or those of one type; and how many of
//! each the take has, for the counts beside each choice.

use onspot_app::practice::CorrectionView;

/// How serious a correction is (`CorrectionSeverity`): it picks the note's
/// stock and its segment in the severity filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Suggestion,
}

impl Severity {
    /// The correction's severity, from the word the core stores; `None` for
    /// a word the app does not know.
    pub fn of(correction: &CorrectionView) -> Option<Self> {
        match correction.correction.severity.as_str() {
            "error" => Some(Self::Error),
            "warning" => Some(Self::Warning),
            "suggestion" => Some(Self::Suggestion),
            _ => None,
        }
    }

    /// What a screen reader hears before the note's title (`SEVERITY_LABEL`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Error => "Error",
            Self::Warning => "Warning",
            Self::Suggestion => "Suggestion",
        }
    }
}

/// The kind of correction (`CATEGORIES`), the by-type menu's choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Grammar,
    Register,
    Filler,
    Style,
}

impl Category {
    /// Every type, in the menu's order.
    pub const ALL: [Self; 4] = [Self::Grammar, Self::Register, Self::Filler, Self::Style];

    /// The word the core stores for this type.
    fn word(self) -> &'static str {
        match self {
            Self::Grammar => "grammar",
            Self::Register => "register",
            Self::Filler => "filler",
            Self::Style => "style",
        }
    }

    /// The type's name on a note's tag and in the menu (`CATEGORY_LABEL`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Grammar => "Grammar",
            Self::Register => "Register",
            Self::Filler => "Fillers",
            Self::Style => "Style",
        }
    }

    fn is_of(self, correction: &CorrectionView) -> bool {
        correction.correction.category == self.word()
    }
}

/// The tag a correction's type prints: its name, or the stored word itself
/// for a type the app does not know (`CATEGORY_LABEL[c] ?? c`).
pub fn category_tag(correction: &CorrectionView) -> &str {
    let stored = correction.correction.category.as_str();
    Category::ALL
        .into_iter()
        .find(|category| category.word() == stored)
        .map_or(stored, |category| category.label())
}

/// What the notebook shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Severity(Severity),
    Category(Category),
}

impl Filter {
    /// The severity filter's segments, in order (`SEVERITY_FILTERS`).
    pub const TRACK: [Self; 4] = [
        Self::All,
        Self::Severity(Severity::Error),
        Self::Severity(Severity::Warning),
        Self::Severity(Severity::Suggestion),
    ];

    /// What the header says is showing (`FILTER_LABEL`).
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All feedback",
            Self::Severity(Severity::Error) => "Errors",
            Self::Severity(Severity::Warning) => "Warnings",
            Self::Severity(Severity::Suggestion) => "Suggestions",
            Self::Category(category) => category.label(),
        }
    }

    /// Whether the notebook shows `correction` under this filter.
    pub fn shows(self, correction: &CorrectionView) -> bool {
        match self {
            Self::All => true,
            Self::Severity(severity) => Severity::of(correction) == Some(severity),
            Self::Category(category) => category.is_of(correction),
        }
    }
}

/// How many corrections each choice would show (`counts`, `categoryCounts`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub all: usize,
    pub errors: usize,
    pub warnings: usize,
    pub suggestions: usize,
    /// By type, in `Category::ALL`'s order.
    pub categories: [usize; 4],
}

impl Counts {
    /// Counts a take's corrections.
    pub fn of(corrections: &[CorrectionView]) -> Self {
        let count = |filter: Filter| corrections.iter().filter(|item| filter.shows(item)).count();
        Self {
            all: corrections.len(),
            errors: count(Filter::Severity(Severity::Error)),
            warnings: count(Filter::Severity(Severity::Warning)),
            suggestions: count(Filter::Severity(Severity::Suggestion)),
            categories: Category::ALL.map(|category| count(Filter::Category(category))),
        }
    }

    /// How many corrections `filter` shows.
    pub fn of_filter(&self, filter: Filter) -> usize {
        match filter {
            Filter::All => self.all,
            Filter::Severity(Severity::Error) => self.errors,
            Filter::Severity(Severity::Warning) => self.warnings,
            Filter::Severity(Severity::Suggestion) => self.suggestions,
            Filter::Category(category) => {
                let place = Category::ALL
                    .iter()
                    .position(|candidate| *candidate == category)
                    .unwrap_or_default();
                self.categories[place]
            }
        }
    }
}

/// The take's corrections that `filter` shows, in the notebook's order
/// (their `sortOrder`).
pub fn showing(corrections: &[CorrectionView], filter: Filter) -> Vec<&CorrectionView> {
    let mut shown: Vec<&CorrectionView> = corrections
        .iter()
        .filter(|correction| filter.shows(correction))
        .collect();
    shown.sort_by_key(|correction| correction.correction.sort_order);
    shown
}

#[cfg(test)]
mod tests {
    use onspot_app::practice::CorrectionView;
    use onspot_domain::Correction;

    use super::*;

    fn correction(id: &str, severity: &str, category: &str, sort_order: i64) -> CorrectionView {
        CorrectionView {
            correction: Correction {
                id: id.into(),
                attempt_id: "take".into(),
                category: category.into(),
                severity: severity.into(),
                label: String::new(),
                original: "a".into(),
                replacement: "b".into(),
                replacement_translation: None,
                start: None,
                end: None,
                explanation: String::new(),
                speak_text: None,
                exam_status: None,
                formal_alternatives: Vec::new(),
                sort_order,
                created_at: String::new(),
            },
            title: id.into(),
        }
    }

    #[test]
    fn each_choice_counts_and_shows_its_own_corrections_in_order() {
        let take = [
            correction("late", "error", "grammar", 2),
            correction("early", "warning", "register", 1),
            correction("tip", "suggestion", "grammar", 3),
        ];
        let counts = Counts::of(&take);
        assert_eq!((counts.all, counts.errors, counts.warnings), (3, 1, 1));
        assert_eq!(counts.of_filter(Filter::Category(Category::Grammar)), 2);
        assert_eq!(counts.of_filter(Filter::Category(Category::Style)), 0);

        let ids = |filter| -> Vec<String> {
            showing(&take, filter)
                .iter()
                .map(|item| item.correction.id.clone())
                .collect()
        };
        assert_eq!(ids(Filter::All), ["early", "late", "tip"]);
        assert_eq!(ids(Filter::Category(Category::Grammar)), ["late", "tip"]);
        assert!(ids(Filter::Severity(Severity::Warning)) == ["early"]);
    }

    #[test]
    fn an_unknown_type_prints_its_own_word() {
        assert_eq!(
            category_tag(&correction("x", "error", "filler", 0)),
            "Fillers"
        );
        assert_eq!(category_tag(&correction("x", "error", "tone", 0)), "tone");
        assert_eq!(Severity::of(&correction("x", "fatal", "style", 0)), None);
    }
}
