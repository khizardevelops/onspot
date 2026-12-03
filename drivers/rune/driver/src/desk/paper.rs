// SPDX-License-Identifier: AGPL-3.0-or-later

//! The app's paper: the crumpled page behind everything and the card stock's
//! grain, rendered from the Svelte app's Paper Shaders parameters by
//! `drivers/rune/desk-assets.sh`.
//!
//! The Svelte app blends the grain into a surface's colour (`multiply` in
//! light, `screen` in dark). Rune has no blend modes, but the grain runs in
//! a straight line from the paper colour to one shadow colour, so the blend
//! is exactly the surface colour with the blended shadow laid over it at the
//! grain's strength: `key-<theme>.webp` is that strength, as alpha.
//!
//! Like the Svelte app's `--paper-key` custom property, the grain is ambient:
//! setup installs the sheets ([`install`]) and any surface lays the grain
//! over itself with [`key_grain`], without the state being passed down.

use std::cell::{Cell, RefCell};

use rune::color::Color;
use rune::{El, ImageCache, SurfaceFit, el};

use super::palette::{Appearance, c, from_srgb, srgb};

/// The page, light and dark (`.paper-page`).
static PAGE_LIGHT: &[u8] = include_bytes!("../../assets/paper/page-light.webp");
static PAGE_DARK: &[u8] = include_bytes!("../../assets/paper/page-dark.webp");
/// The card stock's grain strength, light and dark (`--paper-key`).
static KEY_LIGHT: &[u8] = include_bytes!("../../assets/paper/key-light.webp");
static KEY_DARK: &[u8] = include_bytes!("../../assets/paper/key-dark.webp");

/// The grain's shadow colour (`KEY_PAPER_BY_THEME`'s `colorShadow`).
const KEY_SHADOW_LIGHT: &str = "#e2d9c8";
const KEY_SHADOW_DARK: &str = "#211d18";

/// The decoded sheets, kept for the app's life (cheap to clone: shared handles).
#[derive(Clone)]
pub struct Paper {
    page_light: rune::image::Image,
    page_dark: rune::image::Image,
    key_light: rune::image::Image,
    key_dark: rune::image::Image,
}

impl Paper {
    /// Starts decoding every sheet; each draws once it is ready.
    pub fn load(cache: &ImageCache) -> Self {
        Self {
            page_light: cache.load(PAGE_LIGHT),
            page_dark: cache.load(PAGE_DARK),
            key_light: cache.load(KEY_LIGHT),
            key_dark: cache.load(KEY_DARK),
        }
    }

    /// Waits until every sheet has decoded (headless renders, tests).
    pub fn wait(&self) {
        for image in [
            &self.page_light,
            &self.page_dark,
            &self.key_light,
            &self.key_dark,
        ] {
            if let Err(error) = image.wait() {
                eprintln!("[onspot-rune] a paper texture did not decode: {error:?}");
            }
        }
    }

    /// The page: the crumpled sheet covering its parent, behind its siblings.
    pub fn page(&self, appearance: Appearance) -> El {
        let sheet = match appearance {
            Appearance::Light => &self.page_light,
            Appearance::Dark => &self.page_dark,
        };
        el().key("paper-page")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .pixels_fit(sheet.pixels(), SurfaceFit::Fill)
    }

    /// The card stock's grain over a surface of colour `surface` (see [`key_grain`]).
    pub fn key_grain(&self, appearance: Appearance, surface: Color, inset: f32, radius: f32) -> El {
        let mask = match appearance {
            Appearance::Light => &self.key_light,
            Appearance::Dark => &self.key_dark,
        };
        let [window_width, window_height] = WINDOW.with(Cell::get);
        // `background-size: var(--ui-vw) var(--ui-vh)` from the surface's own
        // top-left corner: every surface shows the top-left of one
        // window-sized sheet.
        let sheet = el()
            .key("paper-grain-sheet")
            .pin(Some(0.0), Some(0.0), None, None)
            .w(window_width)
            .h(window_height)
            .pixels_fit(mask.pixels(), SurfaceFit::Fill)
            .pixels_tint(blended_shadow(appearance, surface));
        el().key("paper-grain")
            .pin(Some(inset), Some(inset), Some(inset), Some(inset))
            .clip_rounded((radius - inset).max(0.0))
            .child(sheet)
    }
}

thread_local! {
    /// The installed sheets (`--paper-key`), set once by setup.
    static INSTALLED: RefCell<Option<Paper>> = const { RefCell::new(None) };
    /// The window's size in points (`--ui-vw`, `--ui-vh`), set by every frame's view.
    static WINDOW: Cell<[f32; 2]> = const { Cell::new([960.0, 680.0]) };
}

/// Makes `paper` the grain every surface draws with [`key_grain`].
pub fn install(paper: &Paper) {
    INSTALLED.with(|installed| *installed.borrow_mut() = Some(paper.clone()));
}

/// The window's size this frame, which the grain is sized to.
pub fn set_window(size: [f32; 2]) {
    WINDOW.with(|window| window.set(size));
}

/// The card stock's grain over a surface of colour `surface`, as a layer
/// covering its parent: put it first, behind the surface's content. `inset`
/// keeps it inside a border (`background-clip: padding-box`) and `radius` is
/// the surface's corner radius. Nothing until setup has installed the paper.
pub fn key_grain(appearance: Appearance, surface: Color, inset: f32, radius: f32) -> Option<El> {
    INSTALLED.with(|installed| {
        installed
            .borrow()
            .as_ref()
            .map(|paper| paper.key_grain(appearance, surface, inset, radius))
    })
}

/// The grain's shadow blended into `surface` as the Svelte app blends it:
/// `multiply` in light, `screen` in dark, in sRGB.
pub fn blended_shadow(appearance: Appearance, surface: Color) -> Color {
    let [r, g, b, _] = srgb(surface);
    let blend = |surface: f32, shadow: f32| match appearance {
        Appearance::Light => surface * shadow,
        Appearance::Dark => 1.0 - (1.0 - surface) * (1.0 - shadow),
    };
    let shadow = srgb(c(match appearance {
        Appearance::Light => KEY_SHADOW_LIGHT,
        Appearance::Dark => KEY_SHADOW_DARK,
    }));
    from_srgb([
        blend(r, shadow[0]),
        blend(g, shadow[1]),
        blend(b, shadow[2]),
        1.0,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_card_stock_takes_the_light_shadow_and_black_the_dark_one() {
        // Multiplying white, or screening black, leaves the shadow itself.
        let light = srgb(blended_shadow(Appearance::Light, Color::WHITE));
        let dark = srgb(blended_shadow(Appearance::Dark, Color::BLACK));
        assert!((light[1] * 255.0 - 217.0).abs() < 0.01, "{light:?}");
        assert!((dark[1] * 255.0 - 29.0).abs() < 0.01, "{dark:?}");
    }
}
