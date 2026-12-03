// SPDX-License-Identifier: AGPL-3.0-or-later

//! Masking tape: a translucent strip with torn ends, half on a card and half
//! on the desk (`.card-tape` in AttemptStream.svelte, `.masking-tape` in
//! app.css). CSS cuts the ends with a clip-path, which also cuts away the
//! strip's box-shadow; here the same outline is drawn as a path.

use rune::{Color, El, Shape, canvas_with, row};

/// The torn outline (`clip-path: polygon(...)`), as fractions of the strip.
const TORN_ENDS: [[f32; 2]; 14] = [
    [0.02, 0.00],
    [0.98, 0.02],
    [0.96, 0.18],
    [0.99, 0.34],
    [0.97, 0.52],
    [1.00, 0.70],
    [0.97, 0.86],
    [0.99, 1.00],
    [0.01, 0.98],
    [0.03, 0.82],
    [0.00, 0.66],
    [0.02, 0.48],
    [0.00, 0.32],
    [0.03, 0.16],
];

/// One strip of tape, `width` by `height` points, leaning `lean_degrees`
/// clockwise about its centre.
pub fn strip(key: &str, color: Color, width: f32, height: f32, lean_degrees: f32) -> El {
    canvas_with(move |[w, h], _scale| {
        let outline: Vec<[f32; 2]> = TORN_ENDS.iter().map(|[x, y]| [x * w, y * h]).collect();
        Shape::new().fill(outline, color)
    })
    .key(key)
    .w(width)
    .h(height)
    .rotate(lean_degrees.to_radians())
}

/// A strip centred across the top edge of its parent, `rise` points above it
/// (`top: -11px; left: 50%; transform: translateX(-50%) rotate(...)`). The
/// parent must be a positioned box the strip may draw outside of.
pub fn across_top_edge(strip: El, rise: f32) -> El {
    row()
        .key("tape-holder")
        .pin(Some(0.0), Some(-rise), Some(0.0), None)
        .justify_center()
        .child(strip)
}
