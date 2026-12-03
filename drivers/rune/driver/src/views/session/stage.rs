// SPDX-License-Identifier: AGPL-3.0-or-later

//! The stage (`.practice-stage` in PracticeScreen.svelte): the mode's glare
//! on the page's paper, the bar, its notices, and the stack of takes, or what
//! to do on a new session's empty stage. On phones the bar sits at the
//! bottom, under the thumb, with the notices just above it.

mod ambience;
mod notices;

use rune::{Align, El, TextStyle, col, text};

use super::{Viewport, bar, card_stack, stage_width};
use crate::app::State;
use crate::desk::palette::Accent;
use crate::theme::Theme;

/// What paints over what (`z-index`): the bar over the notices over the takes.
const BAR_LAYER: i16 = 20;
const NOTICES_LAYER: i16 = 15;
const TAKES_LAYER: i16 = 10;

/// The empty stage's words (`.empty-title`: 15px, 500, 1.4 lines;
/// `.empty-line`: 14px muted on 1.45 lines, 4px under it), at most 24rem
/// wide, lifted off the bottom (`px-8 pb-12`).
const EMPTY_TITLE: TextStyle = TextStyle::new(15.0, 500.0).lh(21.0);
const EMPTY_LINE: TextStyle = TextStyle::new(14.0, 400.0).lh(20.3);
const EMPTY_LINE_GAP: f32 = 4.0;
const EMPTY_MAX_WIDTH: f32 = 384.0;
const EMPTY_PADDING_X: f32 = 32.0;
const EMPTY_PADDING_BOTTOM: f32 = 48.0;

pub fn view(state: &State, theme: &Theme, viewport: &Viewport) -> El {
    let space = bar::bar_space(state, viewport);
    let exam = state.accent() == Accent::Exam;
    let size = [stage_width(state, viewport), viewport.window[1]];

    let header = bar::view(state, theme, viewport).paint_order(BAR_LAYER);
    let notices = notices::strip(state, theme, space).map(|strip| strip.paint_order(NOTICES_LAYER));
    let takes = takes(state, theme, viewport).paint_order(TAKES_LAYER);

    let stage = col()
        .key("practice-stage")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .clip_soft(0.0)
        .child(ambience::layer(theme, exam, size));
    let stage = ambience::wash(stage, theme, exam, size);
    if space.phone {
        stage.child(takes).children(notices).child(header)
    } else {
        stage.child(header).children(notices).child(takes)
    }
}

/// The stack of takes, with what to do over it while there are none.
fn takes(state: &State, theme: &Theme, viewport: &Viewport) -> El {
    let empty = state
        .practice
        .as_ref()
        .is_some_and(|practice| practice.attempts.is_empty());

    col()
        .key("takes")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(card_stack::view(state, theme, viewport))
        .children(empty.then(|| empty_stage(theme)))
}

/// A new session's empty stage: what to do, in a line, where the first take
/// will land. It lets presses through to the page.
fn empty_stage(theme: &Theme) -> El {
    let palette = &theme.palette;
    let words = col()
        .key("words")
        .max_w(EMPTY_MAX_WIDTH)
        .items_center()
        .child(
            text("Answer the prompt out loud")
                .key("empty-title")
                .font(EMPTY_TITLE)
                .color(palette.foreground)
                .align(Align::Center)
                .wrap(),
        )
        .child(
            text("Each take lands here, with its corrections marked in your words.")
                .key("empty-line")
                .font(EMPTY_LINE)
                .color(palette.muted_foreground)
                .align(Align::Center)
                .wrap()
                .mt(EMPTY_LINE_GAP),
        );

    col()
        .key("empty-stage")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .px(EMPTY_PADDING_X)
        .pb(EMPTY_PADDING_BOTTOM)
        .child(words)
}
