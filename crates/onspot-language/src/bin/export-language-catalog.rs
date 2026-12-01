// SPDX-License-Identifier: AGPL-3.0-or-later

//! Prints the expanded language catalog so scripts can regenerate the driver
//! TypeScript registry and the legacy `languages.json` from one Rust source.
//!
//!   cargo run -p onspot-language --bin export-language-catalog             expanded catalog as JSON
//!   cargo run -p onspot-language --bin export-language-catalog -- --legacy  legacy `languages.json` view

fn main() {
    if std::env::args().any(|arg| arg == "--legacy") {
        print!("{}", onspot_language::legacy_catalog_json());
        return;
    }
    let catalog = onspot_language::catalog();
    print!(
        "{}",
        serde_json::to_string(catalog).expect("the expanded catalog serializes")
    );
}
