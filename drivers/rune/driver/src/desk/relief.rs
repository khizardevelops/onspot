// SPDX-License-Identifier: AGPL-3.0-or-later

//! The relief scale (`drivers/mobile/app/relief.css`): how far a surface
//! stands out of the paper or sinks into it, as card stock, in the
//! palette's relief inks. The lists keep CSS's order, first shadow on top.
//!
//!   raised-1  a hairline lip (a tag, a small key inside a sheet)
//!   raised-2  a key resting on a sheet (most buttons, a select's field)
//!   raised-3  a key resting on the page (the bar's keys, the record button)
//!   float     lifted off the page for a moment (menus, dialogs, toasts)
//!   inset-1   a shallow recess (a key under the pointer)
//!   inset-2   a well (a text field, a tab track, a key being pressed)
//!   inset-3   a deeper well (a slider's track)

use rune::{Color, Shadow};

use super::palette::{Appearance, Palette, rgba};

/// CSS `box-shadow: x y blur spread color`.
pub const fn drop(x: f32, y: f32, blur: f32, spread: f32, color: Color) -> Shadow {
    Shadow {
        x,
        y,
        blur,
        spread,
        color,
        inset: false,
    }
}

/// CSS `box-shadow: inset x y blur spread color`.
pub const fn inset(x: f32, y: f32, blur: f32, spread: f32, color: Color) -> Shadow {
    Shadow {
        x,
        y,
        blur,
        spread,
        color,
        inset: true,
    }
}

/// The relief levels for one palette.
#[derive(Clone, Debug)]
pub struct Relief {
    pub raised_1: Vec<Shadow>,
    pub raised_2: Vec<Shadow>,
    pub raised_3: Vec<Shadow>,
    pub inset_1: Vec<Shadow>,
    pub inset_2: Vec<Shadow>,
    pub inset_3: Vec<Shadow>,
    /// A slightly domed key face, lit on top and shaded at the bottom.
    pub convex: Vec<Shadow>,
    /// A sheet resting on the paper (`--sheet-highlight`, `--shadow-sheet`).
    pub sheet: Vec<Shadow>,
    /// `--shadow-float`.
    pub float: Vec<Shadow>,
    /// A shape lifted a hair out of a sheet (`--paper-emboss`).
    pub emboss: Vec<Shadow>,
}

impl Relief {
    pub fn new(palette: &Palette, appearance: Appearance) -> Self {
        let Palette {
            catchlight,
            edge_shadow,
            drop_shadow,
            well_shadow,
            key_line,
            sheet_line,
            sheet_highlight,
            ..
        } = *palette;
        let float = match appearance {
            Appearance::Light => vec![
                drop(0.0, 0.0, 0.0, 1.0, sheet_line),
                drop(0.0, 2.0, 4.0, 0.0, rgba(70, 55, 30, 0.06)),
                drop(0.0, 12.0, 24.0, -10.0, rgba(70, 55, 30, 0.22)),
            ],
            Appearance::Dark => vec![
                drop(0.0, 0.0, 0.0, 1.0, sheet_line),
                drop(0.0, 12.0, 28.0, -10.0, rgba(0, 0, 0, 0.6)),
            ],
        };
        Self {
            raised_1: vec![
                inset(0.0, 1.0, 0.0, 0.0, catchlight),
                drop(0.0, 1.0, 0.0, 0.0, edge_shadow),
            ],
            raised_2: vec![
                inset(0.0, 1.0, 0.0, 0.0, catchlight),
                drop(0.0, 1.0, 0.0, 0.0, edge_shadow),
                drop(0.0, 1.0, 3.0, -1.0, drop_shadow),
            ],
            raised_3: vec![
                inset(0.0, 1.0, 0.0, 0.0, catchlight),
                drop(0.0, 1.0, 0.0, 0.0, edge_shadow),
                drop(0.0, 3.0, 6.0, -3.0, drop_shadow),
            ],
            inset_1: vec![inset(0.0, 1.0, 1.0, 0.0, well_shadow)],
            inset_2: vec![
                inset(0.0, 1.0, 2.0, 0.0, well_shadow),
                inset(0.0, 0.0, 0.0, 1.0, key_line),
            ],
            inset_3: vec![
                inset(0.0, 2.0, 3.0, 0.0, well_shadow),
                inset(0.0, 0.0, 0.0, 1.0, key_line),
            ],
            convex: vec![
                inset(0.0, 1.0, 0.0, 0.0, catchlight),
                inset(0.0, -1.0, 0.0, 0.0, edge_shadow),
            ],
            sheet: vec![
                inset(0.0, 1.0, 0.0, 0.0, sheet_highlight),
                drop(0.0, 1.0, 0.0, 0.0, edge_shadow),
                drop(0.0, 2.0, 4.0, -2.0, drop_shadow),
            ],
            float,
            emboss: vec![
                drop(0.0, 1.0, 0.0, 0.0, edge_shadow),
                drop(0.0, 1.0, 2.0, 0.0, drop_shadow),
            ],
        }
    }
}
