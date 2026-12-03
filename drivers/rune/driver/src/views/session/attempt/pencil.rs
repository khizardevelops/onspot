// SPDX-License-Identifier: AGPL-3.0-or-later

//! The card's pencil links (`.pencil-link` in app.css): small controls
//! written on the card in the accent's ink with a fine underline, such as
//! "Hide changes", "Whole text" and "Hide English".

use rune::{El, Span, TextStyle, el, rich};

use super::CardView;
use crate::app::State;

/// `font-size: 0.75rem; font-weight: 500; line-height: 1.2`.
const LINK_STYLE: TextStyle = TextStyle::new(12.0, 500.0).lh(14.4);

/// `padding: 0.25rem 0`.
const LINK_PADDING_Y: f32 = 4.0;

/// A pencil link reading `label`, running `on_press`. Svelte underlines it in
/// dots (solid under the pointer); Rune underlines are solid.
pub fn link(
    card: &CardView,
    key: &str,
    label: &str,
    accessible_name: &str,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let ink = card.theme.palette.brand;
    let underline = Span {
        underline: Some(ink),
        ..Span::new(0, label.len())
    };
    let words = rich(label, vec![underline])
        .font(LINK_STYLE)
        .color(ink)
        .nowrap();
    el().key(key)
        .py(LINK_PADDING_Y)
        .role("button")
        .label(accessible_name)
        .on_press(on_press)
        .child(words)
}
