// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settings → Interface scale (the Svelte `ZoomSettings`): the whole app
//! larger or smaller on this device, in 5% steps. The slider applies its
//! value when the drag ends; the keys and Reset apply at once.

use rune::{El, row};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Slider};

use super::parts::{section, setting_row, value};
use crate::app::State;
use crate::desk::lucide::{ROTATE_CCW, ZOOM_IN, ZOOM_OUT};
use crate::device::{DEFAULT_UI_ZOOM, UI_ZOOM_MAX, UI_ZOOM_MIN, UI_ZOOM_STEP, zoom_percent};
use crate::theme::Theme;

/// The slider's track, in points.
const SLIDER_WIDTH: f32 = 180.0;

/// Room for "150%", so the row never shifts as the figure changes.
const FIGURE_WIDTH: f32 = 44.0;

pub fn section_view(state: &State, theme: &Theme) -> El {
    let device = &state.device;
    let zoom = device.ui_zoom();
    let shown = state.ui_zoom_preview.unwrap_or(zoom);
    let percent = zoom_percent(shown);
    // Half a step of slack, so a snapped float still counts as the end.
    let at_min = zoom <= UI_ZOOM_MIN + UI_ZOOM_STEP / 2.0;
    let at_max = zoom >= UI_ZOOM_MAX - UI_ZOOM_STEP / 2.0;

    let slider = Slider::new("ui-zoom", shown)
        .range(UI_ZOOM_MIN..=UI_ZOOM_MAX)
        .step(UI_ZOOM_STEP)
        .label("Interface scale")
        .hide_label()
        .value_text(percent.as_str())
        .width(SLIDER_WIDTH)
        .on_change(|state: &mut State, zoom: f32, done: bool| {
            if done {
                state.set_ui_zoom(zoom);
            } else {
                state.preview_ui_zoom(zoom);
            }
        })
        .build(&theme.kit);

    let mut controls = row()
        .key("controls")
        .gap(8.0)
        .center_y()
        .child(
            IconButton::new(&ZOOM_OUT)
                .variant(IconButtonVariant::Ghost)
                .label("Smaller interface")
                .help("Smaller")
                .disabled(at_min)
                .on_press(|state: &mut State| state.step_ui_zoom(-1))
                .build(&theme.kit)
                .key("ui-zoom-smaller"),
        )
        .child(slider)
        .child(
            IconButton::new(&ZOOM_IN)
                .variant(IconButtonVariant::Ghost)
                .label("Larger interface")
                .help("Larger")
                .disabled(at_max)
                .on_press(|state: &mut State| state.step_ui_zoom(1))
                .build(&theme.kit)
                .key("ui-zoom-larger"),
        )
        .child(
            row()
                .key("figure")
                .w(FIGURE_WIDTH)
                .child(value(theme, "percent", &percent).role("status")),
        );
    if !device.ui_zoom_is_default() {
        controls = controls.child(
            Button::new("Reset")
                .icon(&ROTATE_CCW)
                .variant(ButtonVariant::Ghost)
                .on_press(|state: &mut State| state.set_ui_zoom(DEFAULT_UI_ZOOM))
                .build(&theme.kit)
                .key("ui-zoom-reset"),
        );
    }

    section(
        theme,
        "interface-scale",
        "Interface scale",
        None,
        vec![setting_row(
            theme,
            "row-ui-zoom",
            "Size of everything",
            Some("Makes the whole app larger or smaller on this device"),
            controls,
        )],
    )
}
