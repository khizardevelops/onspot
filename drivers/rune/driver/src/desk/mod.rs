// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Svelte app's look, for Rune: its tokens (app.css), relief scale
//! (relief.css), faces, paper and tape. Screens are built from these, so a
//! value is set once, here, under the name the Svelte stylesheets use.

pub mod controls;
pub mod fonts;
pub mod lucide;
pub mod palette;
pub mod paper;
pub mod relief;
pub mod tape;

pub use palette::{Accent, Appearance, Palette};
pub use paper::Paper;
pub use relief::Relief;
