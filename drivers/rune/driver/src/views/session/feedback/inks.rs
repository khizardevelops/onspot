// SPDX-License-Identifier: AGPL-3.0-or-later

//! The notebook's own inks: `.feedback-shell`'s custom properties in
//! FeedbackPanel.svelte, light and dark, value for value. Warm paper, aged
//! index stock in one tint per severity, a red margin line and binder holes.

use rune::{Color, Shadow};

use super::filter::Severity;
use crate::desk::palette::{Palette, c, rgba};
use crate::desk::relief::{drop, inset};
use crate::theme::Theme;

/// The notebook's colours and shadows for one appearance.
#[derive(Clone, Debug)]
pub struct NotebookInks {
    /// The page the notes are taped to (`--notebook`).
    pub notebook: Color,
    /// The pinned toolbar sheet and the stats slip (`--pinned-paper`).
    pub pinned_paper: Color,
    /// A note of no known severity (`--index-stock`).
    pub index_stock: Color,
    /// One aged stock per severity: rose, straw, sage.
    pub error_stock: Color,
    pub warning_stock: Color,
    pub suggestion_stock: Color,
    /// Hairlines on the stock: a note's edge, its tag, the toolbar's foot (`--index-hairline`).
    pub hairline: Color,
    /// A note's edges, darker with age (`--index-edge`).
    pub edge: Color,
    /// A note's worn rim (`--index-wear`).
    pub wear: Color,
    /// Faint foxing spots on a note (`--foxing`).
    pub foxing: Color,
    /// The red margin line (`--margin-red`).
    pub margin_red: Color,
    /// The binder holes (`--binder-hole`).
    pub binder_hole: Color,
    /// The light caught by each hole's lower edge (`drop-shadow(1px 1px 0 …)`).
    pub binder_catchlight: Color,
    /// The masking tape on each note (`--tape`).
    pub tape: Color,
    /// The panel's own edge (the aside's border colour).
    pub shell_border: Color,
    /// The pinned toolbar's shadow over the notes (`--pinned-shadow`).
    pub pinned_shadow: Vec<Shadow>,
    /// A note lying close to the page (`--card-shadow`), and lifted while open.
    pub card_shadow: Vec<Shadow>,
    pub card_shadow_lifted: Vec<Shadow>,
    /// The stats slip's shadow, cast upwards (`.stats-sheet`).
    pub stats_shadow: Shadow,
    /// The sidebar's shadow onto the takes, to its left.
    pub sidebar_shadow: Vec<Shadow>,
    /// The tablet panel's shadow onto the takes, above it.
    pub below_shadow: Vec<Shadow>,
}

impl NotebookInks {
    /// The notebook's inks for `theme`.
    pub fn new(theme: &Theme) -> Self {
        if theme.is_dark() {
            Self::dark(&theme.palette)
        } else {
            Self::light(&theme.palette)
        }
    }

    fn light(palette: &Palette) -> Self {
        let hairline = rgba(120, 95, 60, 0.16);
        let warm_shadow = |alpha: f32| rgba(60, 45, 20, alpha);
        let desk_shadow = |alpha: f32| rgba(60, 50, 35, alpha);
        Self {
            notebook: palette.background,
            pinned_paper: c("#fcfaf5"),
            index_stock: c("#faf3e2"),
            error_stock: oklch(0.935, 0.02, 12.0),
            warning_stock: oklch(0.945, 0.026, 90.0),
            suggestion_stock: oklch(0.94, 0.017, 155.0),
            hairline,
            edge: rgba(150, 105, 45, 0.16),
            wear: rgba(140, 100, 50, 0.12),
            foxing: rgba(165, 115, 55, 0.07),
            margin_red: rgba(229, 168, 161, 0.75),
            binder_hole: c("#c5c0b4"),
            binder_catchlight: rgba(255, 255, 255, 0.6),
            tape: rgba(240, 235, 220, 0.85),
            shell_border: palette.border,
            pinned_shadow: vec![
                drop(0.0, 1.0, 0.0, 0.0, hairline),
                drop(0.0, 4.0, 6.0, -4.0, warm_shadow(0.22)),
            ],
            card_shadow: vec![
                drop(0.0, 1.0, 2.0, 0.0, warm_shadow(0.12)),
                drop(0.0, 3.0, 6.0, -3.0, warm_shadow(0.16)),
            ],
            card_shadow_lifted: vec![
                drop(0.0, 2.0, 3.0, 0.0, warm_shadow(0.12)),
                drop(0.0, 6.0, 10.0, -4.0, warm_shadow(0.2)),
            ],
            stats_shadow: drop(0.0, -4.0, 6.0, -4.0, warm_shadow(0.22)),
            sidebar_shadow: vec![
                drop(-1.0, 0.0, 0.0, 0.0, desk_shadow(0.08)),
                drop(-6.0, 0.0, 12.0, -6.0, desk_shadow(0.22)),
            ],
            below_shadow: vec![
                drop(0.0, -1.0, 0.0, 0.0, desk_shadow(0.08)),
                drop(0.0, -6.0, 12.0, -6.0, desk_shadow(0.22)),
            ],
        }
    }

    /// The panel is a sheet above the dark page, not the page itself, and
    /// its notes sit one clear step above it.
    fn dark(_palette: &Palette) -> Self {
        let hairline = rgba(255, 240, 215, 0.14);
        let black = |alpha: f32| rgba(0, 0, 0, alpha);
        let lit_edge = |alpha: f32| rgba(255, 240, 215, alpha);
        Self {
            notebook: c("#24211d"),
            pinned_paper: c("#2a2621"),
            index_stock: c("#2d2821"),
            error_stock: oklch(0.3, 0.018, 15.0),
            warning_stock: oklch(0.31, 0.02, 85.0),
            suggestion_stock: oklch(0.3, 0.015, 160.0),
            hairline,
            edge: black(0.42),
            wear: black(0.28),
            foxing: rgba(200, 160, 100, 0.05),
            margin_red: rgba(229, 140, 130, 0.42),
            binder_hole: c("#0d0c0a"),
            binder_catchlight: rgba(255, 255, 255, 0.6),
            tape: rgba(200, 185, 150, 0.3),
            shell_border: rgba(255, 245, 225, 0.1),
            pinned_shadow: vec![
                drop(0.0, 1.0, 0.0, 0.0, hairline),
                drop(0.0, 4.0, 6.0, -4.0, black(0.6)),
            ],
            card_shadow: vec![
                drop(0.0, 1.0, 2.0, 0.0, black(0.4)),
                drop(0.0, 3.0, 6.0, -3.0, black(0.5)),
                drop(0.0, 0.0, 0.0, 1.0, lit_edge(0.06)),
            ],
            card_shadow_lifted: vec![
                drop(0.0, 2.0, 3.0, 0.0, black(0.45)),
                drop(0.0, 6.0, 10.0, -4.0, black(0.55)),
                drop(0.0, 0.0, 0.0, 1.0, lit_edge(0.08)),
            ],
            stats_shadow: drop(0.0, -4.0, 6.0, -4.0, black(0.6)),
            sidebar_shadow: vec![drop(-6.0, 0.0, 12.0, -6.0, black(0.6))],
            below_shadow: vec![drop(0.0, -6.0, 12.0, -6.0, black(0.6))],
        }
    }

    /// A note's stock for its severity (`--severity-paper`).
    pub fn stock(&self, severity: Option<Severity>) -> Color {
        match severity {
            Some(Severity::Error) => self.error_stock,
            Some(Severity::Warning) => self.warning_stock,
            Some(Severity::Suggestion) => self.suggestion_stock,
            None => self.index_stock,
        }
    }

    /// The age on a note's stock (`--paper-depth`): its hairline edge, its
    /// worn rim and its darker edges, all inside it.
    pub fn paper_depth(&self) -> [Shadow; 3] {
        [
            inset(0.0, 0.0, 0.0, 1.0, self.hairline),
            inset(0.0, 0.0, 3.0, 1.0, self.wear),
            inset(0.0, 0.0, 26.0, 0.0, self.edge),
        ]
    }
}

/// A severity's ink (`--severity-ink`): the status colour, or pencil grey.
pub fn severity_ink(palette: &Palette, severity: Option<Severity>) -> Color {
    match severity {
        Some(Severity::Error) => palette.error,
        Some(Severity::Warning) => palette.warn,
        Some(Severity::Suggestion) => palette.good,
        None => palette.muted_foreground,
    }
}

/// CSS `oklch(l c h)`, opaque.
fn oklch(lightness: f32, chroma: f32, hue_degrees: f32) -> Color {
    let hue = hue_degrees.to_radians();
    Color::from_oklab([lightness, chroma * hue.cos(), chroma * hue.sin(), 1.0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::palette::srgb;

    #[test]
    fn the_severity_stocks_are_the_css_oklch_colours() {
        // oklch(0.935 0.02 12) is rgb(246.6 228.4 229.8) by the CSS Color 4 matrices.
        let [r, g, b, _] = srgb(oklch(0.935, 0.02, 12.0)).map(|channel| channel * 255.0);
        assert!((r - 246.6).abs() < 1.0 && (g - 228.4).abs() < 1.0 && (b - 229.8).abs() < 1.0);
    }
}
