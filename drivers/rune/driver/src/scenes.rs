// SPDX-License-Identifier: AGPL-3.0-or-later

//! Named states for headless snapshots (`--snap out.png --scene history`).
//!
//! A headless run boots the core over an in-memory database (fresh defaults,
//! no history), so every scene starts the same on every machine; scenes that
//! need data put fixture data in the state.

use onspot_app::insights::InsightsTotals;
use onspot_app::{InsightsData, Pattern};

use crate::app::{Loaded, Screen, State};
use crate::core_host::{CoreError, HistoryEntry, OfflineBadge};

/// A named change to the booted state.
pub type Scene = (&'static str, fn(&mut State));

/// Every scene, by name.
pub const SCENES: &[Scene] = &[
    ("settings", settings),
    ("settings-picker-open", settings_picker_open),
    ("settings-notice", settings_notice),
    ("history", history),
    ("history-empty", history_empty),
    ("insights", insights),
    ("insights-empty", insights_empty),
    ("about", about),
    ("boot-failed", boot_failed),
];

fn settings(state: &mut State) {
    state.screen = Screen::Settings;
    // The readiness answer arrives a frame after boot; a snapshot shows it settled.
    state.offline_badge = Some(OfflineBadge::Complete);
}

fn settings_picker_open(state: &mut State) {
    settings(state);
    state.open_picker = Some("pick-study-language");
}

fn settings_notice(state: &mut State) {
    settings(state);
    state.notice = Some(CoreError::new(
        "storage.failed",
        "fixture: the disk is full",
    ));
}

fn history(state: &mut State) {
    state.screen = Screen::History;
    state.history = Loaded::Ready(fixture_history());
}

fn history_empty(state: &mut State) {
    state.screen = Screen::History;
    state.history = Loaded::Ready(Vec::new());
}

fn insights(state: &mut State) {
    state.screen = Screen::Insights;
    state.insights = Loaded::Ready(fixture_insights());
}

fn insights_empty(state: &mut State) {
    state.screen = Screen::Insights;
    state.insights = Loaded::Ready(InsightsData {
        totals: totals(0, 0, 0, 0.0),
        patterns: Vec::new(),
    });
}

fn about(state: &mut State) {
    state.screen = Screen::About;
}

fn boot_failed(state: &mut State) {
    *state = State::failed(CoreError::new(
        "storage.migration_failed",
        "fixture: schema 99 is newer than this build",
    ));
}

fn fixture_history() -> Vec<HistoryEntry> {
    let entry = |id: &str,
                 title: &str,
                 mode: &str,
                 day: &str,
                 takes: usize,
                 seconds: f64,
                 first: Option<&str>| {
        HistoryEntry {
            id: id.to_owned(),
            title: title.to_owned(),
            mode: mode.to_owned(),
            started_at: format!("{day}T09:00:00Z"),
            target_language: Some(String::from("fr")),
            take_count: takes,
            speaking_seconds: seconds,
            first_transcript: first.map(str::to_owned),
        }
    };
    vec![
        entry(
            "s3",
            "Un week-end à la montagne",
            "exam",
            "2026-11-30",
            3,
            164.0,
            Some(
                "Le week-end dernier, je suis allé à la montagne avec mes amis. Nous avons marché pendant des heures et le paysage était magnifique, même s'il faisait très froid le matin.",
            ),
        ),
        entry(
            "s2",
            "Mon plat préféré",
            "casual",
            "2026-11-28",
            1,
            48.0,
            Some("Mon plat préféré, c'est la ratatouille de ma grand-mère."),
        ),
        entry("s1", "Free talk", "freeflow", "2026-11-25", 2, 95.0, None),
    ]
}

fn fixture_insights() -> InsightsData {
    let pattern =
        |key: &str, label: &str, category: &str, severity: &str, count: u64, sessions: &[&str]| {
            Pattern {
                key: key.to_owned(),
                label: label.to_owned(),
                category: category.to_owned(),
                severity: severity.to_owned(),
                count,
                session_ids: sessions.iter().map(|id| (*id).to_owned()).collect(),
                occurrences: Vec::new(),
            }
        };
    InsightsData {
        totals: totals(3, 6, 412, 307.0),
        patterns: vec![
            pattern(
                "grammar|agreement",
                "Past participle agreement with être",
                "grammar",
                "error",
                4,
                &["s1", "s3"],
            ),
            pattern(
                "filler|euh",
                "Filler “euh” between clauses",
                "filler",
                "warning",
                3,
                &["s1", "s2"],
            ),
            pattern(
                "grammar|subjunctive",
                "Subjunctive after “il faut que”",
                "grammar",
                "suggestion",
                2,
                &["s3"],
            ),
        ],
    }
}

fn totals(sessions: u64, attempts: u64, words: i64, speaking_seconds: f64) -> InsightsTotals {
    InsightsTotals {
        sessions,
        attempts,
        words,
        speaking_seconds,
        errors: if attempts > 0 { 5 } else { 0 },
        warnings: if attempts > 0 { 3 } else { 0 },
        suggestions: if attempts > 0 { 4 } else { 0 },
    }
}
