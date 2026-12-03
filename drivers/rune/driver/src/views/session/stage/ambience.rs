// SPDX-License-Identifier: AGPL-3.0-or-later

//! The mode's glow behind the stage (`.ambience` and `.ambient-*` in
//! PracticeScreen.svelte): three large soft colours, low on the page where
//! it shows under the cards, and a faint wash in the top corner. The
//! gradients are the blur; no filter is needed. Casual glows in the brand's
//! three inks, Exam in the red pen's, a little stronger, since red needs more
//! colour at the same alpha to read as bright as cyan.
//!
//! Svelte drifts the blobs over 38–52 s cycles, its clocks stepped twice a
//! second. Rune draws them still, at the pose those clocks start from.

use rune::{Color, El, el};

use crate::desk::palette::mix;
use crate::theme::Theme;

/// The blobs' own opacity (`.ambient { opacity: 0.5 }`).
const BLOB_OPACITY: f32 = 0.5;

/// The wash in the corner (`radial-gradient(circle at 8% 4%, …, transparent 28%)`).
const WASH_CENTRE: [f32; 2] = [0.08, 0.04];
const WASH_FADE: f32 = 0.28;

/// Which of the mode's inks a blob takes (`--glare-one` … `--glare-soft`).
#[derive(Clone, Copy)]
enum Ink {
    One,
    Two,
    Three,
    Soft,
}

/// One blob: where it sits in the stage (shares of its size), how big it
/// is, how strong its colour is in each mode, where it fades out, and the
/// pose its drift starts from.
struct Blob {
    key: &'static str,
    ink: Ink,
    /// `left` or `right`, as a share of the stage's width (one of the two).
    left: Option<f32>,
    right: Option<f32>,
    /// `bottom`, as a share of the stage's height.
    bottom: f32,
    /// Width and height (`24rem`, …).
    size: f32,
    /// `--glare-strength-*`: Casual's, then Exam's.
    strength: [f32; 2],
    /// Where the gradient reaches transparent (`transparent 68%`).
    fade: f32,
    /// The drift's starting pose: a shift in shares of the blob's own size
    /// (`translate3d(x%, y%, 0)`), and its scale. Each clock starts at its
    /// animation's delay, eased in and out.
    shift: [f32; 2],
    scale: f32,
}

const BLOBS: [Blob; 3] = [
    // `.ambient-one`: `glare-drift-one 38s`, from its first frame.
    Blob {
        key: "ambient-one",
        ink: Ink::One,
        left: None,
        right: Some(0.06),
        bottom: 0.02,
        size: 384.0,
        strength: [0.14, 0.22],
        fade: 0.68,
        shift: [0.0, 0.0],
        scale: 1.0,
    },
    // `.ambient-two`: `glare-drift-two 46s`, 12 s in.
    Blob {
        key: "ambient-two",
        ink: Ink::Two,
        left: Some(0.02),
        right: None,
        bottom: 0.16,
        size: 320.0,
        strength: [0.12, 0.18],
        fade: 0.68,
        shift: [0.043, -0.032],
        scale: 0.946,
    },
    // `.ambient-three`: `glare-drift-three 52s`, 20 s in.
    Blob {
        key: "ambient-three",
        ink: Ink::Three,
        left: Some(0.30),
        right: None,
        bottom: 0.06,
        size: 416.0,
        strength: [0.10, 0.16],
        fade: 0.70,
        shift: [-0.071, -0.045],
        scale: 1.089,
    },
];

/// The corner wash's strength (`--glare-strength-soft`): Casual's, then Exam's.
const WASH_STRENGTH: [f32; 2] = [0.10, 0.16];

/// The glow's layer, the size of the stage and clipped to it: its blobs
/// reach past the stage's edges, and the page must never pan sideways.
pub(super) fn layer(theme: &Theme, exam: bool, stage: [f32; 2]) -> El {
    let blobs = BLOBS.iter().map(|blob| blob_view(theme, exam, stage, blob));
    el().key("ambience")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .clip_soft(0.0)
        .a11y_hidden()
        .children(blobs)
}

/// Paints the stage's own faint wash in its top corner
/// (`.practice-stage { background: radial-gradient(circle at 8% 4%, …) }`).
pub(super) fn wash(stage_el: El, theme: &Theme, exam: bool, stage: [f32; 2]) -> El {
    let color = mix(
        Color::TRANSPARENT,
        ink(theme, exam, Ink::Soft),
        WASH_STRENGTH[usize::from(exam)],
    );
    // `circle` reaches the corner farthest from its centre.
    let [width, height] = stage;
    let reach = ((1.0 - WASH_CENTRE[0]) * width).hypot((1.0 - WASH_CENTRE[1]) * height);
    stage_el.radial_gradient(
        WASH_CENTRE,
        reach,
        [(0.0, color), (WASH_FADE, Color::TRANSPARENT)],
    )
}

fn blob_view(theme: &Theme, exam: bool, stage: [f32; 2], blob: &Blob) -> El {
    let [stage_width, stage_height] = stage;
    // `color-mix(in srgb, ink strength%, transparent)`, at the blob's half opacity.
    let strength = blob.strength[usize::from(exam)] * BLOB_OPACITY;
    let color = mix(Color::TRANSPARENT, ink(theme, exam, blob.ink), strength);
    // `circle` reaches the square's corners: half its diagonal.
    let reach = blob.size * std::f32::consts::FRAC_1_SQRT_2;

    el().key(blob.key)
        .pin(
            blob.left.map(|share| share * stage_width),
            None,
            blob.right.map(|share| share * stage_width),
            Some(blob.bottom * stage_height),
        )
        .w(blob.size)
        .h(blob.size)
        .radial_gradient(
            [0.5, 0.5],
            reach,
            [(0.0, color), (blob.fade, Color::TRANSPARENT)],
        )
        .offset(blob.shift[0] * blob.size, blob.shift[1] * blob.size)
        .scale(blob.scale)
}

/// The mode's ink for one blob (`data-glare`).
fn ink(theme: &Theme, exam: bool, which: Ink) -> Color {
    let palette = &theme.palette;
    match (exam, which) {
        (false, Ink::One) => palette.brand,
        (false, Ink::Two | Ink::Soft) => palette.brand_2,
        (false, Ink::Three) => palette.brand_3,
        (true, Ink::Two) => palette.destructive,
        (true, _) => palette.error,
    }
}
