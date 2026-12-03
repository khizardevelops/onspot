// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every colour token of the Svelte app (`drivers/mobile/app/app.css`), for
//! both appearances and both session modes, under its CSS name.
//!
//! The session mode is the app's accent: Exam is the red pen, Casual the
//! app's own aqua (`:root[data-mode='exam']` in app.css overrides the accent
//! tokens; Casual needs no block).

use rune::Color;
use rune::color::{hex, srgb_decode, srgb_encode};

/// Light or dark (`[data-theme='dark']`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Appearance {
    Light,
    Dark,
}

impl Appearance {
    pub fn is_dark(self) -> bool {
        self == Self::Dark
    }
}

/// The session's mode, which sets the accent (`<html data-mode>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Accent {
    /// Casual and Free Flow: the app's aqua.
    #[default]
    Casual,
    /// Exam: the red pen.
    Exam,
}

/// One appearance's colours, as app.css names them.
#[derive(Clone, Debug)]
pub struct Palette {
    pub background: Color,
    pub foreground: Color,
    pub card: Color,
    pub popover: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    pub accent: Color,
    pub destructive: Color,
    pub border: Color,
    pub input: Color,
    pub ring: Color,

    pub control: Color,
    pub control_hover: Color,
    pub control_line: Color,
    pub on_control: Color,
    pub surface_2: Color,
    pub faint: Color,
    pub brand: Color,
    /// The Practice glare's second and third hues.
    pub brand_2: Color,
    pub brand_3: Color,
    pub brand_soft: Color,
    pub brand_hover: Color,
    pub error: Color,
    pub error_soft: Color,
    pub warn: Color,
    pub warn_soft: Color,
    pub good: Color,
    pub good_soft: Color,
    pub border_strong: Color,

    /// The relief inks (see `relief.rs`).
    pub catchlight: Color,
    pub edge_shadow: Color,
    pub drop_shadow: Color,
    pub well_shadow: Color,
    pub sheet_line: Color,
    /// `--sheet-highlight`'s ink.
    pub sheet_highlight: Color,
    pub dialog_backdrop: Color,

    pub key: Color,
    pub key_hover: Color,
    pub key_line: Color,
    pub well: Color,
    pub shade_dark: Color,
    pub shade_light: Color,

    /// The masking tape (`--tape-color`, `--tape-shadow`).
    pub tape: Color,
    pub tape_shadow: Color,
}

impl Palette {
    /// The palette for an appearance and a session mode.
    pub fn new(appearance: Appearance, accent: Accent) -> Self {
        let mut palette = match appearance {
            Appearance::Light => light(),
            Appearance::Dark => dark(),
        };
        if accent == Accent::Exam {
            palette.apply_exam(appearance);
        }
        palette
    }

    /// `:root[data-mode='exam']`: the accent is the red pen, so status red
    /// steps to a darker brick (lighter at night) that never reads as it.
    fn apply_exam(&mut self, appearance: Appearance) {
        match appearance {
            Appearance::Light => {
                self.primary = c("#c2412d");
                self.primary_foreground = c("#fff7f4");
                self.error = c("#9b2c1c");
                self.error_soft = rgba(155, 44, 28, 0.09);
                self.destructive = c("#9b2c1c");
                self.brand = c("#c2412d");
                self.brand_2 = c("#be123c");
                self.brand_3 = c("#9f1239");
                self.brand_soft = rgba(194, 65, 45, 0.1);
                self.brand_hover = c("#a5341f");
            }
            Appearance::Dark => {
                self.primary = c("#ee7f6b");
                self.primary_foreground = c("#2a0c06");
                self.error = c("#f6a796");
                self.error_soft = rgba(246, 167, 150, 0.12);
                self.destructive = c("#f6a796");
                self.brand = c("#ee7f6b");
                self.brand_2 = c("#fb7185");
                self.brand_3 = c("#f43f5e");
                self.brand_soft = rgba(238, 127, 107, 0.12);
                self.brand_hover = c("#f39582");
            }
        }
    }
}

/// `:root`.
fn light() -> Palette {
    Palette {
        background: c("#efeae0"),
        foreground: c("#221f1a"),
        card: c("#fffcf7"),
        popover: c("#fffcf7"),
        primary: c("#0f766e"),
        primary_foreground: c("#f3fbf8"),
        secondary: c("#e9e3d6"),
        muted: c("#e9e3d6"),
        muted_foreground: c("#6b6459"),
        accent: c("#e2dbcc"),
        destructive: c("#c2412d"),
        border: c("#ddd4c4"),
        input: c("#cfc5b3"),
        ring: c("#221f1a"),

        control: c("#e9e3d6"),
        control_hover: c("#e2dbcc"),
        control_line: c("#d3c9b6"),
        on_control: c("#221f1a"),
        surface_2: c("#e6e0d4"),
        faint: c("#6f675b"),
        brand: c("#0f766e"),
        brand_2: c("#0891b2"),
        brand_3: c("#0284c7"),
        brand_soft: rgba(15, 118, 110, 0.1),
        brand_hover: c("#0c615a"),
        error: c("#c2412d"),
        error_soft: rgba(194, 65, 45, 0.09),
        warn: c("#94600f"),
        warn_soft: rgba(183, 121, 31, 0.1),
        good: c("#2f855a"),
        good_soft: rgba(47, 133, 90, 0.09),
        border_strong: c("#c8bda9"),

        catchlight: rgba(255, 255, 255, 0.7),
        edge_shadow: rgba(70, 55, 30, 0.16),
        drop_shadow: rgba(70, 55, 30, 0.14),
        well_shadow: rgba(70, 55, 30, 0.16),
        sheet_line: rgba(120, 100, 70, 0.17),
        sheet_highlight: rgba(255, 255, 255, 0.7),
        dialog_backdrop: rgba(34, 31, 26, 0.32),

        key: c("#faf6ef"),
        key_hover: c("#f1ebe0"),
        key_line: rgba(120, 100, 70, 0.14),
        well: c("#e9e3d6"),
        shade_dark: rgba(105, 86, 55, 0.5),
        shade_light: rgba(255, 255, 255, 0.95),

        tape: rgba(230, 220, 190, 0.68),
        tape_shadow: rgba(60, 45, 20, 0.12),
    }
}

/// `[data-theme='dark']`.
fn dark() -> Palette {
    Palette {
        background: c("#12110f"),
        foreground: c("#f1ece2"),
        card: c("#24211d"),
        popover: c("#2b2722"),
        primary: c("#2db3a3"),
        primary_foreground: c("#06201c"),
        secondary: c("#2c2823"),
        muted: c("#2c2823"),
        muted_foreground: c("#b6ad9f"),
        accent: c("#38322b"),
        destructive: c("#ee7f6b"),
        border: c("#3d372f"),
        input: c("#4a433a"),
        ring: c("#f1ece2"),

        control: c("#2c2823"),
        control_hover: c("#38322b"),
        control_line: c("#4d453b"),
        on_control: c("#d3ece3"),
        surface_2: c("#1a1815"),
        faint: c("#a29a8d"),
        brand: c("#2db3a3"),
        brand_2: c("#22d3ee"),
        brand_3: c("#38bdf8"),
        brand_soft: rgba(45, 179, 163, 0.12),
        brand_hover: c("#3cc4b3"),
        error: c("#ee7f6b"),
        error_soft: rgba(238, 127, 107, 0.12),
        warn: c("#e3b35a"),
        warn_soft: rgba(227, 179, 90, 0.12),
        good: c("#62c391"),
        good_soft: rgba(98, 195, 145, 0.12),
        border_strong: c("#575047"),

        catchlight: rgba(255, 238, 210, 0.07),
        edge_shadow: rgba(0, 0, 0, 0.6),
        drop_shadow: rgba(0, 0, 0, 0.45),
        well_shadow: rgba(0, 0, 0, 0.55),
        sheet_line: rgba(255, 245, 225, 0.12),
        sheet_highlight: rgba(255, 245, 225, 0.1),
        dialog_backdrop: rgba(0, 0, 0, 0.55),

        key: c("#332e27"),
        key_hover: c("#3e3830"),
        key_line: rgba(255, 240, 215, 0.12),
        well: c("#1b1916"),
        shade_dark: rgba(0, 0, 0, 0.85),
        shade_light: rgba(255, 238, 210, 0.2),

        tape: rgba(200, 185, 150, 0.3),
        tape_shadow: rgba(0, 0, 0, 0.45),
    }
}

/// A `#rrggbb` token; the tokens above are all valid.
pub fn c(token: &str) -> Color {
    hex(token).unwrap_or_else(|| panic!("colour token {token} is not #rrggbb"))
}

/// CSS `rgb(r g b / alpha)`.
pub fn rgba(r: u8, g: u8, b: u8, alpha: f32) -> Color {
    from_srgb([
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        alpha.clamp(0.0, 1.0),
    ])
}

/// The colour's sRGB-encoded channels and alpha, 0 to 1: the space CSS mixes
/// and blends in.
pub fn srgb(color: Color) -> [f32; 4] {
    [
        srgb_encode(color.r),
        srgb_encode(color.g),
        srgb_encode(color.b),
        color.a,
    ]
}

/// A colour from sRGB-encoded channels and alpha, 0 to 1.
pub fn from_srgb([r, g, b, a]: [f32; 4]) -> Color {
    Color {
        r: srgb_decode(r),
        g: srgb_decode(g),
        b: srgb_decode(b),
        a,
    }
}

/// CSS `color-mix(in srgb, a, b share%)`: `share` of `b` mixed into `a`.
pub fn mix(a: Color, b: Color, share: f32) -> Color {
    let share = share.clamp(0.0, 1.0);
    let [a, b] = [srgb(a), srgb(b)];
    // CSS mixes premultiplied, then divides the alpha back out.
    let alpha = a[3] + (b[3] - a[3]) * share;
    if alpha <= 0.0 {
        return Color::TRANSPARENT;
    }
    let channel = |i: usize| (a[i] * a[3] * (1.0 - share) + b[i] * b[3] * share) / alpha;
    from_srgb([channel(0), channel(1), channel(2), alpha])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_colours_round_trip_through_linear_light() {
        let tape = rgba(230, 220, 190, 0.68);
        let [r, g, b, a] = srgb(tape);
        assert!((r * 255.0 - 230.0).abs() < 0.01 && (g * 255.0 - 220.0).abs() < 0.01);
        assert!((b * 255.0 - 190.0).abs() < 0.01 && (a - 0.68).abs() < 1e-6);
        // Half of black into white is mid grey in sRGB, as CSS mixes.
        let grey = srgb(mix(Color::WHITE, Color::BLACK, 0.5));
        assert!((grey[0] - 0.5).abs() < 0.001);
    }

    #[test]
    fn exam_turns_the_accent_red_in_both_appearances() {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let casual = Palette::new(appearance, Accent::Casual);
            let exam = Palette::new(appearance, Accent::Exam);
            assert_ne!(casual.primary, exam.primary);
            assert_eq!(casual.background, exam.background);
        }
        assert_eq!(
            Palette::new(Appearance::Light, Accent::Exam).primary,
            c("#c2412d")
        );
    }
}
