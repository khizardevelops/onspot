// SPDX-License-Identifier: AGPL-3.0-or-later

//! The index card's paper (`.attempt-card` in AttemptCard.svelte): warm card
//! stock with the app's paper grain, nearly square corners, a red rule under
//! the header, faint blue lines below it, and edges a little darker with age.
//! The lines are on the card's body, so they scroll with a long take's text.

use rune::{Color, El, Shape, canvas_with, el};

use crate::desk::palette::{Appearance, c, rgba};
use crate::desk::paper;
use crate::desk::relief::inset;

/// `--attempt-radius`: index cards have nearly square corners.
pub const CARD_RADIUS: f32 = 6.0;

/// `border: 1px solid transparent`: a clear pixel round the paper, inside the card's box.
pub const PAPER_MARGIN: f32 = 1.0;

/// The paper's own corner radius, inside that margin.
const PAPER_RADIUS: f32 = CARD_RADIUS - PAPER_MARGIN;

/// `--rule-gap: 1.75rem`: the distance between the ruled lines.
pub const RULE_GAP: f32 = 28.0;

/// Each ruled line's thickness (`calc(var(--rule-gap) - 1px)` to the gap).
const RULE_THICKNESS: f32 = 1.0;

/// `inset 0 0 36px var(--index-edge)`: how far the aged edges reach in.
const EDGE_BLUR: f32 = 36.0;

/// The red rule under the header (`border-bottom: 1.5px`).
pub const RED_RULE_WIDTH: f32 = 1.5;

/// The card's inks (`--index-*` in AttemptCard.svelte). They are the card's
/// own, not the app's tokens, and the same in both session modes.
#[derive(Clone, Copy, Debug)]
pub struct IndexInk {
    /// `--index-card`: the card stock.
    pub card: Color,
    /// `--index-hairline`: the paper's edge.
    pub hairline: Color,
    /// `--index-edge`: the aged edges.
    pub edge: Color,
    /// `--index-rule`: the faint blue lines.
    pub rule: Color,
    /// `--index-red-rule`: the margin rule under the header.
    pub red_rule: Color,
    /// `--index-highlight`: the lit top edge (dark only, where a shadow cannot show).
    pub highlight: Color,
}

impl IndexInk {
    pub fn new(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self {
                card: c("#fffdf7"),
                hairline: rgba(120, 100, 70, 0.14),
                edge: rgba(139, 100, 50, 0.07),
                rule: rgba(110, 140, 185, 0.17),
                red_rule: rgba(214, 88, 80, 0.5),
                highlight: Color::TRANSPARENT,
            },
            Appearance::Dark => Self {
                card: c("#2b2721"),
                hairline: rgba(255, 240, 215, 0.13),
                edge: rgba(0, 0, 0, 0.45),
                rule: rgba(170, 190, 225, 0.11),
                red_rule: rgba(232, 120, 108, 0.55),
                highlight: rgba(255, 245, 225, 0.1),
            },
        }
    }
}

/// The card stock behind the card's content: its colour with the paper
/// grain over it, then the lit top edge, the hairline and the aged edges
/// (CSS paints inset shadows over the background image, under the content).
/// Both layers cover the card inside its clear margin.
pub fn stock(appearance: Appearance, ink: IndexInk) -> [El; 2] {
    let pin = Some(PAPER_MARGIN);

    let mut fill = el()
        .key("index-card-stock")
        .pin(pin, pin, pin, pin)
        .radius(PAPER_RADIUS)
        .fill(ink.card);
    if let Some(grain) = paper::key_grain(appearance, ink.card, 0.0, PAPER_RADIUS) {
        fill = fill.child(grain);
    }

    let edges = el()
        .key("index-card-edges")
        .pin(pin, pin, pin, pin)
        .radius(PAPER_RADIUS)
        .box_shadow(inset(0.0, 1.0, 0.0, 0.0, ink.highlight))
        .box_shadow(inset(0.0, 0.0, 0.0, 1.0, ink.hairline))
        .box_shadow(inset(0.0, 0.0, EDGE_BLUR, 0.0, ink.edge));

    [fill, edges]
}

/// The faint blue lines across the card's body, behind its text: one at the
/// foot of every [`RULE_GAP`], from the body's top (`.index-card-lines`).
pub fn ruled_lines(ink: IndexInk) -> El {
    canvas_with(move |[width, height], scale| {
        // Whole device pixels keep a 1px line crisp, as the browser draws it.
        let snap = |y: f32| (y * scale).round() / scale;
        let mut lines = Shape::new();
        let mut line_bottom = RULE_GAP;
        while line_bottom <= height {
            let bottom = snap(line_bottom);
            let top = bottom - RULE_THICKNESS;
            lines = lines.fill(
                vec![[0.0, top], [width, top], [width, bottom], [0.0, bottom]],
                ink.rule,
            );
            line_bottom += RULE_GAP;
        }
        lines
    })
    .key("index-card-lines")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
}
