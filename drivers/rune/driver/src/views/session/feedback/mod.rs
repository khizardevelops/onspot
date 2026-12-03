// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Feedback notebook (FeedbackPanel.svelte, placed as PracticeScreen.svelte
//! places it): a notebook page with binder holes and a red margin line, a
//! pinned sheet with the filters on it, and the take's corrections taped in
//! as index cards, one stock per severity.
//!
//! Where it sits follows the window (`lib/practice/layout.ts`): a sidebar
//! beside the takes on a wide screen, a panel rising under them on a tablet,
//! a sheet over the page on a phone. Each placement has its own entry point
//! here; the Practice screen picks one with [`Placement::for_window`].

mod bookmark;
mod filter;
mod inks;
mod menu;
mod note;
mod stats;
mod toolbar;

use std::cell::Cell;

use onspot_app::practice::{AttemptView, CorrectionView};
use rune::{Align, Anim, Curve, Easing, El, TextStyle, Transition, canvas_with, col, el, text};

pub use bookmark::bookmark;
use filter::{Counts, Filter};
use inks::NotebookInks;
use note::{NOTE_GAP, NotePlace};
use stats::{ROOM_UNDER_NOTES, StatsPlace};
use toolbar::{ToolbarLayout, ToolbarState};

use crate::app::State;
use crate::desk::palette::rgba;
use crate::theme::Theme;

/// `--margin-at`: the red margin line, 2px wide, this far in.
const MARGIN_AT: f32 = 20.0;
const MARGIN_WIDTH: f32 = 2.0;
/// `--content-start`: everything written on the page starts here, right of the margin.
const CONTENT_START: f32 = 28.0;
/// The notebook's hairline edges are 1px. A CSS border takes room outside
/// the padding, where Rune draws a border inside the box, so each bordered
/// box here adds the border's width to its padding on that side.
const BORDER_WIDTH: f32 = 1.0;

/// The binder holes (`.feedback-shell::after`): a strip 10 wide, 4 in from
/// the edge, one hole every 34px from 20px down (so the first whole one is
/// centred 3px from the top), 3.5px solid with a soft edge to 4.5px, and a
/// catchlight 1px below and right of each (`drop-shadow(1px 1px 0 …)`).
const HOLES_LEFT: f32 = 4.0;
const HOLES_WIDTH: f32 = 10.0;
const HOLE_SPACING: f32 = 34.0;
const FIRST_HOLE_CENTRE: f32 = 20.0 + HOLE_SPACING / 2.0 - HOLE_SPACING;
const HOLE_RADIUS: f32 = 4.0;
const CATCHLIGHT_OFFSET: f32 = 1.0;

/// `.feedback-list`: `padding: 0.5rem 0.875rem 1.5rem var(--content-start)`.
const LIST_PADDING_TOP: f32 = 8.0;
const LIST_PADDING_RIGHT: f32 = 14.0;
const LIST_PADDING_BOTTOM: f32 = 24.0;

/// `.list-note`: `padding: 2.5rem 1rem`, 14px muted and centred, 4 between lines.
const EMPTY_PADDING_Y: f32 = 40.0;
const EMPTY_PADDING_X: f32 = 16.0;
const EMPTY_GAP: f32 = 4.0;
const EMPTY_LINE: TextStyle = TextStyle::new(14.0, 400.0).lh(21.0);
const EMPTY_TITLE: TextStyle = TextStyle::new(14.0, 500.0).lh(21.0);
/// Another take or filter fades the whole list in (`in:fade={{ duration: 150 }}`).
const LIST_FADE: Curve = Curve::tween(0.15, Easing::LINEAR);

/// The layers' order, as their CSS `z-index`.
const PAGE_MARKS_ORDER: i16 = 1;
const LIST_ORDER: i16 = 2;
const HEADER_ORDER: i16 = 20;
const STATS_ORDER: i16 = 30;
const MENU_ORDER: i16 = 40;

/// Sidebar placement (`SIDEBAR_LAYOUT_QUERY`): `(min-width: 1024px) or
/// ((min-width: 700px) and (max-height: 520px))`.
const SIDEBAR_FROM_WIDTH: f32 = 1024.0;
const SHORT_SIDEBAR_FROM_WIDTH: f32 = 700.0;
const SHORT_SIDEBAR_MAX_HEIGHT: f32 = 520.0;
/// The sidebar opens by default only from here (`OPEN_SIDEBAR_BY_DEFAULT_QUERY`).
const OPEN_BY_DEFAULT_FROM_WIDTH: f32 = 1024.0;
/// Phones: `@media (max-width: 640px)`.
const PHONE_MAX_WIDTH: f32 = 640.0;

/// The tablet panel takes this share of the screen under the takes
/// (`grid-template-rows: minmax(0, 1fr) 42%`).
const BELOW_SHARE: f32 = 0.42;
/// The phone sheet: `height: min(82dvh, calc(100% - 56px))`, its top
/// corners `--radius-dialog`, and the shade behind it 32% black.
const SHEET_SHARE: f32 = 0.82;
const SHEET_CLEARANCE: f32 = 56.0;
const SHEET_RADIUS: f32 = 12.0;
const SCRIM_ALPHA: f32 = 0.32;
/// How far below the screen a closed sheet waits (`translate: 0 calc(100% + 24px)`).
const SHEET_HIDDEN_BELOW: f32 = 24.0;

/// The sidebar slides in and out whole (`--feedback-slide-duration`, `--feedback-slide-easing`).
const SIDEBAR_SLIDE: Curve = Curve::tween(0.18, Easing::cubic(0.22, 1.0, 0.36, 1.0));
/// Sheets rise slowly and drop faster (`--feedback-sheet-rise`, `--feedback-sheet-drop`).
const SHEET_RISE: Curve = Curve::tween(0.42, Easing::cubic(0.35, 0.1, 0.3, 1.0));
const SHEET_DROP: Curve = Curve::tween(0.26, Easing::cubic(0.4, 0.0, 1.0, 1.0));

/// Where the notebook sits for a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// A column beside the takes, on the right.
    Sidebar,
    /// A panel under the takes (tablets).
    Below,
    /// A sheet over the page, from the bottom (phones).
    Sheet,
}

impl Placement {
    /// The placement for a window `[width, height]` in points.
    pub fn for_window([width, height]: [f32; 2]) -> Self {
        let wide = width >= SIDEBAR_FROM_WIDTH;
        let wide_but_short =
            width >= SHORT_SIDEBAR_FROM_WIDTH && height <= SHORT_SIDEBAR_MAX_HEIGHT;
        if wide || wide_but_short {
            Self::Sidebar
        } else if width > PHONE_MAX_WIDTH {
            Self::Below
        } else {
            Self::Sheet
        }
    }
}

/// What the notebook remembers between frames.
#[derive(Default, Debug)]
pub struct FeedbackUi {
    /// The filter and the open note, for the take they were chosen on: like
    /// the Svelte panel, another take starts again from all its feedback.
    notes: Option<TakeNotes>,
    /// The filter by type is open.
    menu_open: bool,
    /// The session stats slip is showing, and whether it is pinned under the notes.
    stats_open: bool,
    stats_pinned: bool,
    /// The learner opened or closed the notebook, in the layout they did it in.
    open_choice: Option<OpenChoice>,
    /// Whether the notebook was last placed as a sidebar: a correction picked
    /// in a take opens it in that layout.
    last_in_sidebar: Cell<bool>,
}

/// One take's filter, open note and linked note.
#[derive(Clone, Debug, Default)]
struct TakeNotes {
    attempt_id: String,
    filter: Filter,
    /// The note opened to its details (`expandedId`).
    expanded: Option<String>,
    /// The note last picked, here or in the transcript (`activeCorrectionId`).
    linked: Option<String>,
}

/// Opened or closed, and whether that was in the sidebar layout: crossing
/// between the sidebar and a sheet starts again from the default, or a
/// sidebar left open would arrive on a phone covering the recording keys.
#[derive(Clone, Copy, Debug)]
struct OpenChoice {
    in_sidebar: bool,
    open: bool,
}

impl FeedbackUi {
    /// The notes as the learner left them on take `attempt_id`.
    fn notes_for(&self, attempt_id: &str) -> Option<&TakeNotes> {
        self.notes
            .as_ref()
            .filter(|notes| notes.attempt_id == attempt_id)
    }

    /// The notes on take `attempt_id`, fresh if they were another take's.
    fn notes_mut(&mut self, attempt_id: &str) -> &mut TakeNotes {
        let notes = self.notes.get_or_insert_with(TakeNotes::default);
        if notes.attempt_id != attempt_id {
            *notes = TakeNotes {
                attempt_id: attempt_id.to_owned(),
                ..TakeNotes::default()
            };
        }
        notes
    }

    fn filter_for(&self, attempt_id: &str) -> Filter {
        self.notes_for(attempt_id)
            .map_or(Filter::All, |notes| notes.filter)
    }

    fn set_open(&mut self, in_sidebar: bool, open: bool) {
        self.open_choice = Some(OpenChoice { in_sidebar, open });
        if !open {
            self.menu_open = false;
        }
    }
}

// ------------------------------------------------------------------ Hooks for the Practice screen

/// Whether the notebook is open in a window `[width, height]` (`coachOpen`):
/// as the learner left it in this layout, else open only as a sidebar on a
/// wide screen.
pub fn is_open(state: &State, window: [f32; 2]) -> bool {
    let in_sidebar = Placement::for_window(window) == Placement::Sidebar;
    let ui = &state.session.feedback;
    ui.last_in_sidebar.set(in_sidebar);
    match ui.open_choice {
        Some(choice) if choice.in_sidebar == in_sidebar => choice.open,
        _ => in_sidebar && window[0] >= OPEN_BY_DEFAULT_FROM_WIDTH,
    }
}

/// Opens or closes the notebook (the phone bar's Feedback key).
pub fn toggle(state: &mut State, window: [f32; 2]) {
    let open = is_open(state, window);
    let in_sidebar = Placement::for_window(window) == Placement::Sidebar;
    state.session.feedback.set_open(in_sidebar, !open);
}

/// The take on top's errors, not its warnings or suggestions: the count on
/// the bookmark and beside the phone bar's Feedback key.
pub fn error_count(state: &State) -> usize {
    current_take(state).map_or(0, |(_, take)| Counts::of(&take.corrections).errors)
}

/// A correction picked in a take's transcript (or here): the notebook opens
/// on it, its note open and ringed, showing all feedback if the filter would
/// hide it, and the stack brings its take to the top.
pub fn select_correction(
    state: &mut State,
    attempt_id: &str,
    attempt_index: usize,
    correction_id: &str,
    open: bool,
) {
    let hidden_by_filter =
        find_correction(state, attempt_id, correction_id).is_some_and(|correction| {
            !state
                .session
                .feedback
                .filter_for(attempt_id)
                .shows(correction)
        });

    let ui = &mut state.session.feedback;
    let notes = ui.notes_mut(attempt_id);
    notes.expanded = open.then(|| correction_id.to_owned());
    notes.linked = Some(correction_id.to_owned());
    if hidden_by_filter {
        notes.filter = Filter::All;
    }
    let in_sidebar = ui.last_in_sidebar.get();
    ui.set_open(in_sidebar, true);

    state.session.stack.jump_to = Some(attempt_index);
}

// ------------------------------------------------------------------ Placements

/// The sidebar beside the takes, `width` wide: its edge and shadow on the
/// left. It slides in from the right when mounted and out when removed; the
/// column it stands in changes at once, as Svelte's does.
pub fn column(state: &State, theme: &Theme, width: f32) -> El {
    let inks = NotebookInks::new(theme);
    let layout = ToolbarLayout {
        placement: Placement::Sidebar,
        width,
        phone: false,
    };
    let mut shell = shell(state, theme, &inks, &layout, width - BORDER_WIDTH)
        .key("feedback")
        .w(width)
        .h_full()
        .fill(inks.notebook)
        .pl(BORDER_WIDTH)
        .border_sides([0.0, 0.0, 0.0, BORDER_WIDTH], inks.shell_border)
        .transition(Transition::offset(width, 0.0))
        .transition_motion(SIDEBAR_SLIDE, SIDEBAR_SLIDE);
    for shadow in &inks.sidebar_shadow {
        shell = shell.box_shadow(*shadow);
    }
    shell
}

/// The tablet panel under the takes, in a column `window` wide: 42% of it,
/// rising into place when opened. `None` while closed: it takes no room.
pub fn below(state: &State, theme: &Theme, window: [f32; 2]) -> Option<El> {
    if !is_open(state, window) {
        return None;
    }
    let inks = NotebookInks::new(theme);
    let layout = ToolbarLayout {
        placement: Placement::Below,
        width: window[0],
        phone: false,
    };
    let rise = window[1] * BELOW_SHARE;
    let mut shell = shell(state, theme, &inks, &layout, window[0])
        .key("feedback")
        .w_full()
        .h_frac(BELOW_SHARE)
        .fill(inks.notebook)
        .pt(BORDER_WIDTH)
        .border_sides([BORDER_WIDTH, 0.0, 0.0, 0.0], inks.shell_border)
        .transition(Transition::offset(0.0, rise))
        .transition_motion(SHEET_RISE, Anim::INSTANT);
    for shadow in &inks.below_shadow {
        shell = shell.box_shadow(*shadow);
    }
    Some(shell)
}

/// The phone sheet over the page and the shade behind it, laid over the
/// whole screen `window`; nothing while closed. It rises from below the
/// screen and drops back; pressing the shade closes it.
pub fn sheet(state: &State, theme: &Theme, window: [f32; 2]) -> Vec<El> {
    if !is_open(state, window) {
        return Vec::new();
    }
    let palette = &theme.palette;
    let inks = NotebookInks::new(theme);
    let layout = ToolbarLayout {
        placement: Placement::Sheet,
        width: window[0],
        phone: window[0] <= PHONE_MAX_WIDTH,
    };
    let [_, window_height] = window;
    let height = (window_height * SHEET_SHARE).min(window_height - SHEET_CLEARANCE);

    let scrim = el()
        .key("coach-scrim")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(rgba(0, 0, 0, SCRIM_ALPHA))
        .role("button")
        .label("Close feedback")
        .on_press(|state: &mut State| close(state, Placement::Sheet))
        .transition(Transition::opacity())
        .transition_motion(SHEET_RISE, Anim::INSTANT);

    let mut sheet = shell(state, theme, &inks, &layout, window[0])
        .key("feedback")
        .pin(Some(0.0), None, Some(0.0), Some(0.0))
        .h(height)
        .fill(palette.card)
        .pt(BORDER_WIDTH)
        .border_sides([BORDER_WIDTH, 0.0, 0.0, 0.0], palette.sheet_line)
        .corners([SHEET_RADIUS, SHEET_RADIUS, 0.0, 0.0])
        .clip_corners([SHEET_RADIUS, SHEET_RADIUS, 0.0, 0.0])
        .transition(Transition::offset(0.0, height + SHEET_HIDDEN_BELOW))
        .transition_motion(SHEET_RISE, SHEET_DROP);
    for shadow in &theme.relief.float {
        sheet = sheet.box_shadow(*shadow);
    }
    vec![scrim, sheet]
}

/// Closes the notebook from its own key, in `placement`.
fn close(state: &mut State, placement: Placement) {
    let ui = &mut state.session.feedback;
    ui.set_open(placement == Placement::Sidebar, false);
}

// ------------------------------------------------------------------ The page

/// The notebook page every placement shares: the pinned sheet, the notes
/// under it, the stats slip and the menu, over the binder holes and the
/// margin line. `inner_width` is the page's width inside its edge.
fn shell(
    state: &State,
    theme: &Theme,
    inks: &NotebookInks,
    layout: &ToolbarLayout,
    inner_width: f32,
) -> El {
    let take = current_take(state);
    let ui = &state.session.feedback;
    let filter = take.map_or(Filter::All, |(_, take)| ui.filter_for(&take.attempt.id));
    let counts = take.map(|(_, take)| Counts::of(&take.corrections));

    let toolbar = toolbar::view(
        theme,
        inks,
        layout,
        &ToolbarState {
            filter,
            counts,
            stats_open: ui.stats_open,
        },
    )
    .paint_order(HEADER_ORDER);

    let stats_floating = ui.stats_open && !ui.stats_pinned;
    let notes_width = inner_width - CONTENT_START - LIST_PADDING_RIGHT;
    let list =
        notes_list(state, theme, inks, take, notes_width, stats_floating).paint_order(LIST_ORDER);

    let mut page = col()
        .clip_soft(0.0)
        .child(binder_holes(inks))
        .child(margin_line(inks))
        .child(toolbar)
        .child(list);

    if let Some(practice) = state.practice.as_ref().filter(|_| take.is_some()) {
        let place = StatsPlace {
            open: ui.stats_open,
            pinned: ui.stats_pinned,
            touch: layout.phone,
        };
        if let Some(slip) = stats::view(theme, inks, practice, &place) {
            page = page.child(slip.paint_order(STATS_ORDER));
        }
    }

    if ui.menu_open
        && let Some(counts) = counts
    {
        let menu = menu::view(theme, filter, counts, layout.trigger_foot(), layout.phone);
        page = page.children(menu.into_iter().map(|part| part.paint_order(MENU_ORDER)));
    }
    page
}

/// The binder holes down the left edge, as many as the page is tall.
fn binder_holes(inks: &NotebookInks) -> El {
    let hole = inks.binder_hole;
    let catchlight = inks.binder_catchlight;
    canvas_with(move |[width, height], _scale| {
        let centre_x = width / 2.0;
        let mut shape = rune::Shape::new();
        let mut centre_y = FIRST_HOLE_CENTRE;
        while centre_y - HOLE_RADIUS < height {
            let catchlight_rect =
                circle(centre_x + CATCHLIGHT_OFFSET, centre_y + CATCHLIGHT_OFFSET);
            shape = shape
                .rounded_rect(catchlight_rect, HOLE_RADIUS, catchlight)
                .rounded_rect(circle(centre_x, centre_y), HOLE_RADIUS, hole);
            centre_y += HOLE_SPACING;
        }
        shape
    })
    .key("binder-holes")
    .pin(Some(HOLES_LEFT), Some(0.0), None, Some(0.0))
    .w(HOLES_WIDTH)
    .paint_order(PAGE_MARKS_ORDER)
}

/// The square a hole centred at `(x, y)` fills, as `[x, y, width, height]`.
fn circle(x: f32, y: f32) -> [f32; 4] {
    [
        x - HOLE_RADIUS,
        y - HOLE_RADIUS,
        2.0 * HOLE_RADIUS,
        2.0 * HOLE_RADIUS,
    ]
}

/// The red margin line down the page (`.feedback-shell::before`).
fn margin_line(inks: &NotebookInks) -> El {
    el().key("margin-line")
        .pin(Some(MARGIN_AT), Some(0.0), None, Some(0.0))
        .w(MARGIN_WIDTH)
        .fill(inks.margin_red)
        .paint_order(PAGE_MARKS_ORDER)
}

/// The take's notes, or a line saying why there are none. Room is left
/// under the last note while the stats slip floats over the foot.
fn notes_list(
    state: &State,
    theme: &Theme,
    inks: &NotebookInks,
    take: Option<(usize, &AttemptView)>,
    notes_width: f32,
    stats_floating: bool,
) -> El {
    let list = col()
        .key("feedback-list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .pt(LIST_PADDING_TOP)
        .pr(LIST_PADDING_RIGHT)
        .pb(if stats_floating {
            ROOM_UNDER_NOTES
        } else {
            LIST_PADDING_BOTTOM
        })
        .pl(CONTENT_START)
        .scroll(rune::ScrollSpec::default());

    let Some((attempt_index, take)) = take else {
        return list.child(empty_note(
            theme,
            None,
            "Corrections from your first take are noted here",
        ));
    };
    if take.corrections.is_empty() {
        return list.child(empty_note(
            theme,
            Some("Clean take"),
            "Nothing needs correcting",
        ));
    }
    let notes = state.session.feedback.notes_for(&take.attempt.id);
    let filter = notes.map_or(Filter::All, |notes| notes.filter);
    let showing = filter::showing(&take.corrections, filter);
    if showing.is_empty() {
        return list.child(empty_note(theme, None, "No corrections of this kind"));
    }

    let expanded = notes.and_then(|notes| notes.expanded.as_deref());
    let linked = notes.and_then(|notes| notes.linked.as_deref());
    let cards = showing.into_iter().enumerate().map(|(nth, correction)| {
        let id = correction.correction.id.as_str();
        let place = NotePlace {
            attempt_id: &take.attempt.id,
            attempt_index,
            nth,
            width: notes_width,
            expanded: expanded == Some(id),
            linked: linked == Some(id),
        };
        note::note(state, theme, inks, correction, &place)
    });

    // One fade for the whole list when the take or the filter changes.
    let cards = col()
        .key(format!(
            "feedback-cards-{}-{}",
            take.attempt.id,
            filter.label()
        ))
        .w_full()
        .gap(NOTE_GAP)
        .py(NOTE_GAP)
        .children(cards)
        .transition(Transition::opacity())
        .transition_motion(LIST_FADE, Anim::INSTANT);
    list.child(cards)
}

/// Why there are no notes: a title in ink over a muted line, centred.
fn empty_note(theme: &Theme, title: Option<&str>, line: &str) -> El {
    let palette = &theme.palette;
    let mut note = col()
        .key(format!("list-note-{line}"))
        .w_full()
        .items_center()
        .gap(EMPTY_GAP)
        .py(EMPTY_PADDING_Y)
        .px(EMPTY_PADDING_X);
    if let Some(title) = title {
        note = note.child(
            text(title)
                .key("list-note-title")
                .font(EMPTY_TITLE)
                .color(palette.foreground)
                .wrap()
                .align(Align::Center),
        );
    }
    note.child(
        text(line)
            .key("list-note-line")
            .font(EMPTY_LINE)
            .color(palette.muted_foreground)
            .wrap()
            .align(Align::Center),
    )
}

// ------------------------------------------------------------------ The take and its corrections

/// The take the notebook describes: the one on top of the stack (the
/// active take), else the newest. With its index in the stack, oldest first.
fn current_take(state: &State) -> Option<(usize, &AttemptView)> {
    let practice = state.practice.as_ref()?;
    let active = practice.active_attempt_id.as_deref();
    let by_id = active.and_then(|id| {
        practice
            .attempts
            .iter()
            .enumerate()
            .find(|(_, take)| take.attempt.id == id)
    });
    by_id.or_else(|| practice.attempts.iter().enumerate().next_back())
}

fn find_correction<'a>(
    state: &'a State,
    attempt_id: &str,
    correction_id: &str,
) -> Option<&'a CorrectionView> {
    state
        .practice
        .as_ref()?
        .attempts
        .iter()
        .find(|take| take.attempt.id == attempt_id)?
        .corrections
        .iter()
        .find(|correction| correction.correction.id == correction_id)
}

/// A filter chosen in the toolbar or the menu, for the take showing.
fn choose_filter(state: &mut State, filter: Filter) {
    let Some(attempt_id) = current_take(state).map(|(_, take)| take.attempt.id.clone()) else {
        return;
    };
    state.session.feedback.notes_mut(&attempt_id).filter = filter;
}

/// A note pressed in the notebook. While the stats slip floats over the
/// notes, the press only puts it away (it may have hidden half the note).
fn press_note(
    state: &mut State,
    attempt_id: &str,
    attempt_index: usize,
    correction_id: &str,
    open: bool,
) {
    let ui = &mut state.session.feedback;
    if ui.stats_open && !ui.stats_pinned {
        ui.stats_open = false;
        return;
    }
    select_correction(state, attempt_id, attempt_index, correction_id, open);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_decides_the_placement() {
        assert_eq!(Placement::for_window([1280.0, 800.0]), Placement::Sidebar);
        assert_eq!(Placement::for_window([844.0, 390.0]), Placement::Sidebar);
        assert_eq!(Placement::for_window([820.0, 1180.0]), Placement::Below);
        assert_eq!(Placement::for_window([641.0, 900.0]), Placement::Below);
        assert_eq!(Placement::for_window([640.0, 900.0]), Placement::Sheet);
        assert_eq!(Placement::for_window([390.0, 844.0]), Placement::Sheet);
    }

    #[test]
    fn the_first_hole_is_the_one_whose_tile_starts_above_the_page() {
        // `background-position: 0 20px` repeats upwards too: the tile from
        // -14px to 20px puts a hole's centre 3px down.
        assert_eq!(FIRST_HOLE_CENTRE, 3.0);
    }

    #[test]
    fn another_take_starts_from_all_feedback() {
        let mut ui = FeedbackUi::default();
        ui.notes_mut("take-1").filter = Filter::Category(filter::Category::Grammar);
        assert_eq!(
            ui.filter_for("take-1"),
            Filter::Category(filter::Category::Grammar)
        );
        assert_eq!(ui.filter_for("take-2"), Filter::All);
        ui.notes_mut("take-2");
        assert_eq!(ui.filter_for("take-1"), Filter::All);
    }
}
