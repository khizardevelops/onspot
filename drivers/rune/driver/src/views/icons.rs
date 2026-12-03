// SPDX-License-Identifier: AGPL-3.0-or-later

//! The few icons the driver draws itself, from Lucide (ISC), the set the
//! Svelte app uses through `@lucide/svelte`. They stroke in the element's
//! colour like rune-kit's own glyphs.

use rune::Icon;

/// Lucide's stroke style, around each icon's shapes.
macro_rules! lucide {
    ($name:literal, $shapes:literal) => {
        Icon {
            name: $name,
            view: 24.0,
            body: concat!(
                r#"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
                $shapes,
                "</g>"
            ),
        }
    };
}

pub static ZOOM_IN: Icon = lucide!(
    "onspot-zoom-in",
    r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/><path d="M11 8v6"/><path d="M8 11h6"/>"#
);

pub static ZOOM_OUT: Icon = lucide!(
    "onspot-zoom-out",
    r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/><path d="M8 11h6"/>"#
);

pub static ROTATE_CCW: Icon = lucide!(
    "onspot-rotate-ccw",
    r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>"#
);
