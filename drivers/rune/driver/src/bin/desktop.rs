// SPDX-License-Identifier: AGPL-3.0-or-later

//! onspot's native desktop app on Rune.
//!
//! In a window it opens the Tauri app's `onspot.db` (or `--db PATH`, or
//! `ONSPOT_DB`). Rune's headless flags render without a window over an
//! in-memory database:
//!
//! ```sh
//! onspot-rune --snap snapshots/settings.png --scene settings
//! onspot-rune --tree snapshots/settings.json --scene settings
//! ```

#![forbid(unsafe_code)]

fn main() {
    rune::run(onspot_rune_driver::app::spec());
}
