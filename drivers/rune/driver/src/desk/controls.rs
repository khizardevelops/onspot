// SPDX-License-Identifier: AGPL-3.0-or-later

//! onspot's key (`lib/components/ui/Button.svelte`): card stock with a lit
//! top edge that sinks a step under the pointer and into a well under a
//! press. Its variants and shapes are the Svelte component's:
//!
//!   key          a raised key (most keys)
//!   text         flat ink, no surface until it is pointed at (Cancel, a card's icon keys)
//!   primary      the one action a screen or dialog is for
//!   destructive  a primary action that deletes or replaces
//!
//! `rect` is a labelled key; `round` an icon key (the default with no label).
//!
//! CSS swaps the key's `box-shadow` and `background-color` under `:hover`.
//! Rune has no hover shadow, so each look is a layer of its own and the
//! pointer crossfades them: the key is a hover group, and every layer that
//! belongs to the resting or the hovered look fades with `group_opacity`.
//! Outer shadows sit behind the face, inset shadows above its fill, as CSS
//! paints them. The face (`[data-part="cap"]`) carries the press: it shrinks,
//! its ink deepens and the well's rim shows, without moving the key's edge.

use std::cell::Cell;

use rune::{
    Anim, Color, Curve, Easing, El, HelpLook, Icon, Shadow, TextStyle, Tx, el, icon, row, text,
};

use super::fonts;
use super::palette::mix;
use super::paper;
use crate::theme::Theme;

/// What a key is for, which decides how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum KeyVariant {
    #[default]
    Key,
    Text,
    Primary,
    Destructive,
}

/// The key's outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyShape {
    /// A labelled key: 4px by 12px padding.
    Rect,
    /// An icon key: 8px padding all round.
    Round,
}

/// `--radius-control`.
pub const CONTROL_RADIUS: f32 = 6.0;

/// `--radius-tag`: a tooltip's corners.
const TAG_RADIUS: f32 = 4.0;

/// The icon's size beside a label or alone (Lucide's `size={16}`).
pub const ICON_SIZE: f32 = 16.0;

/// `--touch-target`: the floor a fingertip can still hit (app.css's
/// `@media (pointer: coarse)` block). 36px on purpose, below the platform
/// guidance: the maintainer found 44px keys too big for a phone.
pub const TOUCH_TARGET: f32 = 36.0;

/// Every key's height on a touch screen (`.ui-button { min-height: 34px }`).
const TOUCH_MIN_HEIGHT: f32 = 34.0;

/// Beside a label the icon pulls into the padding (`margin-left: -0.3125rem`)
/// and keeps a small gap to the text (`margin-right: 0.3125rem`).
const ICON_PULL: f32 = 5.0;

/// The key's edge (`border: 1px solid`).
const EDGE: f32 = 1.0;

/// `.ui-button`'s padding: `0.25rem 0.75rem`, and `0.5rem` for a round key.
const RECT_PADDING: [f32; 2] = [4.0, 12.0];
const ROUND_PADDING: [f32; 2] = [8.0, 8.0];

/// The face held down or latched: `scale: 0.98`, and `0.9` for a round key.
const PRESSED_SCALE_RECT: f32 = 0.98;
const PRESSED_SCALE_ROUND: f32 = 0.9;

/// The face's scale moves on `--motion-press` (70ms) with `--motion-ease-out`.
const PRESS_MOTION: Curve = Curve::tween(0.07, Easing::cubic(0.2, 0.0, 0.0, 1.0));

/// `--ink-hover`: the ink one step stronger under the pointer
/// (`oklch(from currentcolor calc(l ∓ 0.08) c h)`, darker by day, lighter at night).
const INK_HOVER_STEP: f32 = 0.08;

/// `--ink-active`: the ink of a held or latched key (`l ∓ 0.05`).
const INK_ACTIVE_STEP: f32 = 0.05;

/// A disabled key's ink: `color-mix(in srgb, currentcolor 70%, transparent)`.
const DISABLED_INK_ALPHA: f32 = 0.7;

/// A disabled raised key's edge: `oklch(from currentcolor l c h / 10%)`.
const DISABLED_EDGE_ALPHA: f32 = 0.1;

/// A filled key under the pointer: `color-mix(in srgb, fill 88%, var(--foreground))`.
const FILLED_HOVER_SHARE: f32 = 0.12;

/// A text key under the pointer is the page a shade darker:
/// `oklch(from var(--background) calc(l - 0.01) c h)`, half that at night.
const TEXT_KEY_HOVER_STEP_LIGHT: f32 = 0.01;
const TEXT_KEY_HOVER_STEP_DARK: f32 = 0.005;

thread_local! {
    /// Whether the primary pointer is a finger (`@media (pointer: coarse)`),
    /// set by every frame's view; keys read it like CSS reads the media query.
    static TOUCH_CONTROLS: Cell<bool> = const { Cell::new(false) };
}

/// Tells every key this frame whether the primary pointer is a finger
/// (`Cx::touch_controls`), so keys keep the touch floor.
pub fn set_touch_controls(touch: bool) {
    TOUCH_CONTROLS.with(|current| current.set(touch));
}

/// Whether the primary pointer is a finger (`@media (pointer: coarse)`).
pub fn touch_controls() -> bool {
    TOUCH_CONTROLS.with(Cell::get)
}

/// A tooltip's text (`.tooltip { font-size: 0.75rem; line-height: 1rem }`).
const TOOLTIP_TEXT: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);

/// A tooltip's padding (`0.25rem 0.5rem`), widest size (`18rem`), its gap to
/// its key (`NEAR_TRIGGER_GAP`) and its margin inside the window
/// (`VIEWPORT_MARGIN`, ui/positioning.ts).
const TOOLTIP_PADDING: [f32; 2] = [8.0, 4.0];
const TOOLTIP_MAX_WIDTH: f32 = 288.0;
const TOOLTIP_GAP: f32 = 6.0;
const TOOLTIP_MARGIN: f32 = 12.0;

/// How long the pointer rests on a key before its tooltip opens, and the
/// moment after one closes in which the next along a row opens at once
/// (`TOOLTIP_REST_MS`, `NEIGHBOUR_WINDOW_MS` in stores/tooltipWarmth).
const TOOLTIP_REST_SECONDS: f64 = 0.25;
const TOOLTIP_NEIGHBOUR_SECONDS: f64 = 0.3;

/// The tooltip's fade in and out (`--motion-tooltip-in`, `--motion-tooltip-out`).
const TOOLTIP_FADE_IN_SECONDS: f64 = 0.15;
const TOOLTIP_FADE_OUT_SECONDS: f64 = 0.11;

/// How a key's `title` shows (`lib/components/ui/Tooltip.svelte`): a small
/// slip of card under it, after the pointer rests, never on keyboard focus.
pub fn tooltip_look(theme: &Theme) -> HelpLook {
    let [padding_x, padding_y] = TOOLTIP_PADDING;
    HelpLook::system(theme.is_dark())
        .fill(theme.palette.card)
        .ink(theme.palette.foreground)
        .ring(0.0, Color::TRANSPARENT)
        .radius(TAG_RADIUS)
        .padding(padding_x, padding_y)
        .font(TOOLTIP_TEXT)
        .max_width(Some(TOOLTIP_MAX_WIDTH))
        .gap(TOOLTIP_GAP)
        .margin(TOOLTIP_MARGIN)
        .delay(TOOLTIP_REST_SECONDS)
        .skip_delay(TOOLTIP_NEIGHBOUR_SECONDS)
        .on_focus(false)
        .fade(TOOLTIP_FADE_IN_SECONDS, TOOLTIP_FADE_OUT_SECONDS, 1.0)
        .shadows(theme.relief.float.iter().copied())
}

/// A key being described; `build` draws it.
#[derive(Clone)]
pub struct Key {
    variant: KeyVariant,
    shape: Option<KeyShape>,
    icon: Option<&'static Icon>,
    icon_size: f32,
    /// Icons after the label (a menu trigger's chevron).
    trailing: Option<(&'static Icon, f32)>,
    label: Option<String>,
    accessible_name: Option<String>,
    help: Option<String>,
    font: TextStyle,
    ink: Option<Color>,
    /// The key's ink under the pointer, before `--ink-hover` deepens it
    /// (`.bar-key:hover { color: var(--foreground) }`).
    hover_ink: Option<Color>,
    /// The face's ink in every state, over the variant's and the states'
    /// (the current section's key: `.bar-key.current [data-part='cap']`).
    steady_ink: Option<Color>,
    radius: Option<f32>,
    size: Option<[f32; 2]>,
    padding: Option<[f32; 2]>,
    disabled: bool,
    /// Latched, or marked as the selected one (`data-state="on"`).
    on: bool,
    /// A latched key that keeps its own edge instead of the accent's (`.custom-selection`).
    custom_selection: bool,
    /// One of the icon keys app.css gives the whole touch floor (`.icon-button`, `.bar-key`).
    touch_target: bool,
}

impl Key {
    pub fn new(variant: KeyVariant) -> Self {
        Self {
            variant,
            shape: None,
            icon: None,
            icon_size: ICON_SIZE,
            trailing: None,
            label: None,
            accessible_name: None,
            help: None,
            font: fonts::BODY,
            ink: None,
            hover_ink: None,
            steady_ink: None,
            radius: None,
            size: None,
            padding: None,
            disabled: false,
            on: false,
            custom_selection: false,
            touch_target: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size;
        self
    }

    /// An icon after the label, `size` points.
    pub fn trailing(mut self, icon: &'static Icon, size: f32) -> Self {
        self.trailing = Some((icon, size));
        self
    }

    pub fn shape(mut self, shape: KeyShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// The name a screen reader reads (`aria-label`), for an icon key.
    pub fn accessible_name(mut self, name: impl Into<String>) -> Self {
        self.accessible_name = Some(name.into());
        self
    }

    /// The tooltip (`title`).
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = font;
        self
    }

    /// The label's and icon's ink, in place of the variant's.
    pub fn ink(mut self, ink: Color) -> Self {
        self.ink = Some(ink);
        self
    }

    /// The key's ink under the pointer, which `--ink-hover` then deepens
    /// (`.bar-key:hover { color: var(--foreground) }`); the resting ink's by default.
    pub fn hover_ink(mut self, ink: Color) -> Self {
        self.hover_ink = Some(ink);
        self
    }

    /// The face's ink whatever the state: resting, pointed at, held or
    /// latched (the current section's key keeps the accent).
    pub fn steady_ink(mut self, ink: Color) -> Self {
        self.steady_ink = Some(ink);
        self
    }

    /// The corner radius (`--key-radius`), in place of `--radius-control`.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// A fixed width and height (a card's 32 x 32 icon keys).
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Some([width, height]);
        self
    }

    /// Vertical and horizontal padding, in place of the shape's.
    pub fn padding(mut self, vertical: f32, horizontal: f32) -> Self {
        self.padding = Some([vertical, horizontal]);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Latched down, or marked as the selected one (`data-state="on"` with
    /// `aria-pressed` or `aria-current`): a well, and the accent's edge.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// A latched key keeps its own edge instead of the accent's (`.custom-selection`).
    pub fn custom_selection(mut self) -> Self {
        self.custom_selection = true;
        self
    }

    /// The whole touch floor on a touch screen, 36 x 36 (app.css gives it to
    /// `.icon-button`, `.card-icon-button`, `.session-action`, `.bar-key` and
    /// the like); every other key only keeps a 34px height there.
    pub fn touch_target(mut self) -> Self {
        self.touch_target = true;
        self
    }

    fn resolved_shape(&self) -> KeyShape {
        self.shape.unwrap_or(if self.label.is_some() {
            KeyShape::Rect
        } else {
            KeyShape::Round
        })
    }

    /// Draws the key; `on_press` runs when it is pressed (never while disabled).
    pub fn build<S: 'static>(self, theme: &Theme, on_press: impl Fn(&mut S) + 'static) -> El {
        self.build_with(theme, move |cap| cap.on_press(on_press))
    }

    /// [`Self::build`] whose handler also gets the change's [`Tx`] (to focus,
    /// scroll or open a page in the same commit).
    pub fn build_tx<S: 'static>(
        self,
        theme: &Theme,
        on_press: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        self.build_with(theme, move |cap| cap.on_press_tx(on_press))
    }

    /// Draws the key; `attach_press` gives the face its press handler.
    fn build_with(self, theme: &Theme, attach_press: impl FnOnce(El) -> El) -> El {
        let look = Look::of(&self, theme);
        let radius = self.radius.unwrap_or(CONTROL_RADIUS);

        let mut key = row()
            .hover_group()
            .hover_motion(Anim::INSTANT, Anim::INSTANT);
        for layer in look.outer_layers(radius) {
            key = key.child(layer);
        }
        key = key.children(look.faces(radius));
        for layer in look.inset_layers(radius) {
            key = key.child(layer);
        }

        let cap = self.cap(&look, radius);
        let cap = if self.disabled {
            cap
        } else {
            attach_press(cap)
        };
        key = key.child(cap);

        self.sized(key)
    }

    /// The face: the icon and label centred inside the edge, carrying the
    /// press (`[data-part="cap"]`), its role and its name.
    fn cap(&self, look: &Look, radius: f32) -> El {
        let shape = self.resolved_shape();
        let [pad_y, pad_x] = self.padding.unwrap_or(match shape {
            KeyShape::Rect => RECT_PADDING,
            KeyShape::Round => ROUND_PADDING,
        });
        let pressed_scale = match shape {
            KeyShape::Rect => PRESSED_SCALE_RECT,
            KeyShape::Round => PRESSED_SCALE_ROUND,
        };

        let mut cap = row()
            .key("cap")
            .center()
            .ml(EDGE)
            .mr(EDGE)
            .mt(EDGE)
            .mb(EDGE)
            .py(pad_y)
            .px(pad_x)
            .radius((radius - EDGE).max(0.0));

        if let Some(glyph) = self.icon {
            let mut glyph = look.inked(icon(glyph, self.icon_size).key("icon"));
            if shape == KeyShape::Rect && self.label.is_some() {
                glyph = glyph.ml(-ICON_PULL).mr(ICON_PULL);
            }
            cap = cap.child(glyph);
        }
        if let Some(label) = &self.label {
            cap = cap.child(look.inked(text(label.as_str()).key("label").font(self.font)));
        }
        if let Some((glyph, size)) = self.trailing {
            cap = cap.child(look.inked(icon(glyph, size).key("trailing")));
        }

        if let Some([width, height]) = self.size {
            cap = cap
                .w((width - 2.0 * EDGE).max(0.0))
                .h((height - 2.0 * EDGE).max(0.0))
                .px(0.0)
                .py(0.0);
        }
        if look.latched {
            cap = cap.scale(pressed_scale);
        }
        if !self.disabled {
            // Held down: the face shrinks, its ink deepens, and the well's
            // rim (`inset 0 0 0 1px var(--key-line)` of `--relief-inset-2`) shows.
            cap = cap
                .border(EDGE, Color::TRANSPARENT)
                .press_border(look.well_rim)
                .press_color(look.pressed_ink)
                .press_scale(pressed_scale)
                .press_motion(PRESS_MOTION, PRESS_MOTION);
        }

        cap = cap.role("button");
        if let Some(name) = self.accessible_name.clone().or(self.label.clone()) {
            cap = cap.label(name);
        }
        if let Some(help) = self.help.clone() {
            cap = cap.help(help);
        }
        cap
    }

    /// The key's footprint: its fixed size, and the touch floor on a touch screen.
    fn sized(&self, mut key: El) -> El {
        if let Some([width, height]) = self.size {
            key = key.w(width).h(height);
        }
        if !touch_controls() {
            return key;
        }

        if self.touch_target {
            key = key.min_w(TOUCH_TARGET).min_h(TOUCH_TARGET);
        } else {
            key = key.min_h(TOUCH_MIN_HEIGHT);
        }
        key
    }
}

/// How one key is drawn in each of its states, from its variant and options.
struct Look {
    appearance: crate::desk::Appearance,
    /// Draws the card stock's grain (`--paper-key`): the raised key only.
    grain: bool,
    /// The face's colour resting and under the pointer (`None`: the page shows through).
    fill: Option<Color>,
    hover_fill: Option<Color>,
    /// The edge (`border-color`); transparent for a key without one.
    edge: Color,
    /// Box shadows resting and under the pointer, first on top as CSS lists them.
    relief: Vec<Shadow>,
    hover_relief: Vec<Shadow>,
    /// The face's ink resting, under the pointer (`None`: unchanged) and held.
    ink: Color,
    hover_ink: Option<Color>,
    pressed_ink: Color,
    /// The rim a press shows inside the edge.
    well_rim: Color,
    /// Latched down: the face stays scaled into its well.
    latched: bool,
}

impl Look {
    fn of(key: &Key, theme: &Theme) -> Self {
        let palette = &theme.palette;
        let latched = key.on && key.variant != KeyVariant::Text && !key.disabled;

        let (fill, hover_fill, variant_ink) = match key.variant {
            KeyVariant::Key => (
                Some(palette.key),
                Some(palette.key_hover),
                palette.foreground,
            ),
            KeyVariant::Text => (None, Some(text_key_hover(theme)), palette.foreground),
            KeyVariant::Primary => (
                Some(palette.primary),
                Some(mix(palette.primary, palette.foreground, FILLED_HOVER_SHARE)),
                palette.primary_foreground,
            ),
            KeyVariant::Destructive => (
                Some(palette.error),
                Some(mix(palette.error, palette.foreground, FILLED_HOVER_SHARE)),
                palette.background,
            ),
        };
        let resting_ink = key.ink.unwrap_or(variant_ink);
        let filled = matches!(key.variant, KeyVariant::Primary | KeyVariant::Destructive);

        // A selected key (`aria-pressed`, `aria-current`) takes the accent's edge.
        let selected_edge = key.on && !key.custom_selection;
        let edge = if selected_edge {
            palette.primary
        } else if key.variant != KeyVariant::Key {
            Color::TRANSPARENT
        } else if key.disabled {
            resting_ink.alpha(resting_ink.a * DISABLED_EDGE_ALPHA)
        } else {
            palette.key_line
        };

        let (relief, hover_relief) = if key.disabled {
            (Vec::new(), Vec::new())
        } else if latched {
            (theme.relief.inset_2.clone(), theme.relief.inset_2.clone())
        } else if key.variant == KeyVariant::Text {
            (Vec::new(), theme.relief.inset_1.clone())
        } else {
            (theme.relief.raised_3.clone(), theme.relief.raised_2.clone())
        };

        // The ink: the latched face's is `--ink-active`, a filled key's stays
        // as strong as it gets, any other deepens under the pointer.
        let pointed_ink = key.hover_ink.unwrap_or(resting_ink);
        let (ink, hover_ink, pressed_ink) = match key.steady_ink {
            Some(steady) => (steady, None, steady),
            None if key.disabled => (
                resting_ink.alpha(resting_ink.a * DISABLED_INK_ALPHA),
                None,
                resting_ink,
            ),
            None if latched => {
                let active = ink_step(theme, resting_ink, INK_ACTIVE_STEP);
                (active, None, active)
            }
            None if filled => (
                resting_ink,
                None,
                ink_step(theme, resting_ink, INK_ACTIVE_STEP),
            ),
            None => (
                resting_ink,
                Some(ink_step(theme, pointed_ink, INK_HOVER_STEP)),
                ink_step(theme, pointed_ink, INK_ACTIVE_STEP),
            ),
        };

        Self {
            appearance: theme.appearance,
            grain: key.variant == KeyVariant::Key,
            fill,
            hover_fill,
            edge,
            relief,
            hover_relief,
            ink,
            hover_ink,
            pressed_ink,
            well_rim: palette.key_line,
            latched,
        }
    }

    /// Gives a label or an icon the face's ink, deepening under the pointer.
    fn inked(&self, part: El) -> El {
        let part = part.color(self.ink);
        match self.hover_ink {
            Some(hover) => part.group_color(hover),
            None => part,
        }
    }

    /// The face resting, and the face under the pointer fading over it:
    /// fill, the card stock's grain inside the edge, and the edge.
    fn faces(&self, radius: f32) -> Vec<El> {
        let resting = self.face("face", self.fill, radius);
        let hovered = (self.hover_fill != self.fill)
            .then(|| self.face("face-hover", self.hover_fill, radius))
            .flatten()
            .map(|face| face.group_opacity(0.0, 1.0));

        resting.into_iter().chain(hovered).collect()
    }

    /// One face in `fill`, or only its edge when it has no fill.
    fn face(&self, key: &'static str, fill: Option<Color>, radius: f32) -> Option<El> {
        let has_edge = self.edge.a > 0.0;
        if fill.is_none() && !has_edge {
            return None;
        }

        let mut face = el()
            .key(key)
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(radius);
        if let Some(fill) = fill {
            // `background-clip: padding-box`: the fill stops inside the edge,
            // so a transparent edge shows the page around the face.
            face = face.child(
                el().key("fill")
                    .pin(Some(EDGE), Some(EDGE), Some(EDGE), Some(EDGE))
                    .radius((radius - EDGE).max(0.0))
                    .fill(fill),
            );
            if self.grain
                && let Some(grain) = paper::key_grain(self.appearance, fill, EDGE, radius)
            {
                face = face.child(grain);
            }
        }
        if has_edge {
            face = face.border(EDGE, self.edge);
        }
        Some(face)
    }

    /// The outer shadows, behind the face: those both looks share, then the
    /// resting look's and the hovered look's, each fading with the pointer.
    fn outer_layers(&self, radius: f32) -> Vec<El> {
        let outer = |shadows: &[Shadow]| -> Vec<Shadow> {
            shadows
                .iter()
                .copied()
                .filter(|shadow| !shadow.inset)
                .collect()
        };
        relief_layers(
            "drop",
            &outer(&self.relief),
            &outer(&self.hover_relief),
            0.0,
            radius,
        )
    }

    /// The inset shadows, over the fill and inside the edge (CSS clips them
    /// to the padding box).
    fn inset_layers(&self, radius: f32) -> Vec<El> {
        let inner = |shadows: &[Shadow]| -> Vec<Shadow> {
            shadows
                .iter()
                .copied()
                .filter(|shadow| shadow.inset)
                .collect()
        };
        relief_layers(
            "inset",
            &inner(&self.relief),
            &inner(&self.hover_relief),
            EDGE,
            (radius - EDGE).max(0.0),
        )
    }
}

/// Layers drawing `resting` and `hovered` shadows that crossfade with the
/// pointer: one static layer for the shadows both share, one that fades out
/// and one that fades in. `inset` pins them inside the edge.
fn relief_layers(
    key: &str,
    resting: &[Shadow],
    hovered: &[Shadow],
    inset: f32,
    radius: f32,
) -> Vec<El> {
    let shared: Vec<Shadow> = resting
        .iter()
        .copied()
        .filter(|shadow| hovered.contains(shadow))
        .collect();
    let resting_only: Vec<Shadow> = resting
        .iter()
        .copied()
        .filter(|shadow| !shared.contains(shadow))
        .collect();
    let hovered_only: Vec<Shadow> = hovered
        .iter()
        .copied()
        .filter(|shadow| !shared.contains(shadow))
        .collect();

    let layer = |name: String, shadows: &[Shadow]| -> Option<El> {
        if shadows.is_empty() {
            return None;
        }
        let layer = el()
            .key(name)
            .pin(Some(inset), Some(inset), Some(inset), Some(inset))
            .radius(radius);
        Some(
            shadows
                .iter()
                .fold(layer, |layer, shadow| layer.box_shadow(*shadow)),
        )
    };

    [
        layer(format!("{key}-shared"), &shared),
        layer(format!("{key}-rest"), &resting_only).map(|layer| layer.group_opacity(1.0, 0.0)),
        layer(format!("{key}-hover"), &hovered_only).map(|layer| layer.group_opacity(0.0, 1.0)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// `--ink-hover` of `ink`: what any control's ink turns to under the pointer.
pub fn ink_hover(theme: &Theme, ink: Color) -> Color {
    ink_step(theme, ink, INK_HOVER_STEP)
}

/// `ink` a step lighter or darker in OKLCH lightness: darker by day,
/// lighter at night (`--ink-hover`, `--ink-active`).
fn ink_step(theme: &Theme, ink: Color, step: f32) -> Color {
    let [lightness, a, b, alpha] = ink.to_oklab();
    let shift = if theme.is_dark() { step } else { -step };
    Color::from_oklab([(lightness + shift).clamp(0.0, 1.0), a, b, alpha])
}

/// `oklch(from var(--background) calc(l - 0.01) c h)` (half that at night).
fn text_key_hover(theme: &Theme) -> Color {
    let [lightness, a, b, alpha] = theme.palette.background.to_oklab();
    let darker = if theme.is_dark() {
        TEXT_KEY_HOVER_STEP_DARK
    } else {
        TEXT_KEY_HOVER_STEP_LIGHT
    };
    Color::from_oklab([lightness - darker, a, b, alpha])
}
