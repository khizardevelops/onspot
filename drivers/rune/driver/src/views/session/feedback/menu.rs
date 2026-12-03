// SPDX-License-Identifier: AGPL-3.0-or-later

//! The filter by type, opened from the filter's name (`filterItems` in
//! FeedbackPanel.svelte, drawn as ui/Menu.svelte draws a menu): a slip of
//! card lifted off the page with "All feedback", a rule, and the types under
//! their heading, each with its count and a tick beside the one showing.

use rune::{El, TextStyle, col, el, icon, row, spacer, text};

use super::CONTENT_START;
use super::filter::{Category, Counts, Filter};
use crate::app::State;
use crate::desk::lucide;
use crate::theme::Theme;

/// `.menu`: 4px inside `--radius`, rows 36 tall (40 under a finger).
const MENU_PADDING: f32 = 4.0;
const MENU_RADIUS: f32 = 8.0;
const ROW_HEIGHT: f32 = 36.0;
const TOUCH_ROW_HEIGHT: f32 = 40.0;
/// `.menu-row`: `padding: 0.375rem 0.5rem`, 8 between its parts, `--radius-tag`.
const ROW_PADDING_Y: f32 = 6.0;
const ROW_PADDING_X: f32 = 8.0;
const ROW_GAP: f32 = 8.0;
const ROW_RADIUS: f32 = 4.0;
/// `.menu-row-end`: the count and the tick 6 apart.
const END_GAP: f32 = 6.0;
const TICK_SIZE: f32 = 14.0;
/// `.menu-group-label`: `padding: 0.375rem 0.5rem 0.25rem`, 12px 500.
const GROUP_PADDING_TOP: f32 = 6.0;
const GROUP_PADDING_BOTTOM: f32 = 4.0;
/// `.menu-separator`: a 1px rule 4px above and below.
const SEPARATOR_MARGIN: f32 = 4.0;
/// Ark opens the menu 8px under its trigger (`placement="bottom-start"`).
const GUTTER: f32 = 8.0;

/// A row's label, on a 20px line.
const LABEL: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);
/// The heading over the types, on the body's 1.5 line.
const GROUP_LABEL: TextStyle = TextStyle::new(12.0, 500.0).lh(18.0);
/// `text-xs tabular-nums`.
const COUNT: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0).features("'tnum' 1");

/// The open menu, under the filter's name (`top`: the trigger's foot),
/// over a catcher that closes it when the panel is pressed anywhere else.
pub fn view(theme: &Theme, chosen: Filter, counts: Counts, top: f32, touch: bool) -> Vec<El> {
    let palette = &theme.palette;
    let row_height = if touch { TOUCH_ROW_HEIGHT } else { ROW_HEIGHT };

    let all_row = choice(theme, Filter::All, chosen, counts, row_height);
    let rule = el()
        .key("separator")
        .w_full()
        .h(1.0)
        .my(SEPARATOR_MARGIN)
        .fill(palette.border);
    let heading = text("Feedback type")
        .key("group-label")
        .font(GROUP_LABEL)
        .color(palette.muted_foreground)
        .pt(GROUP_PADDING_TOP)
        .pb(GROUP_PADDING_BOTTOM)
        .px(ROW_PADDING_X);
    let type_rows = Category::ALL.into_iter().map(|category| {
        choice(
            theme,
            Filter::Category(category),
            chosen,
            counts,
            row_height,
        )
    });

    let mut slip = col()
        .key("filter-by-type")
        .pin(Some(CONTENT_START), Some(top + GUTTER), None, None)
        .padding(MENU_PADDING)
        .radius(MENU_RADIUS)
        .fill(palette.card)
        .role("menu")
        .label("Filter by type")
        .on_escape(|state: &mut State, _| state.session.feedback.menu_open = false)
        .child(all_row)
        .child(rule)
        .child(heading)
        .children(type_rows);
    for shadow in &theme.relief.float {
        slip = slip.box_shadow(*shadow);
    }

    let catcher = el()
        .key("menu-catcher")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .on_press(|state: &mut State| state.session.feedback.menu_open = false);
    vec![catcher, slip]
}

/// One choice: its name, then how many it shows and a tick if it is showing.
fn choice(theme: &Theme, filter: Filter, chosen: Filter, counts: Counts, height: f32) -> El {
    let palette = &theme.palette;
    let is_chosen = filter == chosen;

    let mut end = row().key("end").center_y().gap(END_GAP).child(
        text(counts.of_filter(filter).to_string())
            .key("count")
            .font(COUNT)
            .color(palette.muted_foreground),
    );
    if is_chosen {
        end = end.child(
            icon(&lucide::CHECK, TICK_SIZE)
                .key("tick")
                .color(palette.primary),
        );
    }

    row()
        .key(format!("choice-{}", filter.label()))
        .min_h(height)
        .center_y()
        .gap(ROW_GAP)
        .py(ROW_PADDING_Y)
        .px(ROW_PADDING_X)
        .radius(ROW_RADIUS)
        .hover_fill(palette.control)
        .child(
            text(filter.label())
                .key("label")
                .font(LABEL)
                .color(palette.foreground),
        )
        // The label keeps its width (`flex: 1 1 auto`), so the menu is as
        // wide as its longest row; the room left goes before the count. The
        // row's gap on each side of it is the gap and the end's 8px margin.
        .child(spacer().key("push"))
        .child(end)
        .role("menuitemradio")
        .label(filter.label())
        .checked(is_chosen)
        .on_press(move |state: &mut State| {
            super::choose_filter(state, filter);
            state.session.feedback.menu_open = false;
        })
}
