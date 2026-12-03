// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Practice screen as the Svelte app lays it out (`PracticeScreen.svelte`):
//! the stage, with the bar across its top and the takes as a stack of index
//! cards under it, and the Feedback notebook in a column beside it.
//!
//! Each part is ported from its Svelte component, named in its module.

pub mod attempt;
pub mod attempt_card;
pub mod bar;
pub mod card_stack;
pub mod feedback;
pub mod stage;
pub mod timeline;

use rune::{El, col, row};

use crate::app::State;
use crate::theme::Theme;

/// What the screen remembers between frames that the core does not: which
/// sections are folded, what is being compared. Each part keeps its own.
#[derive(Default, Debug)]
pub struct SessionUi {
    /// The attempt cards' (`attempt_card::CardsUi`).
    pub cards: attempt_card::CardsUi,
    /// The Feedback notebook's (`feedback::FeedbackUi`).
    pub feedback: feedback::FeedbackUi,
    /// The stack's (`card_stack::StackUi`).
    pub stack: card_stack::StackUi,
    /// The paper timeline's (`timeline::TimelineUi`).
    pub timeline: timeline::TimelineUi,
}

/// The sizes the screen's layout depends on, as the last frame laid them out.
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    /// The window, in points.
    pub window: [f32; 2],
    /// The attempt stack's scroll viewport; `None` before its first layout.
    pub stage: Option<[f32; 2]>,
}

impl Viewport {
    /// The bar's height, for the stage's height before its first layout.
    const BAR_HEIGHT: f32 = 65.0;

    /// A phone's window (`@media (max-width: 640px)`).
    pub fn is_phone(&self) -> bool {
        self.window[0] <= PHONE_WIDTH
    }

    /// The attempt stack's height.
    pub fn stage_height(&self) -> f32 {
        self.stage
            .map_or(self.window[1] - Self::BAR_HEIGHT, |[_, height]| height)
    }
}

/// Up to this window width the screen is laid out for a phone.
pub const PHONE_WIDTH: f32 = 640.0;

/// The stage's width: the window, less the Feedback notebook's column
/// while it stands open beside the stage.
pub fn stage_width(state: &State, viewport: &Viewport) -> f32 {
    let window = viewport.window;
    let beside = feedback::Placement::for_window(window) == feedback::Placement::Sidebar
        && feedback::is_open(state, window);
    if beside {
        window[0] - feedback_width(window[0])
    } else {
        window[0]
    }
}

/// The Feedback column's width: `clamp(330px, 31vw, 440px)`.
pub fn feedback_width(window_width: f32) -> f32 {
    const MIN: f32 = 330.0;
    const MAX: f32 = 440.0;
    const SHARE_OF_WINDOW: f32 = 0.31;
    (window_width * SHARE_OF_WINDOW).clamp(MIN, MAX)
}

/// The stage, and the Feedback notebook where the window has room for it:
/// a column beside the stage, a panel under it (tablets) or a sheet over the
/// page (phones); closed, its bookmark brings it back.
pub fn view(state: &State, theme: &Theme, viewport: &Viewport) -> El {
    let window = viewport.window;
    let stage = stage::view(state, theme, viewport);
    let grid = match feedback::Placement::for_window(window) {
        feedback::Placement::Sidebar => row().child(stage).children(
            feedback::is_open(state, window)
                .then(|| feedback::column(state, theme, feedback_width(window[0]))),
        ),
        feedback::Placement::Below => col()
            .child(stage)
            .children(feedback::below(state, theme, window)),
        feedback::Placement::Sheet => col()
            .child(stage)
            .children(feedback::sheet(state, theme, window)),
    };
    grid.key("practice-grid")
        .w_full()
        .h_full()
        .children(feedback::bookmark(state, theme, window))
}
