// SPDX-License-Identifier: AGPL-3.0-or-later

//! A choice of one value from a few, side by side
//! (`lib/components/ui/SegmentedControl.svelte`: Exam / Casual / Free Flow):
//! a recessed tray with the chosen option a raised key in it, its label in
//! the option's own tone. The key slides to a new choice.

use std::rc::Rc;

use rune::{Anim, Color, Curve, Easing, El, TextStyle, el, row, text};

use crate::app::State;
use crate::desk::controls::{ink_hover, touch_controls};
use crate::theme::{Theme, radius};

/// The tray's height (`--segment-height` by `data-size`; a medium tray is
/// 36px on phones), and the touch floor under a finger (`--touch-target`).
const SMALL_HEIGHT: f32 = 32.0;
const MEDIUM_HEIGHT: f32 = 40.0;
const PHONE_MEDIUM_HEIGHT: f32 = 36.0;
const TOUCH_TARGET: f32 = 36.0;

/// Around the options, and between them (`padding: 3px; gap: 2px`).
const TRAY_PADDING: f32 = 3.0;
const OPTION_GAP: f32 = 2.0;

/// An option's side padding (`padding: 0 12px`; 9px on phones).
const OPTION_PADDING_X: f32 = 12.0;
const PHONE_OPTION_PADDING_X: f32 = 9.0;

/// An option's label (`font-size: 0.8125rem; font-weight: 500`).
const LABEL: TextStyle = TextStyle::new(13.0, 500.0);

/// The chosen key slides to a new choice over `--motion-slide` on `--motion-ease-out`.
const SLIDE: Curve = Curve::tween(0.12, Easing::cubic(0.2, 0.0, 0.0, 1.0));

/// The edge around the chosen key (`border: 1px solid var(--key-line)`).
const KEY_EDGE: f32 = 1.0;

/// The chosen option's label colour (`SegmentOption.tone`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SegmentTone {
    /// The page's ink.
    #[default]
    Neutral,
    /// The accent.
    Brand,
    /// The red pen (Exam).
    Error,
}

/// One option.
#[derive(Clone, Copy, Debug)]
pub struct SegmentOption {
    pub value: &'static str,
    pub label: &'static str,
    pub tone: SegmentTone,
}

/// The tray's size (`size`; Svelte's `lg` has no use here yet).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SegmentSize {
    Small,
    #[default]
    Medium,
}

/// What choosing an option does, given its value.
type Choose = Rc<dyn Fn(&mut State, &'static str)>;

/// A segmented control being described; `build` draws it.
pub struct SegmentedControl<'a> {
    key: &'static str,
    /// What a screen reader calls the group (`ariaLabel`).
    label: &'static str,
    options: &'a [SegmentOption],
    value: &'a str,
    size: SegmentSize,
    phone: bool,
}

impl<'a> SegmentedControl<'a> {
    /// The group keyed `key`, named `label`, choosing among `options`, `value` chosen.
    pub fn new(
        key: &'static str,
        label: &'static str,
        options: &'a [SegmentOption],
        value: &'a str,
    ) -> Self {
        Self {
            key,
            label,
            options,
            value,
            size: SegmentSize::Medium,
            phone: false,
        }
    }

    pub fn size(mut self, size: SegmentSize) -> Self {
        self.size = size;
        self
    }

    /// Drawn in a phone-wide window (`@media (max-width: 640px)`).
    pub fn phone(mut self, phone: bool) -> Self {
        self.phone = phone;
        self
    }

    /// Draws the tray; `choose` runs with the value of an option pressed
    /// other than the current one.
    pub fn build(self, theme: &Theme, choose: impl Fn(&mut State, &'static str) + 'static) -> El {
        let choose: Choose = Rc::new(choose);
        let mut tray = row()
            .key(self.key)
            .role("radiogroup")
            .label(self.label)
            .focus_group()
            .items_stretch()
            .h(self.height())
            .gap(OPTION_GAP)
            .padding(TRAY_PADDING)
            .radius(radius::CONTROL)
            .fill(theme.palette.well);
        if touch_controls() {
            tray = tray.min_h(TOUCH_TARGET);
        }
        for shadow in &theme.relief.inset_2 {
            tray = tray.box_shadow(*shadow);
        }

        for option in self.options {
            tray = tray.child(self.option(theme, option, choose.clone()));
        }
        tray
    }

    /// `--segment-height`: a small tray keeps its height on phones.
    fn height(&self) -> f32 {
        match self.size {
            SegmentSize::Small => SMALL_HEIGHT,
            SegmentSize::Medium if self.phone => PHONE_MEDIUM_HEIGHT,
            SegmentSize::Medium => MEDIUM_HEIGHT,
        }
    }

    /// One option: its label, over the chosen key when it is the choice.
    fn option(&self, theme: &Theme, option: &SegmentOption, choose: Choose) -> El {
        let palette = &theme.palette;
        let checked = option.value == self.value;
        let padding_x = if self.phone {
            PHONE_OPTION_PADDING_X
        } else {
            OPTION_PADDING_X
        };
        let ink = if checked {
            tone_ink(theme, option.tone)
        } else {
            palette.muted_foreground
        };

        let mut label = text(option.label)
            .key("label")
            .font(LABEL)
            .color(ink)
            .nowrap();
        if !checked {
            label = label.group_color(ink_hover(theme, ink));
        }

        let mut drawn = row()
            .key(format!("{}-{}", self.key, option.value))
            .role("radio")
            .label(option.label)
            .checked(checked)
            .center()
            .px(padding_x)
            .radius(radius::TAG);
        if checked {
            drawn = drawn.child(self.chosen_key(theme));
        }
        drawn = drawn.child(label);

        let value = option.value;
        drawn = drawn
            .hover_group()
            .hover_motion(Anim::INSTANT, Anim::INSTANT);
        if checked {
            drawn
        } else {
            drawn.on_press(move |state: &mut State| choose(state, value))
        }
    }

    /// The raised key under the chosen option (`.ui-segmented-indicator`),
    /// one element that flies from the old choice to the new.
    fn chosen_key(&self, theme: &Theme) -> El {
        let palette = &theme.palette;
        let mut key = el()
            .key("indicator")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(radius::TAG)
            .fill(palette.key)
            .border(KEY_EDGE, palette.key_line)
            .matched(format!("{}-indicator", self.key))
            .matched_motion(SLIDE)
            .a11y_hidden();
        for shadow in &theme.relief.raised_2 {
            key = key.box_shadow(*shadow);
        }
        key
    }
}

/// The chosen option's ink by its tone.
fn tone_ink(theme: &Theme, tone: SegmentTone) -> Color {
    let palette = &theme.palette;
    match tone {
        SegmentTone::Neutral => palette.foreground,
        SegmentTone::Brand => palette.primary,
        SegmentTone::Error => palette.error,
    }
}
