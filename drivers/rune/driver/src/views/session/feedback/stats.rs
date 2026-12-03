// SPDX-License-Identifier: AGPL-3.0-or-later

//! The session's figures (`.stats-sheet` in FeedbackPanel.svelte): a slip of
//! the toolbar's card stock that slides up over the foot of the notes when
//! asked for, one ruled line of figures, label over figure, like the totals
//! at the foot of a page. Pinned, it is part of the panel under the notes
//! and stays open.

use onspot_app::PracticeSnapshot;
use rune::{Color, Curve, Easing, El, TextStyle, col, el, row, text};

use super::filter::Severity;
use super::inks::NotebookInks;
use super::{BORDER_WIDTH, CONTENT_START};
use crate::app::State;
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::lucide;
use crate::theme::Theme;
use crate::views::format;

/// `padding: 0.75rem 0.875rem 1rem var(--content-start)`; a slip that can be
/// swiped down shows its grip, 1rem from the top.
const PADDING_TOP: f32 = 12.0;
const GRIPPED_PADDING_TOP: f32 = 16.0;
const PADDING_RIGHT: f32 = 14.0;
const PADDING_BOTTOM: f32 = 16.0;
/// `--radius`, on the top corners only while it floats.
const RADIUS: f32 = 8.0;
/// The grip: 36 x 4, 6px down, 35% pencil.
const GRIP_WIDTH: f32 = 36.0;
const GRIP_HEIGHT: f32 = 4.0;
const GRIP_TOP: f32 = 6.0;
const GRIP_INK: f32 = 0.35;

/// `.stats-header`: the title and its two keys, 8px over the figures.
const HEADER_GAP_BELOW: f32 = 8.0;
const TITLE: TextStyle = TextStyle::new(13.0, 500.0).lh(20.0);
const KEY_SIZE: f32 = 28.0;
const TOUCH_KEY_SIZE: f32 = 36.0;
const KEY_ICON_SIZE: f32 = 16.0;
const KEYS_GAP: f32 = 2.0;

/// `.stats-figure`: 12px in from each hairline; label 12/16, figure 16/24
/// tabular mono 500, 2px under it.
const FIGURE_INSET: f32 = 12.0;
const LABEL: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);
const FIGURE: TextStyle = TextStyle::new(16.0, 500.0)
    .family(rune::Family::Mono)
    .lh(24.0)
    .features("'tnum' 1");
const FIGURE_GAP: f32 = 2.0;

/// How far the closed slip sits below the panel's foot: its tallest
/// (gripped, touch-sized keys), so it is out of sight however it is drawn.
const HIDDEN_DROP: f32 = 1.0
    + GRIPPED_PADDING_TOP
    + TOUCH_KEY_SIZE
    + HEADER_GAP_BELOW
    + 16.0
    + FIGURE_GAP
    + 24.0
    + PADDING_BOTTOM;

/// `--motion-sheet`: arriving decelerates into place (`--motion-ease-out`),
/// leaving accelerates away (`--motion-ease-in`).
const ARRIVE: Curve = Curve::tween(0.2, Easing::cubic(0.2, 0.0, 0.0, 1.0));
const LEAVE: Curve = Curve::tween(0.2, Easing::cubic(0.3, 0.0, 1.0, 1.0));

/// Room under the last note so it scrolls out from under the open slip (`.stats-room`).
pub const ROOM_UNDER_NOTES: f32 = 128.0;

/// The session's four figures (`STATS`).
struct Figures {
    takes: usize,
    words: i64,
    seconds: f64,
    errors: usize,
}

impl Figures {
    fn of(practice: &PracticeSnapshot) -> Self {
        let takes = &practice.attempts;
        Self {
            takes: takes.len(),
            words: takes.iter().map(|take| take.attempt.word_count).sum(),
            seconds: takes.iter().map(|take| take.attempt.duration_sec).sum(),
            errors: takes
                .iter()
                .flat_map(|take| &take.corrections)
                .filter(|correction| Severity::of(correction) == Some(Severity::Error))
                .count(),
        }
    }
}

/// How the slip sits.
pub struct StatsPlace {
    pub open: bool,
    pub pinned: bool,
    /// A phone's window, where it is swiped down and its keys are touch-sized.
    pub touch: bool,
}

/// The stats slip; `None` once pinned and closed, when it takes no room.
pub fn view(
    theme: &Theme,
    inks: &NotebookInks,
    practice: &PracticeSnapshot,
    place: &StatsPlace,
) -> Option<El> {
    if place.pinned && !place.open {
        return None;
    }
    let palette = &theme.palette;
    let shows_grip = place.touch && !place.pinned;

    let mut slip = col()
        .key("session-stats")
        .w_full()
        .pt(BORDER_WIDTH
            + if shows_grip {
                GRIPPED_PADDING_TOP
            } else {
                PADDING_TOP
            })
        .pr(PADDING_RIGHT)
        .pb(PADDING_BOTTOM)
        .pl(CONTENT_START)
        .fill(inks.pinned_paper)
        .border_sides([BORDER_WIDTH, 0.0, 0.0, 0.0], inks.hairline)
        .role("region")
        .label("Session stats")
        .child(header(theme, place))
        .child(figures(theme, inks, &Figures::of(practice)));

    if !place.pinned {
        // Floating over the notes: it slides up from below the panel's foot.
        let drop = if place.open { 0.0 } else { HIDDEN_DROP };
        slip = slip
            .pin(Some(0.0), None, Some(0.0), Some(0.0))
            .corners([RADIUS, RADIUS, 0.0, 0.0])
            .box_shadow(inks.stats_shadow)
            .offset(0.0, drop)
            .offset_motion(if place.open { ARRIVE } else { LEAVE });
    }
    if shows_grip {
        slip = slip.child(grip(palette.muted_foreground));
    }
    Some(slip)
}

/// The slip's grip, where touch screens swipe it down.
fn grip(ink: Color) -> El {
    row()
        .key("stats-grip")
        .pin(Some(0.0), Some(BORDER_WIDTH + GRIP_TOP), Some(0.0), None)
        .justify_center()
        .child(
            el().key("grip")
                .w(GRIP_WIDTH)
                .h(GRIP_HEIGHT)
                .radius(GRIP_HEIGHT / 2.0 + 1.0)
                .fill(ink.alpha(ink.a * GRIP_INK)),
        )
}

/// "Session stats", named like every section outside the attempt card,
/// with its pin and the key that puts it away.
fn header(theme: &Theme, place: &StatsPlace) -> El {
    let palette = &theme.palette;
    let key_size = if place.touch {
        TOUCH_KEY_SIZE
    } else {
        KEY_SIZE
    };

    // One pin, in the accent while pressed (Svelte fills it in).
    let (pin_ink, pin_name, pin_help) = if place.pinned {
        (palette.primary, "Unpin session stats", "Unpin stats")
    } else {
        (
            palette.muted_foreground,
            "Keep session stats open",
            "Keep stats open",
        )
    };
    let pin = Key::new(KeyVariant::Text)
        .icon(&lucide::PIN)
        .icon_size(KEY_ICON_SIZE)
        .size(key_size, key_size)
        .ink(pin_ink)
        .on(place.pinned)
        .accessible_name(pin_name)
        .help(pin_help)
        .build(theme, |state: &mut State| {
            let ui = &mut state.session.feedback;
            ui.stats_pinned = !ui.stats_pinned;
            if ui.stats_pinned {
                ui.stats_open = true;
            }
        })
        .key("pin-key");
    let hide = Key::new(KeyVariant::Text)
        .icon(&lucide::CHEVRON_DOWN)
        .icon_size(KEY_ICON_SIZE)
        .size(key_size, key_size)
        .ink(palette.muted_foreground)
        .accessible_name("Hide session stats")
        .build(theme, |state: &mut State| {
            state.session.feedback.stats_open = false;
        })
        .key("hide-key");

    row()
        .key("stats-header")
        .w_full()
        .center_y()
        .mb(HEADER_GAP_BELOW)
        .child(
            text("Session stats")
                .key("stats-title")
                .font(TITLE)
                .color(palette.muted_foreground)
                .grow(1.0),
        )
        .child(
            row()
                .key("stats-keys")
                .center_y()
                .gap(KEYS_GAP)
                .child(pin)
                .child(hide),
        )
}

/// Four figures in one row, label over figure, parted by hairlines.
fn figures(theme: &Theme, inks: &NotebookInks, figures: &Figures) -> El {
    let palette = &theme.palette;
    let error_ink = if figures.errors > 0 {
        palette.error
    } else {
        palette.foreground
    };
    let cells = [
        ("Takes", thousands(figures.takes as i64), palette.foreground),
        ("Words", thousands(figures.words), palette.foreground),
        ("Time", format::clock(figures.seconds), palette.foreground),
        ("Errors", thousands(figures.errors as i64), error_ink),
    ];

    let mut line = row().key("stats-figures").w_full();
    for (index, (label, figure, ink)) in cells.into_iter().enumerate() {
        let mut cell = col()
            .key(format!("figure-{label}"))
            .grow(1.0)
            .w(0.0)
            .gap(FIGURE_GAP)
            .pr(FIGURE_INSET)
            .child(
                text(label)
                    .key("label")
                    .font(LABEL)
                    .color(palette.muted_foreground),
            )
            .child(text(figure).key("figure").font(FIGURE).color(ink));
        if index > 0 {
            cell = cell
                .pl(BORDER_WIDTH + FIGURE_INSET)
                .border_sides([0.0, 0.0, 0.0, BORDER_WIDTH], inks.hairline);
        }
        line = line.child(cell);
    }
    line
}

/// A count with thousands separators, as `toLocaleString('en')` writes it.
fn thousands(count: i64) -> String {
    let digits = count.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        let left = digits.len() - index;
        if index > 0 && left.is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    if count < 0 {
        grouped.insert(0, '-');
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::thousands;

    #[test]
    fn counts_are_grouped_in_threes() {
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(1234), "1,234");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }
}
