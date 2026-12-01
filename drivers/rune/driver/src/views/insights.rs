// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Insights screen: totals across every session, and the mistakes a
//! learner repeats (`insights.build`).

use onspot_app::{InsightsData, Pattern};
use rune::{El, col, row, text};

use super::parts::{caption, empty_state, page, red_pen, section, sheet, value};
use super::{failure, format};
use crate::app::{Loaded, State};
use crate::theme::{Theme, space};

/// The category the core gives grammar patterns.
const GRAMMAR: &str = "grammar";

/// The figure on a totals tile.
fn figure_style(theme: &Theme) -> rune::TextStyle {
    rune::TextStyle {
        size: 24.0,
        ..theme.kit.ty.ui_medium
    }
    .lh(30.0)
}

pub fn view(state: &State, theme: &Theme) -> El {
    let body = match &state.insights {
        Loaded::Loading => vec![caption(theme, "loading", "Reading your sessions…")],
        Loaded::Failed(error) => vec![failure::inline(theme, "insights-failed", error)],
        Loaded::Ready(insights) if insights.totals.attempts == 0 => vec![empty_state(
            theme,
            "insights-empty",
            "No patterns yet",
            "Answer a prompt in practice; its corrections collect here, grouped by what went wrong.",
        )],
        Loaded::Ready(insights) => std::iter::once(totals(theme, insights))
            .chain(patterns(theme, insights))
            .collect(),
    };
    page(theme, "insights", "Insights", body)
}

fn totals(theme: &Theme, insights: &InsightsData) -> El {
    let totals = &insights.totals;
    let tiles = [
        ("sessions", "Sessions", totals.sessions.to_string()),
        ("takes", "Takes", totals.attempts.to_string()),
        ("words", "Words spoken", totals.words.to_string()),
        (
            "speaking",
            "Speaking time",
            format::duration(totals.speaking_seconds),
        ),
        (
            "corrections",
            "Corrections",
            (totals.errors + totals.warnings + totals.suggestions).to_string(),
        ),
    ];

    row().key("totals").w_full().gap(12.0).children(
        tiles
            .into_iter()
            .map(|(key, label, figure)| tile(theme, key, label, &figure)),
    )
}

fn tile(theme: &Theme, key: &str, label: &str, figure: &str) -> El {
    sheet(theme, key)
        .grow(1.0)
        .min_w(0.0)
        .py(space::SHEET_PADDING)
        .gap(2.0)
        .child(
            text(figure)
                .key("figure")
                .font(figure_style(theme))
                .color(theme.desk.ink),
        )
        .child(caption(theme, "label", label))
}

fn patterns(theme: &Theme, insights: &InsightsData) -> Vec<El> {
    if insights.patterns.is_empty() {
        return vec![empty_state(
            theme,
            "patterns-empty",
            "No patterns yet",
            "Corrections from your takes collect here, grouped by what went wrong.",
        )];
    }
    let (grammar, habits): (Vec<&Pattern>, Vec<&Pattern>) = insights
        .patterns
        .iter()
        .partition(|pattern| pattern.category == GRAMMAR);

    vec![
        pattern_group(
            theme,
            "habits",
            "Register and fillers",
            "No register or filler habits yet",
            &habits,
        ),
        pattern_group(
            theme,
            "grammar",
            "Grammar",
            "No grammar patterns yet",
            &grammar,
        ),
    ]
}

/// One group of patterns, most frequent first (the core's order).
fn pattern_group(
    theme: &Theme,
    key: &str,
    title: &str,
    none_yet: &str,
    patterns: &[&Pattern],
) -> El {
    let rows = if patterns.is_empty() {
        vec![caption(theme, "none-yet", none_yet).py(14.0)]
    } else {
        patterns
            .iter()
            .map(|pattern| pattern_row(theme, pattern))
            .collect()
    };
    section(theme, key, title, None, rows)
}

fn pattern_row(theme: &Theme, pattern: &Pattern) -> El {
    let label = text(pattern.label.as_str())
        .key("label")
        .max_lines(1)
        .font(theme.kit.ty.ui_medium)
        .color(theme.desk.ink)
        .grow(1.0)
        .min_w(0.0);
    let heading = row()
        .key("heading")
        .w_full()
        .gap(10.0)
        .center_y()
        .child(
            text(format!("{}×", pattern.count))
                .key("count")
                .font(theme.kit.ty.ui_medium)
                .color(theme.desk.muted),
        )
        .child(label)
        .children(habit_name(&pattern.category).map(|name| value(theme, "category", name)));

    // The latest time it was corrected.
    let latest = pattern.occurrences.first().map(|occurrence| {
        let correction = &occurrence.correction;
        red_pen(
            theme,
            "latest",
            &correction.original,
            &correction.replacement,
            theme.kit.ty.text_small,
        )
    });

    col()
        .key(format!("pattern-{}", pattern.key))
        .label(format!("{}, {} times", pattern.label, pattern.count))
        .w_full()
        .py(10.0)
        .gap(4.0)
        .child(heading)
        .children(latest)
}

/// The category the Svelte driver names beside a habit; grammar shows none.
fn habit_name(category: &str) -> Option<&str> {
    match category {
        GRAMMAR => None,
        "register" => Some("Register"),
        "filler" => Some("Filler"),
        other => Some(other),
    }
}
