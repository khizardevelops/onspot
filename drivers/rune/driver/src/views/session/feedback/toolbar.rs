// SPDX-License-Identifier: AGPL-3.0-or-later

//! The notebook's pinned sheet (`.feedback-paper` in FeedbackPanel.svelte):
//! plain card stock over the notes with one toolbar on it. On the left, what
//! is showing, which opens the filter by type; on the right, the severity
//! filter (an icon and a count per severity) and the panel's two keys,
//! session stats and close, all one height on one centre line. Phones give
//! the severity filter a second row.

use rune::{Color, El, Icon, TextStyle, el, icon, row, text};

use super::filter::{Counts, Filter, Severity};
use super::inks::NotebookInks;
use super::{BORDER_WIDTH, CONTENT_START, MARGIN_AT, MARGIN_WIDTH, Placement};
use crate::app::State;
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::lucide;
use crate::theme::Theme;

/// Every control in the toolbar is this tall (`--toolbar-height`); under a
/// finger, the app's 36px touch floor.
const TOOLBAR_HEIGHT: f32 = 32.0;
const TOUCH_TOOLBAR_HEIGHT: f32 = 36.0;
/// `padding: 0.5rem 0.625rem 0.5rem var(--content-start)`; a sheet's grip
/// takes the top up to 1rem.
const PADDING_Y: f32 = 8.0;
const SHEET_PADDING_TOP: f32 = 16.0;
const PADDING_RIGHT: f32 = 10.0;
/// The space between the toolbar's parts, and between its two rows on a phone.
const GAP: f32 = 5.0;
const PHONE_ROW_GAP: f32 = 6.0;

/// The sheet's grip (`.sheet-grip`): 36 x 4, 6px from the top, 45% pencil.
const GRIP_WIDTH: f32 = 36.0;
const GRIP_HEIGHT: f32 = 4.0;
const GRIP_TOP: f32 = 6.0;
const GRIP_INK: f32 = 0.45;

/// The filter's name (`.filter-name`): 14px, 500, its chevron 14 at 60%.
const FILTER_NAME: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);
const FILTER_NAME_GAP: f32 = 4.0;
const FILTER_NAME_MARGIN: f32 = 4.0;
const FILTER_ICON_SIZE: f32 = 16.0;
const FILTER_CHEVRON_SIZE: f32 = 14.0;
const FILTER_CHEVRON_OPACITY: f32 = 0.6;
/// A narrow desktop panel shows the filter's icon in place of its name: the
/// whole toolbar with "All feedback" measured 343.4px.
const NAME_NEEDS_WIDTH: f32 = 344.0;

/// The severity filter (ui/Tabs): a well 3px deep, segments 34 wide and 2
/// apart, each an icon and its count.
const TRACK_PADDING: f32 = 3.0;
const TRACK_GAP: f32 = 2.0;
const TRACK_RADIUS: f32 = 6.0;
const SEGMENT_WIDTH: f32 = 34.0;
const SEGMENT_RADIUS: f32 = 4.0;
const SEGMENT_ICON_SIZE: f32 = 14.0;
const SEGMENT_GAP: f32 = 4.0;
/// `.filter-count`: 12px tabular mono, 500, at least 0.6em wide.
const COUNT: TextStyle = TextStyle::new(12.0, 500.0)
    .family(rune::Family::Mono)
    .lh(12.0)
    .features("'tnum' 1");
const COUNT_MIN_WIDTH: f32 = 12.0 * 0.6;

/// `.toolbar-divider`: 1 x 20 in 30% pencil.
const DIVIDER_HEIGHT: f32 = 20.0;
const DIVIDER_INK: f32 = 0.3;
/// The panel's own keys, 2 apart, their icons 16.
const ACTIONS_GAP: f32 = 2.0;
const ACTION_ICON_SIZE: f32 = 16.0;

/// How the toolbar is laid out for this panel.
pub struct ToolbarLayout {
    pub placement: Placement,
    /// The panel's width, which decides whether the filter's name fits.
    pub width: f32,
    /// A phone's window: two rows, touch-sized controls.
    pub phone: bool,
}

impl ToolbarLayout {
    fn control_height(&self) -> f32 {
        if self.phone {
            TOUCH_TOOLBAR_HEIGHT
        } else {
            TOOLBAR_HEIGHT
        }
    }

    /// The name gives way to its icon in a narrow desktop panel (`@container (width < 344px)`).
    fn names_the_filter(&self) -> bool {
        self.phone || self.width >= NAME_NEEDS_WIDTH
    }

    fn padding_top(&self) -> f32 {
        match self.placement {
            Placement::Sidebar => PADDING_Y,
            Placement::Below | Placement::Sheet => SHEET_PADDING_TOP,
        }
    }

    /// Where the filter's name ends, from the sheet's top: the menu opens under it.
    pub fn trigger_foot(&self) -> f32 {
        self.padding_top() + self.control_height()
    }
}

/// What the toolbar shows.
pub struct ToolbarState {
    pub filter: Filter,
    /// `None` before the session's first take: nothing to filter yet.
    pub counts: Option<Counts>,
    pub stats_open: bool,
}

/// The pinned sheet with its toolbar.
pub fn view(
    theme: &Theme,
    inks: &NotebookInks,
    layout: &ToolbarLayout,
    shows: &ToolbarState,
) -> El {
    let has_take = shows.counts.is_some();
    let height = layout.control_height();

    let name = filter_name(theme, layout, shows.filter, height);
    let track = shows
        .counts
        .map(|counts| severity_track(theme, layout, shows.filter, counts, height));
    let keys = actions(theme, layout, has_take, shows.stats_open, height);

    let mut sheet = row()
        .key("feedback-paper")
        .w_full()
        .center_y()
        .gap(GAP)
        .pt(layout.padding_top())
        .pb(PADDING_Y + BORDER_WIDTH)
        .pl(CONTENT_START)
        .pr(PADDING_RIGHT)
        .fill(inks.pinned_paper)
        .border_sides([0.0, 0.0, BORDER_WIDTH, 0.0], inks.hairline);
    // It casts its shadow over the notes, which scroll under it.
    for shadow in &inks.pinned_shadow {
        sheet = sheet.box_shadow(*shadow);
    }

    // The red margin line runs on across the sheet (`.feedback-paper::before`).
    sheet = sheet.child(
        el().key("margin-line")
            .pin(Some(MARGIN_AT), Some(0.0), None, Some(0.0))
            .w(MARGIN_WIDTH)
            .fill(inks.margin_red),
    );
    if layout.placement != Placement::Sidebar {
        sheet = sheet.child(grip(theme));
    }

    if layout.phone {
        // Two rows: the name and the keys, then the severity filter across.
        let top_row = row()
            .key("toolbar-top")
            .w_full()
            .center_y()
            .gap(GAP)
            .child(name)
            .child(keys);
        let rows = rune::col()
            .key("toolbar-rows")
            .w_full()
            .gap(PHONE_ROW_GAP)
            .child(top_row)
            .children(track);
        return sheet.child(rows);
    }

    sheet = sheet.child(name);
    if let Some(track) = track {
        sheet = sheet.child(track).child(divider(theme));
    }
    sheet.child(keys)
}

/// The grip a sheet is swiped down by, drawn like the stats slip's.
fn grip(theme: &Theme) -> El {
    let ink = theme.palette.muted_foreground;
    row()
        .key("sheet-grip")
        .pin(Some(0.0), Some(GRIP_TOP), Some(0.0), None)
        .justify_center()
        .child(
            el().key("grip")
                .w(GRIP_WIDTH)
                .h(GRIP_HEIGHT)
                .radius(GRIP_HEIGHT / 2.0 + 1.0)
                .fill(ink.alpha(ink.a * GRIP_INK)),
        )
}

/// What is showing; pressed, it opens the filter by type. It takes the
/// toolbar's spare room, so the rest sits on the right.
fn filter_name(theme: &Theme, layout: &ToolbarLayout, filter: Filter, height: f32) -> El {
    let palette = &theme.palette;
    let mut button = row()
        .key("filter-name")
        .h(height)
        .center_y()
        .gap(FILTER_NAME_GAP)
        .mr(FILTER_NAME_MARGIN)
        .min_w(0.0);

    if layout.names_the_filter() {
        button = button.child(
            text(filter.label())
                .key(format!("filter-label-{}", filter.label()))
                .font(FILTER_NAME)
                .color(palette.foreground)
                .truncate()
                .min_w(0.0),
        );
    } else {
        button = button.child(
            icon(&lucide::LIST_FILTER, FILTER_ICON_SIZE)
                .key("filter-icon")
                .color(palette.muted_foreground),
        );
    }
    button = button
        .child(
            icon(&lucide::CHEVRON_DOWN, FILTER_CHEVRON_SIZE)
                .key("filter-chevron")
                .color(palette.foreground)
                .opacity(FILTER_CHEVRON_OPACITY),
        )
        .role("button")
        .label(format!("Showing {}. Filter by type", filter.label()))
        .on_press(|state: &mut State| {
            let ui = &mut state.session.feedback;
            ui.menu_open = !ui.menu_open;
        });

    row()
        .key("filter-menu")
        .grow(1.0)
        .min_w(0.0)
        .center_y()
        .child(button)
}

/// One severity filter segment's icon (`SEVERITY_FILTERS`).
fn segment_icon(filter: Filter) -> &'static Icon {
    match filter {
        Filter::Severity(Severity::Error) => &lucide::CIRCLE_X,
        Filter::Severity(Severity::Warning) => &lucide::TRIANGLE_ALERT,
        Filter::Severity(Severity::Suggestion) => &lucide::LIGHTBULB,
        Filter::All | Filter::Category(_) => &lucide::LIST,
    }
}

/// The severity filter: segments of one width in a shallow well, each an
/// icon with its count. The chosen one is a raised key in its severity's
/// ink; an empty one is quieter. A filter by type leaves none chosen.
fn severity_track(
    theme: &Theme,
    layout: &ToolbarLayout,
    chosen: Filter,
    counts: Counts,
    height: f32,
) -> El {
    let palette = &theme.palette;
    let mut track = row()
        .key("filter-track")
        .h(height)
        .padding(TRACK_PADDING)
        .gap(TRACK_GAP)
        .radius(TRACK_RADIUS)
        .fill(palette.well);
    if layout.phone {
        track = track.w_full();
    }
    for shadow in &theme.relief.inset_2 {
        track = track.box_shadow(*shadow);
    }

    let segments = Filter::TRACK.into_iter().map(|filter| {
        segment(
            theme,
            layout,
            filter,
            chosen == filter,
            counts.of_filter(filter),
        )
    });
    track.children(segments)
}

fn segment(
    theme: &Theme,
    layout: &ToolbarLayout,
    filter: Filter,
    chosen: bool,
    count: usize,
) -> El {
    let palette = &theme.palette;
    let ink = match (chosen, filter, count) {
        (true, Filter::Severity(Severity::Error), _) => palette.error,
        (true, Filter::Severity(Severity::Warning), _) => palette.warn,
        (true, Filter::Severity(Severity::Suggestion), _) => palette.good,
        (true, _, _) => palette.foreground,
        (false, _, 0) => palette.faint,
        (false, _, _) => palette.muted_foreground,
    };
    let hovered_ink = ink_hover(theme, ink);

    let face = row()
        .key("segment-face")
        .center_y()
        .gap(SEGMENT_GAP)
        .child(
            icon(segment_icon(filter), SEGMENT_ICON_SIZE)
                .key("icon")
                .color(ink)
                .group_color(hovered_ink),
        )
        .child(
            text(count.to_string())
                .key("count")
                .font(COUNT)
                .color(ink)
                .group_color(hovered_ink)
                .min_w(COUNT_MIN_WIDTH),
        );

    let mut segment = row()
        .key(format!("segment-{}", filter.label()))
        .h_full()
        .center()
        .radius(SEGMENT_RADIUS)
        .hover_group()
        .child(face);
    segment = if layout.phone {
        segment.grow(1.0).w(0.0)
    } else {
        segment.w(SEGMENT_WIDTH)
    };
    if chosen {
        segment = segment.fill(palette.key).border(1.0, palette.key_line);
        for shadow in &theme.relief.raised_2 {
            segment = segment.box_shadow(*shadow);
        }
    }

    segment
        .role("tab")
        .label(format!("{}: {count}", filter.label()))
        .help(filter.label())
        .on_press(move |state: &mut State| super::choose_filter(state, filter))
}

/// The divider between the filter and the panel's own keys.
fn divider(theme: &Theme) -> El {
    let ink = theme.palette.muted_foreground;
    el().key("toolbar-divider")
        .w(1.0)
        .h(DIVIDER_HEIGHT)
        .fill(ink.alpha(ink.a * DIVIDER_INK))
}

/// Session stats (once there is a take) and close: flat keys as tall as the
/// toolbar, in pencil grey; the stats key in the accent while they show.
/// The sidebar closes into the bookmark on the right, a sheet downwards.
fn actions(
    theme: &Theme,
    layout: &ToolbarLayout,
    has_take: bool,
    stats_open: bool,
    height: f32,
) -> El {
    let palette = &theme.palette;
    let mut keys = row().key("toolbar-actions").center_y().gap(ACTIONS_GAP);

    if has_take {
        let (ink, name) = if stats_open {
            (palette.primary, "Hide session stats")
        } else {
            (palette.muted_foreground, "Show session stats")
        };
        let mut stats_key = Key::new(KeyVariant::Text)
            .icon(&lucide::CHART_NO_AXES_COLUMN)
            .icon_size(ACTION_ICON_SIZE)
            .size(height, height)
            .ink(ink)
            .on(stats_open)
            .accessible_name(name)
            .help("Session stats")
            .build(theme, |state: &mut State| {
                let ui = &mut state.session.feedback;
                ui.stats_open = !ui.stats_open;
            })
            .key("stats-key");
        // A selected key's edge is the accent (`.is-selected`).
        if stats_open {
            stats_key = stats_key.border(1.0, palette.primary);
        }
        keys = keys.child(stats_key);
    }

    let close_icon = match layout.placement {
        Placement::Sidebar => &lucide::PANEL_RIGHT_CLOSE,
        Placement::Below | Placement::Sheet => &lucide::CHEVRON_DOWN,
    };
    let placement = layout.placement;
    let close_key = Key::new(KeyVariant::Text)
        .icon(close_icon)
        .icon_size(ACTION_ICON_SIZE)
        .size(height, height)
        .ink(palette.muted_foreground)
        .accessible_name("Close feedback")
        .help("Close")
        .build(theme, move |state: &mut State| {
            super::close(state, placement)
        })
        .key("close-key");
    keys.child(close_key)
}

/// `--ink-hover`: ink a step stronger under the pointer (darker in light,
/// lighter in dark), as `oklch(from currentcolor calc(l ∓ 0.08) c h)`.
pub fn ink_hover(theme: &Theme, ink: Color) -> Color {
    const STEP: f32 = 0.08;
    let [lightness, a, b, alpha] = ink.to_oklab();
    let stronger = if theme.is_dark() {
        lightness + STEP
    } else {
        lightness - STEP
    };
    Color::from_oklab([stronger.clamp(0.0, 1.0), a, b, alpha])
}
