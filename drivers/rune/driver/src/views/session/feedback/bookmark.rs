// SPDX-License-Identifier: AGPL-3.0-or-later

//! The bookmark that reopens a closed notebook (`.feedback-bookmark` in
//! PracticeScreen.svelte): a manila card-stock tab at the window's right
//! edge with the take's error count written on it in red pencil (graphite
//! green when the take is clean). Phones open Feedback from the bar instead.

use std::f32::consts::PI;

use rune::{
    Color, Curve, Easing, El, Live, Shadow, Shape, TextStyle, Transition, canvas_with, col, el,
    icon, text,
};

use super::{Placement, error_count, is_open};
use crate::app::State;
use crate::desk::lucide;
use crate::desk::palette::{c, rgba};
use crate::desk::relief::drop;
use crate::theme::Theme;

/// `top: 68px; right: 0`, a tab 32 x 50 with 3px of padding on the right.
const TOP: f32 = 68.0;
const WIDTH: f32 = 32.0;
const HEIGHT: f32 = 50.0;
const PADDING_RIGHT: f32 = 3.0;
const CONTENT_GAP: f32 = 1.0;
const ICON_SIZE: f32 = 12.0;
/// `.tab-count`: printed, not handwritten: 12px mono 600, tabular.
const COUNT: TextStyle = TextStyle::new(12.0, 600.0)
    .family(rune::Family::Mono)
    .lh(12.0)
    .features("'tnum' 1");

/// The deckled outer edge (`clip-path`): its points as (px from the left,
/// share of the height), clockwise from the top of the straight edge 4px in.
const DECKLE_DEPTH: f32 = 4.0;
const DECKLE: [(f32, f32); 12] = [
    (2.0, 0.94),
    (3.0, 0.87),
    (0.0, 0.80),
    (2.0, 0.72),
    (1.0, 0.64),
    (3.0, 0.56),
    (0.0, 0.48),
    (2.0, 0.40),
    (1.0, 0.32),
    (3.0, 0.24),
    (0.0, 0.16),
    (2.0, 0.08),
];

/// Coming out waits for the sidebar to start leaving and overshoots a
/// little (`260ms cubic-bezier(0.34, 1.45, 0.64, 1) 100ms`); tucking in is
/// quick (`140ms cubic-bezier(0.4, 0, 1, 1)`), from 105% of its width.
const COME_OUT: Curve = Curve::tween(0.26, Easing::cubic(0.34, 1.45, 0.64, 1.0));
const COME_OUT_DELAY: f32 = 0.1;
const TUCK_IN: Curve = Curve::tween(0.14, Easing::cubic(0.4, 0.0, 1.0, 1.0));
const TUCKED_SHARE: f32 = 1.05;
/// Hovered, it pops out 3px more (`0.18s cubic-bezier(0.22, 1, 0.36, 1)`).
const HOVER_NUDGE: f32 = 3.0;
const HOVER_MOVE: Curve = Curve::tween(0.18, Easing::cubic(0.22, 1.0, 0.36, 1.0));

/// The manila stock for one appearance.
struct Manila {
    stock: Color,
    glow: Color,
    shade: Color,
    fold_shade: Color,
    crease_light: Color,
    crease_dark: Color,
    pencil: Color,
    icon_opacity: f32,
}

impl Manila {
    fn new(theme: &Theme, clean: bool) -> Self {
        if theme.is_dark() {
            // Kraft stock dark enough for light pencil.
            Self {
                stock: c("#4f412b"),
                glow: rgba(255, 240, 210, 0.07),
                shade: rgba(0, 0, 0, 0.22),
                fold_shade: rgba(0, 0, 0, 0.4),
                crease_light: rgba(255, 240, 210, 0.06),
                crease_dark: rgba(0, 0, 0, 0.25),
                pencil: c(if clean { "#cdeee5" } else { "#ffd9cc" }),
                icon_opacity: 1.0,
            }
        } else {
            Self {
                stock: c("#e8d4a4"),
                glow: rgba(255, 252, 240, 0.45),
                shade: rgba(120, 85, 35, 0.18),
                fold_shade: rgba(105, 75, 30, 0.3),
                crease_light: rgba(255, 250, 235, 0.45),
                crease_dark: rgba(110, 80, 30, 0.22),
                pencil: c(if clean { "#2f5f57" } else { "#a3271b" }),
                icon_opacity: 0.75,
            }
        }
    }
}

/// The bookmark, over the right edge of a window `window` big, while the
/// notebook is closed and the window is not a phone's.
pub fn bookmark(state: &State, theme: &Theme, window: [f32; 2]) -> Option<El> {
    let placement = Placement::for_window(window);
    if placement == Placement::Sheet || is_open(state, window) {
        return None;
    }
    let errors = error_count(state);
    let manila = Manila::new(theme, errors == 0);

    let nudge = Live::new([0.0_f32, 0.0]);
    let hover_nudge = nudge.clone();
    let in_sidebar = placement == Placement::Sidebar;

    let mut tab = el()
        .key("feedback-bookmark")
        .pin(None, Some(TOP), Some(0.0), None)
        .w(WIDTH)
        .h(HEIGHT)
        .child(deckled_edge(manila.stock))
        .child(stock(&manila))
        .child(writing(&manila, errors))
        .role("button")
        .label(format!("Open feedback: {}", count_label(errors, "error")))
        .help("Open feedback")
        .on_press(move |state: &mut State| state.session.feedback.set_open(in_sidebar, true))
        .on_hover_change_any(move |hovered, _| {
            hover_nudge.set([if hovered { -HOVER_NUDGE } else { 0.0 }, 0.0]);
        })
        .live_offset(nudge.smooth_with(HOVER_MOVE))
        .transition(Transition::offset(WIDTH * TUCKED_SHARE, 0.0))
        .transition_motion(COME_OUT, TUCK_IN)
        .enter_delay(COME_OUT_DELAY);
    for shadow in shadows() {
        tab = tab.box_shadow(shadow);
    }
    Some(tab)
}

/// "1 error", "3 errors" (`countLabel`).
fn count_label(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("{count} {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

/// `drop-shadow(-1px 1px 1px rgb(60 40 15 / 0.35)) drop-shadow(-3px 5px 6px rgb(60 40 15 / 0.2))`,
/// cast by the tab's rectangle (Rune's shadows follow the box, not the
/// deckle). A filter's blur length is the Gaussian's standard deviation,
/// twice as soft as the same length on a box shadow.
fn shadows() -> [Shadow; 2] {
    const BOX_SHADOW_BLUR_PER_DEVIATION: f32 = 2.0;
    let filter = |x: f32, y: f32, blur: f32, color: Color| {
        drop(x, y, blur * BOX_SHADOW_BLUR_PER_DEVIATION, 0.0, color)
    };
    [
        filter(-1.0, 1.0, 1.0, rgba(60, 40, 15, 0.35)),
        filter(-3.0, 5.0, 6.0, rgba(60, 40, 15, 0.2)),
    ]
}

/// The torn outer 4px of the stock.
fn deckled_edge(stock: Color) -> El {
    canvas_with(move |[width, height], _scale| {
        let mut points = vec![[width, 0.0], [width, height]];
        points.extend(DECKLE.iter().map(|&(x, share)| [x, share * height]));
        Shape::new().fill(points, stock)
    })
    .key("deckle")
    .pin(Some(0.0), Some(0.0), None, Some(0.0))
    .w(DECKLE_DEPTH)
}

/// The stock right of the deckle: crumpled light and shade, one crease, and
/// a darker band on the right where it slides under the sidebar.
fn stock(manila: &Manila) -> El {
    // The CSS lays its gradients over the whole 32px tab; this body starts
    // 4px in, so centres move left by that much.
    let body_width = WIDTH - DECKLE_DEPTH;
    let across = |share_of_tab: f32| (share_of_tab * WIDTH - DECKLE_DEPTH) / body_width;
    let layer = |key: &'static str| {
        el().key(key)
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    };

    // radial-gradient(ellipse 70% 45% at 30% 22%, glow, transparent 70%)
    let glow = layer("glow").radial_gradient(
        [across(0.3), 0.22],
        [0.7 * WIDTH, 0.45 * HEIGHT],
        [(0.0, manila.glow), (0.7, manila.glow.alpha(0.0))],
    );
    // radial-gradient(ellipse 60% 40% at 70% 78%, shade, transparent 72%)
    let shade = layer("shade").radial_gradient(
        [across(0.7), 0.78],
        [0.6 * WIDTH, 0.4 * HEIGHT],
        [(0.0, manila.shade), (0.72, manila.shade.alpha(0.0))],
    );
    // linear-gradient(112deg, transparent 44%, light 47%, dark 49.5%, transparent 53%)
    let crease = layer("crease").linear_gradient(
        112.0_f32.to_radians(),
        [
            (0.44, manila.crease_light.alpha(0.0)),
            (0.47, manila.crease_light),
            (0.495, manila.crease_dark),
            (0.53, manila.crease_dark.alpha(0.0)),
        ],
    );
    // linear-gradient(270deg, fold-shade, transparent 7px)
    let fold = layer("fold").linear_gradient(
        3.0 * PI / 2.0,
        [
            (0.0, manila.fold_shade),
            (7.0 / body_width, manila.fold_shade.alpha(0.0)),
        ],
    );

    el().key("stock")
        .pin(Some(DECKLE_DEPTH), Some(0.0), Some(0.0), Some(0.0))
        .fill(manila.stock)
        .child(glow)
        .child(shade)
        .child(crease)
        .child(fold)
}

/// The icon over the count, in pencil.
fn writing(manila: &Manila, errors: usize) -> El {
    col()
        .key("tab-writing")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .pr(PADDING_RIGHT)
        .center()
        .gap(CONTENT_GAP)
        .child(
            icon(&lucide::MESSAGE_SQUARE_TEXT, ICON_SIZE)
                .key("icon")
                .color(manila.pencil)
                .opacity(manila.icon_opacity),
        )
        .child(
            text(errors.to_string())
                .key("count")
                .font(COUNT)
                .color(manila.pencil),
        )
}

#[cfg(test)]
mod tests {
    use super::count_label;

    #[test]
    fn counts_are_named_in_the_singular_or_plural() {
        assert_eq!(count_label(0, "error"), "0 errors");
        assert_eq!(count_label(1, "error"), "1 error");
        assert_eq!(count_label(2, "error"), "2 errors");
    }
}
