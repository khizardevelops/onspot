// SPDX-License-Identifier: AGPL-3.0-or-later

//! onspot's look on Rune: the study desk's paper, ink and teal, and the
//! relief scale's card stock.
//!
//! Ported from the Svelte driver's tokens: colours, radii and motion from
//! `drivers/mobile/app/app.css`, the raised and inset levels from `relief.css`.
//! rune-kit components read the [`Kit`]; the driver's own surfaces (sheets,
//! the page, badges) read [`Desk`].

use std::sync::OnceLock;

use rune::color::hex;
use rune::{Color, Shadow};
use rune_kit::{Kit, PaletteFocus, PaletteSeed, Radius};

use crate::desk::{Accent, Appearance, Palette, Relief};

/// onspot's tokens for one appearance and session mode.
#[derive(Clone, Debug)]
pub struct Theme {
    pub appearance: Appearance,
    pub accent: Accent,
    /// Every app.css colour, under its CSS name.
    pub palette: Palette,
    /// The relief scale in this palette's inks.
    pub relief: Relief,
    /// What rune-kit components read.
    pub kit: Kit,
    /// The first port's surfaces, read by the screens not yet rebuilt on
    /// `palette` and `relief`.
    pub desk: Desk,
}

impl Theme {
    pub fn is_dark(&self) -> bool {
        self.appearance.is_dark()
    }
}

/// The study desk's surfaces and inks (`app.css` names in brackets).
#[derive(Clone, Debug)]
pub struct Desk {
    /// The desk under every sheet (`--background`).
    pub page: Color,
    /// A sheet of card stock: sections, lists (`--card`).
    pub sheet: Color,
    /// A recessed well: a field, a track (`--well`).
    pub well: Color,
    /// Body text (`--foreground`).
    pub ink: Color,
    /// Secondary text: hints, dates (`--muted-foreground`).
    pub muted: Color,
    /// The faintest text: figures, captions (`--faint`).
    pub faint: Color,
    /// onspot's teal (`--brand`).
    pub brand: Color,
    /// A wash of the teal behind a selected or complete state (`--brand-soft`).
    pub brand_soft: Color,
    pub good: Color,
    pub good_soft: Color,
    pub warn: Color,
    pub warn_soft: Color,
    pub error: Color,
    pub error_soft: Color,
    /// A sheet's hairline edge (`--sheet-line`).
    pub sheet_line: Color,
    /// A sheet resting on the desk (`--shadow-sheet` with `--sheet-highlight`).
    pub sheet_relief: Vec<Shadow>,
    /// A key resting on a sheet (`--relief-raised-2`).
    pub key_relief: Vec<Shadow>,
    /// A well sunk into a sheet (`--relief-inset-2`).
    pub well_relief: Vec<Shadow>,
}

/// Corner radii (`--radius-tag`, `--radius-control`, `--radius`, `--radius-dialog`).
pub mod radius {
    pub const TAG: f32 = 4.0;
    pub const CONTROL: f32 = 6.0;
    pub const SHEET: f32 = 8.0;
    pub const DIALOG: f32 = 12.0;
}

/// Spacing on the desk.
pub mod space {
    /// The page's side margin (`--page-gutter`).
    pub const GUTTER: f32 = 28.0;
    /// Between sections.
    pub const SECTION: f32 = 32.0;
    /// Inside a sheet, around its rows.
    pub const SHEET_PADDING: f32 = 16.0;
    /// Between a row's label and its hint.
    pub const HINT: f32 = 2.0;
}

/// The theme for one appearance and session mode, built once per process.
pub fn theme(appearance: Appearance, accent: Accent) -> &'static Theme {
    static THEMES: [OnceLock<Theme>; 4] = [const { OnceLock::new() }; 4];
    let slot = match (appearance, accent) {
        (Appearance::Light, Accent::Casual) => 0,
        (Appearance::Light, Accent::Exam) => 1,
        (Appearance::Dark, Accent::Casual) => 2,
        (Appearance::Dark, Accent::Exam) => 3,
    };
    THEMES[slot].get_or_init(|| build(appearance, accent))
}

/// A switch knob's paper (`--key` in the light theme).
const KNOB: &str = "#faf6ef";

/// One appearance's raw tokens, as `app.css` writes them.
struct Tokens {
    background: &'static str,
    card: &'static str,
    well: &'static str,
    foreground: &'static str,
    muted_foreground: &'static str,
    faint: &'static str,
    brand: &'static str,
    good: &'static str,
    warn: &'static str,
    error: &'static str,
    /// How strongly a status colour washes the surface behind it (`--brand-soft`).
    soft_alpha: f32,
    /// `(rgb, alpha)` pairs for the translucent relief inks.
    sheet_line: (&'static str, f32),
    catchlight: (&'static str, f32),
    edge_shadow: (&'static str, f32),
    drop_shadow: (&'static str, f32),
    well_shadow: (&'static str, f32),
    key_line: (&'static str, f32),
}

const LIGHT_TOKENS: Tokens = Tokens {
    background: "#efeae0",
    card: "#fffcf7",
    well: "#e9e3d6",
    foreground: "#221f1a",
    muted_foreground: "#6b6459",
    faint: "#6f675b",
    brand: "#0f766e",
    good: "#2f855a",
    warn: "#94600f",
    error: "#c2412d",
    soft_alpha: 0.1,
    sheet_line: ("#786446", 0.17),
    catchlight: ("#ffffff", 0.7),
    edge_shadow: ("#46371e", 0.16),
    drop_shadow: ("#46371e", 0.14),
    well_shadow: ("#46371e", 0.16),
    key_line: ("#786446", 0.14),
};

const DARK_TOKENS: Tokens = Tokens {
    background: "#12110f",
    card: "#24211d",
    well: "#1b1916",
    foreground: "#f1ece2",
    muted_foreground: "#b6ad9f",
    faint: "#a29a8d",
    brand: "#2db3a3",
    good: "#62c391",
    warn: "#e3b35a",
    error: "#ee7f6b",
    soft_alpha: 0.12,
    sheet_line: ("#fff5e1", 0.12),
    catchlight: ("#ffeed2", 0.07),
    edge_shadow: ("#000000", 0.6),
    drop_shadow: ("#000000", 0.45),
    well_shadow: ("#000000", 0.55),
    key_line: ("#fff0d7", 0.12),
};

fn build(appearance: Appearance, accent: Accent) -> Theme {
    let tokens = match appearance {
        Appearance::Light => &LIGHT_TOKENS,
        Appearance::Dark => &DARK_TOKENS,
    };
    let palette = Palette::new(appearance, accent);
    let relief = Relief::new(&palette, appearance);
    let ink = color(tokens.foreground);
    let page = color(tokens.background);
    let brand = color(tokens.brand);
    let translucent = |(rgb, alpha): (&str, f32)| color(rgb).alpha(alpha);
    let catchlight = translucent(tokens.catchlight);
    let edge_shadow = translucent(tokens.edge_shadow);
    let drop_shadow = translucent(tokens.drop_shadow);
    let well_shadow = translucent(tokens.well_shadow);
    let key_line = translucent(tokens.key_line);

    let desk = Desk {
        page,
        sheet: color(tokens.card),
        well: color(tokens.well),
        ink,
        muted: color(tokens.muted_foreground),
        faint: color(tokens.faint),
        brand,
        brand_soft: brand.alpha(tokens.soft_alpha),
        good: color(tokens.good),
        good_soft: color(tokens.good).alpha(tokens.soft_alpha),
        warn: color(tokens.warn),
        warn_soft: color(tokens.warn).alpha(tokens.soft_alpha),
        error: color(tokens.error),
        error_soft: color(tokens.error).alpha(tokens.soft_alpha),
        sheet_line: translucent(tokens.sheet_line),
        // --shadow-sheet + --sheet-highlight
        sheet_relief: vec![
            inset(0.0, 1.0, 0.0, 0.0, catchlight),
            drop(1.0, 0.0, 0.0, edge_shadow),
            drop(2.0, 4.0, -2.0, drop_shadow),
        ],
        // --relief-raised-2
        key_relief: vec![
            inset(0.0, 1.0, 0.0, 0.0, catchlight),
            drop(1.0, 0.0, 0.0, edge_shadow),
            drop(1.0, 3.0, -1.0, drop_shadow),
        ],
        // --relief-inset-2
        well_relief: vec![
            inset(0.0, 1.0, 2.0, 0.0, well_shadow),
            inset(0.0, 0.0, 0.0, 1.0, key_line),
        ],
    };

    // The focus ring is the ink (`--ring`), as on the Svelte driver.
    let mut kit = Kit::from_palette_focus(
        PaletteSeed {
            bg: page,
            fg: ink,
            accent: brand,
        },
        PaletteFocus::Ink,
    );
    kit.c.page = page;
    kit.c.text_base = ink;
    kit.c.text_muted = desk.muted;
    kit.c.text_faint = desk.faint;
    // A switch's knob is a paper key in both appearances (`--key`), never the ink.
    kit.c.knob = color(KNOB);
    kit.c.knob_on = color(KNOB);
    kit.radius = Radius {
        xs: radius::TAG,
        sm: radius::CONTROL,
        md: radius::CONTROL,
        lg: radius::SHEET,
        xl: radius::DIALOG,
    };
    kit.elevation.button_neutral = desk.key_relief.clone();
    kit.elevation.raised = desk.key_relief.clone();

    Theme {
        appearance,
        accent,
        palette,
        relief,
        kit,
        desk,
    }
}

/// A colour from a `#rrggbb` token (the tokens above are all valid).
fn color(token: &str) -> Color {
    hex(token).unwrap_or_else(|| panic!("theme token {token} is not a #rrggbb colour"))
}

fn drop(y: f32, blur: f32, spread: f32, color: Color) -> Shadow {
    Shadow {
        x: 0.0,
        y,
        blur,
        spread,
        color,
        inset: false,
    }
}

fn inset(x: f32, y: f32, blur: f32, spread: f32, color: Color) -> Shadow {
    Shadow {
        x,
        y,
        blur,
        spread,
        color,
        inset: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_appearances_build_and_differ() {
        let light = theme(Appearance::Light, Accent::Casual);
        let dark = theme(Appearance::Dark, Accent::Casual);

        assert!(!light.kit.dark);
        assert!(dark.kit.dark);
        assert_ne!(light.desk.page, dark.desk.page);
    }
}
