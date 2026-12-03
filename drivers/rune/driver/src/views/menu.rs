// SPDX-License-Identifier: AGPL-3.0-or-later

//! A menu of actions (`lib/components/ui/Menu.svelte`): a slip of card
//! lifted off the page beside its trigger, as wide as its longest row.
//!
//! It opens on a press of its trigger only, exists only while open, keeps its
//! order whichever side it opens on, and closes on a pick, a press outside or
//! Escape, giving focus back to its trigger. Arrow keys move along its rows.
//!
//! Which menu is open is `State::open_picker` (one pop-up at a time, closed
//! when the screen changes), keyed by the menu's own key.

use std::rc::Rc;

use rune::{
    Color, Curve, Easing, El, Icon, ScrollSpec, TextStyle, Transition, Tx, col, el, icon, row, text,
};
use rune_kit::{Placement, popover, scrim_tx};

use crate::app::State;
use crate::desk::controls::touch_controls;
use crate::desk::lucide;
use crate::theme::{Theme, radius};

/// Between the trigger and the menu (`MENU_GAP` in ui/positioning.ts).
const MENU_GAP: f32 = 8.0;

/// Around the rows (`.menu { padding: 0.25rem }`).
const MENU_PADDING: f32 = 4.0;

/// A row's height (`--menu-row-height`): 36px, 40px under a finger.
const ROW_HEIGHT: f32 = 36.0;
const TOUCH_ROW_HEIGHT: f32 = 40.0;

/// A row's padding (`.menu-row { padding: 0.375rem 0.5rem }`) and the gap
/// between its icon, text and end.
const ROW_PADDING: [f32; 2] = [6.0, 8.0];
const ROW_GAP: f32 = 8.0;

/// The icon's column (`.menu-row-icon { width: 1.25rem }`) and the icon in it.
const ICON_COLUMN: f32 = 20.0;
const ICON_SIZE: f32 = 16.0;

/// The label (`.menu { font-size: 0.875rem }`, `.menu-row-label { line-height: 1.25rem }`).
const LABEL: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

/// A section's heading (`.menu-group-label`: 12px, 500, muted), its padding
/// `0.375rem 0.5rem 0.25rem`.
const SECTION_LABEL: TextStyle = TextStyle::new(12.0, 500.0).lh(18.0);
const SECTION_LABEL_PADDING: [f32; 3] = [6.0, 8.0, 4.0];

/// A rule between groups of rows (`.menu-separator { margin: 0.25rem 0 }`).
const SEPARATOR_MARGIN: f32 = 4.0;

/// How far a scrolling menu's edges fade, and how far a row revealed by the
/// keyboard stops from them (as rune_kit's popovers do).
const SCROLL_EDGE_FADE: f32 = 16.0;

/// The mark after a radio row that is the current choice (`modeCheck`: Check at 15px).
const CHECK_SIZE: f32 = 15.0;

/// The menu fades in and out (`menu-in` over `--motion-pop-in`, `menu-out`
/// over `--motion-pop-out`, both on `--motion-ease-sine-out`).
const SINE_OUT: Easing = Easing::cubic(0.61, 1.0, 0.88, 1.0);
const FADE_IN: Curve = Curve::tween(0.11, SINE_OUT);
const FADE_OUT: Curve = Curve::tween(0.08, SINE_OUT);

/// What a row does when it is picked, after the menu closes.
type Action = Rc<dyn Fn(&mut State, &mut Tx)>;

/// A row's ink (`MenuItem.color`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RowTone {
    #[default]
    Ink,
    /// The current page.
    Primary,
    /// A row that deletes.
    Error,
}

/// One row of a menu.
pub struct MenuRow {
    key: String,
    label: String,
    icon: Option<&'static Icon>,
    tone: RowTone,
    /// A radio row: whether it is the current choice (its check shows).
    checked: Option<bool>,
    divider_top: bool,
    divider_bottom: bool,
    action: Action,
}

impl MenuRow {
    /// A row keyed `key` that reads `label` and runs `action` when picked.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        action: impl Fn(&mut State, &mut Tx) + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            tone: RowTone::Ink,
            checked: None,
            divider_top: false,
            divider_bottom: false,
            action: Rc::new(action),
        }
    }

    /// The icon before the label.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn tone(mut self, tone: RowTone) -> Self {
        self.tone = tone;
        self
    }

    /// One choice among the radio rows beside it; `checked` when it is the current one.
    pub fn radio(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// A rule above the row.
    pub fn divider_top(mut self) -> Self {
        self.divider_top = true;
        self
    }

    /// A rule below the row.
    pub fn divider_bottom(mut self) -> Self {
        self.divider_bottom = true;
        self
    }
}

/// A row, or a group of rows under a heading.
enum Entry {
    Row(MenuRow),
    Section { label: String, rows: Vec<MenuRow> },
}

/// A menu being described; `build` mounts it while it is open.
pub struct Menu {
    key: &'static str,
    /// The key of the element it opens beside (its trigger).
    anchor: String,
    placement: Placement,
    entries: Vec<Entry>,
}

impl Menu {
    /// The menu keyed `key`, opening beside the element keyed `anchor`.
    pub fn new(key: &'static str, anchor: impl Into<String>) -> Self {
        Self {
            key,
            anchor: anchor.into(),
            placement: Placement::BottomStart,
            entries: Vec::new(),
        }
    }

    /// Where it opens against its trigger (it moves to the other side when there is no room).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn row(mut self, row: MenuRow) -> Self {
        self.entries.push(Entry::Row(row));
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = MenuRow>) -> Self {
        self.entries.extend(rows.into_iter().map(Entry::Row));
        self
    }

    /// A group of rows headed by `label`.
    pub fn section(mut self, label: impl Into<String>, rows: Vec<MenuRow>) -> Self {
        self.entries.push(Entry::Section {
            label: label.into(),
            rows,
        });
        self
    }

    /// Mounts the menu into `layer` (the root's overlays) while it is open:
    /// a press outside first, then the surface beside its trigger.
    pub fn build(self, state: &State, theme: &Theme, layer: &mut Vec<El>) {
        if !is_open(state, self.key) {
            return;
        }

        let key = self.key;
        layer.push(scrim_tx(
            format!("{key}-scrim"),
            move |state: &mut State, _: &mut Tx| close(state, key),
        ));

        let anchor = self.anchor.clone();
        let placement = self.placement;
        let surface = self.surface(theme);
        layer.push(
            popover::anchored(&theme.kit, surface, &anchor, placement, MENU_GAP)
                .transition(Transition::opacity())
                .transition_motion(FADE_IN, FADE_OUT),
        );
    }

    /// The card: its rows, sections and rules, trapping focus while open.
    fn surface(self, theme: &Theme) -> El {
        let key = self.key;
        let mut rows = col().key("rows").items_stretch().padding(MENU_PADDING);
        for entry in self.entries {
            rows = match entry {
                Entry::Row(menu_row) => rows.children(row_with_dividers(theme, key, menu_row)),
                Entry::Section {
                    label,
                    rows: section_rows,
                } => rows.child(section_label(theme, &label)).children(
                    section_rows
                        .into_iter()
                        .flat_map(|menu_row| row_with_dividers(theme, key, menu_row)),
                ),
            };
        }

        let mut surface = col()
            .key(format!("{key}-menu"))
            .role("menu")
            .focus_group()
            .items_stretch()
            .radius(radius::SHEET)
            .fill(theme.palette.card)
            .focus_return(self.anchor)
            .modal_tx(true, move |state: &mut State, _: &mut Tx| close(state, key))
            .child(scroll_viewport(rows));
        for shadow in &theme.relief.float {
            surface = surface.box_shadow(*shadow);
        }
        surface
    }
}

/// The rows in a viewport as wide as the widest of them, scrolling inside
/// when the window leaves less room than they need (`overflow-y: auto`).
/// (rune_kit's `popover::fit_scroll` fills a width given to it instead.)
fn scroll_viewport(rows: El) -> El {
    col()
        .key("scroll")
        .shrink()
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .scroll_edge_fade(SCROLL_EDGE_FADE)
        .scroll_margin(SCROLL_EDGE_FADE)
        .child(rows)
}

/// Whether the menu keyed `key` is open.
pub fn is_open(state: &State, key: &str) -> bool {
    state.open_picker == Some(key)
}

/// Opens the menu keyed `key`, or closes it when it is open (its trigger's press).
pub fn toggle(state: &mut State, key: &'static str) {
    state.open_picker = if is_open(state, key) { None } else { Some(key) };
}

/// Closes the menu keyed `key` if it is the one open.
pub fn close(state: &mut State, key: &str) {
    if is_open(state, key) {
        state.open_picker = None;
    }
}

/// A row with the rules it asks for above and below it.
fn row_with_dividers(theme: &Theme, menu_key: &'static str, menu_row: MenuRow) -> Vec<El> {
    let above = menu_row
        .divider_top
        .then(|| separator(theme, &format!("{}-above", menu_row.key)));
    let below = menu_row
        .divider_bottom
        .then(|| separator(theme, &format!("{}-below", menu_row.key)));
    let drawn = menu_row_view(theme, menu_key, menu_row);
    above.into_iter().chain([drawn]).chain(below).collect()
}

/// One row: its icon in a 20px column, its label, and a radio row's check.
fn menu_row_view(theme: &Theme, menu_key: &'static str, menu_row: MenuRow) -> El {
    let palette = &theme.palette;
    let ink = match menu_row.tone {
        RowTone::Ink => palette.foreground,
        RowTone::Primary => palette.primary,
        RowTone::Error => palette.error,
    };
    let height = if touch_controls() {
        TOUCH_ROW_HEIGHT
    } else {
        ROW_HEIGHT
    };
    let [pad_y, pad_x] = ROW_PADDING;

    let mut drawn = row()
        .key(menu_row.key.clone())
        .role(if menu_row.checked.is_some() {
            "menuitemradio"
        } else {
            "menuitem"
        })
        .label(menu_row.label.clone())
        .center_y()
        .gap(ROW_GAP)
        .min_h(height)
        .py(pad_y)
        .px(pad_x)
        .radius(radius::TAG)
        .focus_highlight(palette.control);
    if let Some(checked) = menu_row.checked {
        drawn = drawn.checked(checked);
    }

    if let Some(glyph) = menu_row.icon {
        drawn = drawn.child(
            row()
                .key("icon")
                .w(ICON_COLUMN)
                .center()
                .child(icon(glyph, ICON_SIZE).color(ink)),
        );
    }
    // The menu is as wide as its longest label, on one line.
    drawn = drawn.child(
        text(menu_row.label.as_str())
            .key("label")
            .font(LABEL)
            .color(ink)
            .nowrap(),
    );
    if let Some(checked) = menu_row.checked {
        // The check sits at the row's end and keeps its room on every row,
        // shown on the current choice only.
        let mark_ink = if checked { ink } else { Color::TRANSPARENT };
        drawn = drawn.child(el().key("end").grow(1.0).a11y_hidden()).child(
            icon(&lucide::CHECK, CHECK_SIZE)
                .key("check")
                .color(mark_ink),
        );
    }

    let action = menu_row.action;
    drawn.on_press_tx(move |state: &mut State, tx: &mut Tx| {
        close(state, menu_key);
        action(state, tx);
    })
}

/// A section's heading (`.menu-group-label`).
fn section_label(theme: &Theme, label: &str) -> El {
    let [top, sides, bottom] = SECTION_LABEL_PADDING;
    text(label)
        .key("section-label")
        .font(SECTION_LABEL)
        .color(theme.palette.muted_foreground)
        .pt(top)
        .px(sides)
        .pb(bottom)
}

/// A rule between groups of rows (`.menu-separator`).
fn separator(theme: &Theme, key: &str) -> El {
    el().key(key)
        .h(1.0)
        .mt(SEPARATOR_MARGIN)
        .mb(SEPARATOR_MARGIN)
        .fill(theme.palette.border)
        .a11y_hidden()
}
