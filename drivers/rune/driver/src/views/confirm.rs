// SPDX-License-Identifier: AGPL-3.0-or-later

//! A question that must be answered before something happens
//! (`lib/components/ConfirmDialog.svelte` on `ui/Dialog.svelte`): a sheet of
//! card over a dimmed page with the question, what answering yes will do,
//! and the two answers. Every confirm in onspot reads and answers alike.
//!
//! Escape, a press on the dimmed page and the safe answer all cancel.

use std::rc::Rc;

use rune::{Curve, Easing, El, TextStyle, Transition, Tx, col, el, row, text};

use crate::app::State;
use crate::desk::controls::{Key, KeyVariant};
use crate::theme::{Theme, radius};

/// The dialog's width (`.confirm-dialog { width: min(24rem, 100vw - 3rem) }`).
const WIDTH: f32 = 384.0;
const WINDOW_MARGIN: f32 = 48.0;

/// Around the dialog's content (`.dialog { padding: 0.625rem 1rem }`, then
/// the form's own `padding: 0.25rem`).
const DIALOG_PADDING: [f32; 2] = [10.0, 16.0];
const FORM_PADDING: f32 = 4.0;

/// Between the window's edge and the dialog (`.dialog-positioner { padding: 1rem }`).
const POSITIONER_PADDING: f32 = 16.0;

/// The question (`h2.confirm-title`: 16px, 500, 24px lines).
const TITLE: TextStyle = TextStyle::new(16.0, 500.0).lh(24.0);

/// What will happen (`.confirm-description`: 14px on 20px lines, muted, 4px under the title).
const DESCRIPTION: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);
const DESCRIPTION_GAP: f32 = 4.0;

/// The answers (`.confirm-actions`: 8px apart, 20px under the text, at the end).
const ACTIONS_GAP: f32 = 8.0;
const ACTIONS_MARGIN_TOP: f32 = 20.0;

/// The dialog grows in from 96% and fades (`dialog-in` over
/// `--motion-dialog-in` on the quart ease-out), and fades out over
/// `--motion-dialog-out` on `--motion-ease-in`.
const START_SCALE: f32 = 0.96;
const OPEN: Curve = Curve::tween(0.16, Easing::cubic(0.25, 1.0, 0.5, 1.0));
const CLOSE: Curve = Curve::tween(0.1, Easing::cubic(0.3, 0.0, 1.0, 1.0));

/// What an answer does.
type Answer = Rc<dyn Fn(&mut State, &mut Tx)>;

/// The confirming answer's colour (`tone`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ConfirmTone {
    #[default]
    Primary,
    /// The action removes or replaces something the learner made.
    Destructive,
}

/// A confirm being described; `build` mounts it into the root's overlays.
pub struct ConfirmDialog {
    key: &'static str,
    title: String,
    description: Option<String>,
    cancel_label: String,
    confirm_label: String,
    tone: ConfirmTone,
    on_confirm: Answer,
    on_cancel: Answer,
}

impl ConfirmDialog {
    /// The question `title`, answered yes by `confirm_label`, which runs `on_confirm`.
    pub fn new(
        key: &'static str,
        title: impl Into<String>,
        confirm_label: impl Into<String>,
        on_confirm: impl Fn(&mut State, &mut Tx) + 'static,
    ) -> Self {
        Self {
            key,
            title: title.into(),
            description: None,
            cancel_label: String::from("Cancel"),
            confirm_label: confirm_label.into(),
            tone: ConfirmTone::Primary,
            on_confirm: Rc::new(on_confirm),
            on_cancel: Rc::new(|_: &mut State, _: &mut Tx| {}),
        }
    }

    /// What answering yes will do, in a sentence or two.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The safe answer, e.g. "Keep session".
    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    pub fn tone(mut self, tone: ConfirmTone) -> Self {
        self.tone = tone;
        self
    }

    /// Runs on any cancel: the safe answer, Escape or the dimmed page.
    pub fn on_cancel(mut self, on_cancel: impl Fn(&mut State, &mut Tx) + 'static) -> Self {
        self.on_cancel = Rc::new(on_cancel);
        self
    }

    /// Mounts the dimmed page and the dialog over it, in a window
    /// `window_width` points wide.
    pub fn build(self, theme: &Theme, window_width: f32, layer: &mut Vec<El>) {
        let key = self.key;
        layer.push(backdrop(theme, key));

        let panel = self.panel(theme, window_width);
        layer.push(
            col()
                .key(format!("{key}-positioner"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .padding(POSITIONER_PADDING)
                .center()
                .child(panel),
        );
    }

    /// The sheet of card: the question, what will happen, and the answers.
    fn panel(self, theme: &Theme, window_width: f32) -> El {
        let palette = &theme.palette;
        let width = WIDTH.min(window_width - WINDOW_MARGIN);
        let [padding_y, padding_x] = DIALOG_PADDING;

        let mut form = col().key("form").w(width).padding(FORM_PADDING).child(
            text(self.title.clone())
                .key("title")
                .font(TITLE)
                .color(palette.foreground)
                .wrap()
                .w_full()
                .role("heading"),
        );
        if let Some(description) = &self.description {
            form = form.child(
                text(description.as_str())
                    .key("description")
                    .font(DESCRIPTION)
                    .color(palette.muted_foreground)
                    .wrap()
                    .w_full()
                    .mt(DESCRIPTION_GAP),
            );
        }
        form = form.child(self.answers(theme));

        let cancel = self.on_cancel.clone();
        let mut panel = col()
            .key(format!("{}-dialog", self.key))
            .role("dialog")
            .label(self.title.clone())
            .description(self.description.clone().unwrap_or_default())
            .max_w(window_width - 2.0 * POSITIONER_PADDING)
            .shrink()
            .min_h(0.0)
            .py(padding_y)
            .px(padding_x)
            .radius(radius::DIALOG)
            .fill(palette.card)
            .modal_tx(true, move |state: &mut State, tx: &mut Tx| {
                cancel(state, tx)
            })
            .transition(Transition::scale(START_SCALE).combined(Transition::opacity()))
            .transition_motion(OPEN, CLOSE)
            .child(form);
        for shadow in &theme.relief.float {
            panel = panel.box_shadow(*shadow);
        }
        panel
    }

    /// Cancel, then the answer that acts (`.confirm-actions`).
    fn answers(&self, theme: &Theme) -> El {
        let cancel = self.on_cancel.clone();
        let confirm = self.on_confirm.clone();
        let confirm_variant = match self.tone {
            ConfirmTone::Primary => KeyVariant::Primary,
            ConfirmTone::Destructive => KeyVariant::Destructive,
        };

        row()
            .key("answers")
            .w_full()
            .justify_end()
            .gap(ACTIONS_GAP)
            .mt(ACTIONS_MARGIN_TOP)
            .child(
                Key::new(KeyVariant::Key)
                    .label(self.cancel_label.clone())
                    .build_tx(theme, move |state: &mut State, tx: &mut Tx| {
                        cancel(state, tx)
                    })
                    .key("cancel"),
            )
            .child(
                Key::new(confirm_variant)
                    .label(self.confirm_label.clone())
                    .build_tx(theme, move |state: &mut State, tx: &mut Tx| {
                        confirm(state, tx)
                    })
                    .key("confirm"),
            )
    }
}

/// The dimmed page under the dialog (`.dialog-backdrop`), fading with it.
fn backdrop(theme: &Theme, key: &str) -> El {
    el().key(format!("{key}-backdrop"))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(theme.palette.dialog_backdrop)
        .transition(Transition::opacity())
        .transition_motion(OPEN, CLOSE)
        .a11y_hidden()
}
