// SPDX-License-Identifier: AGPL-3.0-or-later

//! The browser entry: Rune mounts its canvas and the app boots the page's core.
//!
//! R5 is being wired here; the native driver is unchanged.

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    rune::run(crate::app::spec());
}
