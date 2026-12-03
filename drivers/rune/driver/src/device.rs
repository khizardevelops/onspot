// SPDX-License-Identifier: AGPL-3.0-or-later

//! What this device keeps for itself: the interface scale and light or dark.
//!
//! Like the Svelte app's theme and zoom, they belong to the device, not to
//! the practice data, so a restore or a sync download leaves them alone. A
//! desktop keeps them in a small file beside the database; a browser keeps
//! them in the page's storage under the Svelte app's own keys, so both UIs
//! share them.

use crate::desk::Appearance;

/// The interface scale's range and step (the Svelte `ZoomSettings` slider).
pub const UI_ZOOM_MIN: f32 = 0.8;
pub const UI_ZOOM_MAX: f32 = 1.5;
pub const UI_ZOOM_STEP: f32 = 0.05;
pub const DEFAULT_UI_ZOOM: f32 = 1.0;

/// Steps per 100%, for snapping without float drift (`1 / UI_ZOOM_STEP`).
const ZOOM_STEPS_PER_UNIT: f32 = 20.0;

/// Where this device's preferences are kept.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum PrefsHome {
    /// Nowhere: headless runs and tests write nothing.
    #[default]
    Memory,
    /// A JSON file, beside the desktop database.
    #[cfg(not(target_arch = "wasm32"))]
    File(std::path::PathBuf),
    /// The page's `localStorage`.
    #[cfg(target_arch = "wasm32")]
    Browser,
}

#[cfg(not(target_arch = "wasm32"))]
impl PrefsHome {
    /// The file beside `database`, so a run over a copy never touches the
    /// learner's own preferences.
    pub fn beside(database: &std::path::Path) -> Self {
        Self::File(database.with_file_name(desktop::FILE_NAME))
    }
}

/// This device's preferences, and where they are kept.
#[derive(Debug, Clone, PartialEq)]
pub struct DevicePrefs {
    home: PrefsHome,
    ui_zoom: f32,
    /// Light or dark as the learner chose it; `None` follows the system.
    appearance: Option<Appearance>,
}

impl Default for DevicePrefs {
    fn default() -> Self {
        Self {
            home: PrefsHome::Memory,
            ui_zoom: DEFAULT_UI_ZOOM,
            appearance: None,
        }
    }
}

impl DevicePrefs {
    /// Reads what `home` holds; anything missing or unreadable is the default.
    pub fn load(home: PrefsHome) -> Self {
        let ui_zoom = read_zoom(&home)
            .filter(|zoom| zoom.is_finite() && *zoom > 0.0)
            .map_or(DEFAULT_UI_ZOOM, snap_zoom);
        let appearance = read_theme(&home).as_deref().and_then(appearance_named);
        Self {
            home,
            ui_zoom,
            appearance,
        }
    }

    /// Light or dark as the learner chose it; `None` follows the system.
    pub fn appearance(&self) -> Option<Appearance> {
        self.appearance
    }

    /// Keeps light or dark (the header's moon and sun key).
    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = Some(appearance);
        if let Err(error) = write_theme(&self.home, theme_name(appearance)) {
            eprintln!("[onspot-rune] light or dark could not be kept: {error}");
        }
    }

    /// The interface scale, 1 at 100%.
    pub fn ui_zoom(&self) -> f32 {
        self.ui_zoom
    }

    pub fn ui_zoom_is_default(&self) -> bool {
        (self.ui_zoom - DEFAULT_UI_ZOOM).abs() < UI_ZOOM_STEP / 2.0
    }

    /// Sets the interface scale (snapped to 5% steps) and keeps it. False
    /// when nothing changed.
    pub fn set_ui_zoom(&mut self, value: f32) -> bool {
        if !value.is_finite() {
            return false;
        }
        let snapped = snap_zoom(value);
        if snapped == self.ui_zoom {
            return false;
        }
        self.ui_zoom = snapped;
        if let Err(error) = write_zoom(&self.home, snapped) {
            // The scale still applies until the app closes.
            eprintln!("[onspot-rune] the interface scale could not be kept: {error}");
        }
        true
    }

    /// One 5% step larger (`1`) or smaller (`-1`).
    pub fn step_ui_zoom(&mut self, direction: i8) -> bool {
        self.set_ui_zoom(self.ui_zoom + f32::from(direction) * UI_ZOOM_STEP)
    }
}

/// A scale clamped to the slider's range and snapped to its 5% steps.
pub fn snap_zoom(value: f32) -> f32 {
    (value.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX) * ZOOM_STEPS_PER_UNIT).round() / ZOOM_STEPS_PER_UNIT
}

/// "120%".
pub fn zoom_percent(zoom: f32) -> String {
    format!("{}%", (zoom * 100.0).round())
}

/// The Svelte theme store's values (`'light' | 'dark'`).
fn theme_name(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    }
}

fn appearance_named(name: &str) -> Option<Appearance> {
    match name {
        "light" => Some(Appearance::Light),
        "dark" => Some(Appearance::Dark),
        _ => None,
    }
}

fn read_theme(home: &PrefsHome) -> Option<String> {
    match home {
        PrefsHome::Memory => None,
        #[cfg(not(target_arch = "wasm32"))]
        PrefsHome::File(path) => desktop::read(path).theme,
        #[cfg(target_arch = "wasm32")]
        PrefsHome::Browser => browser::read_theme(),
    }
}

fn write_theme(home: &PrefsHome, theme: &str) -> Result<(), String> {
    match home {
        PrefsHome::Memory => Ok(()),
        #[cfg(not(target_arch = "wasm32"))]
        PrefsHome::File(path) => {
            let mut stored = desktop::read(path);
            stored.theme = Some(theme.to_owned());
            desktop::write(path, &stored)
        }
        #[cfg(target_arch = "wasm32")]
        PrefsHome::Browser => browser::write_theme(theme),
    }
}

fn read_zoom(home: &PrefsHome) -> Option<f32> {
    match home {
        PrefsHome::Memory => None,
        #[cfg(not(target_arch = "wasm32"))]
        PrefsHome::File(path) => desktop::read(path).ui_zoom,
        #[cfg(target_arch = "wasm32")]
        PrefsHome::Browser => browser::read_zoom(),
    }
}

fn write_zoom(home: &PrefsHome, zoom: f32) -> Result<(), String> {
    match home {
        PrefsHome::Memory => Ok(()),
        #[cfg(not(target_arch = "wasm32"))]
        PrefsHome::File(path) => {
            let mut stored = desktop::read(path);
            stored.ui_zoom = Some(zoom);
            desktop::write(path, &stored)
        }
        #[cfg(target_arch = "wasm32")]
        PrefsHome::Browser => browser::write_zoom(zoom),
    }
}

/// The desktop file: `onspot-device.json` beside the database.
#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use std::path::Path;

    use serde::{Deserialize, Serialize};

    pub const FILE_NAME: &str = "onspot-device.json";

    #[derive(Debug, Default, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Stored {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub ui_zoom: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub theme: Option<String>,
    }

    /// The file's preferences; a missing or unreadable file holds none.
    pub fn read(path: &Path) -> Stored {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Writes the whole file through a temporary one, so a crash never
    /// leaves half a file.
    pub fn write(path: &Path, stored: &Stored) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(stored).map_err(|error| error.to_string())?;
        let partial = path.with_extension("json.partial");
        std::fs::write(&partial, json)
            .and_then(|()| std::fs::rename(&partial, path))
            .map_err(|error| format!("{}: {error}", path.display()))
    }
}

/// The page's `localStorage`, under the Svelte zoom store's key.
#[cfg(target_arch = "wasm32")]
mod browser {
    use js_sys::{Function, Reflect};
    use wasm_bindgen::{JsCast, JsValue};

    use super::DEFAULT_UI_ZOOM;

    /// `stores/zoom.svelte.ts`'s `STORAGE_KEY`.
    const ZOOM_KEY: &str = "onspot.ui-zoom.v1";
    /// `stores/theme.svelte.ts`'s `STORAGE_KEY`.
    const THEME_KEY: &str = "onspot.theme";

    pub fn read_theme() -> Option<String> {
        call("getItem", &[THEME_KEY]).ok()?.as_string()
    }

    pub fn write_theme(theme: &str) -> Result<(), String> {
        call("setItem", &[THEME_KEY, theme])
            .map(drop)
            .map_err(|error| format!("{error:?}"))
    }

    pub fn read_zoom() -> Option<f32> {
        let stored = call("getItem", &[ZOOM_KEY]).ok()?.as_string()?;
        stored.trim().parse().ok()
    }

    /// Stores the scale; 100% is stored as nothing, as the Svelte store does.
    pub fn write_zoom(zoom: f32) -> Result<(), String> {
        let written = if zoom == DEFAULT_UI_ZOOM {
            call("removeItem", &[ZOOM_KEY])
        } else {
            call("setItem", &[ZOOM_KEY, &zoom.to_string()])
        };
        written.map(drop).map_err(|error| format!("{error:?}"))
    }

    /// Calls a `localStorage` method. Storage can be missing or refused
    /// (private windows, blocked site data); that is an error, not a panic.
    fn call(method: &str, arguments: &[&str]) -> Result<JsValue, JsValue> {
        let storage = Reflect::get(&js_sys::global(), &JsValue::from_str("localStorage"))?;
        if storage.is_undefined() || storage.is_null() {
            return Err(JsValue::from_str("this page has no localStorage"));
        }
        let function: Function = Reflect::get(&storage, &JsValue::from_str(method))?.dyn_into()?;
        let arguments: js_sys::Array = arguments
            .iter()
            .map(|value| JsValue::from_str(value))
            .collect();
        function.apply(&storage, &arguments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_snaps_to_the_sliders_steps_and_range() {
        assert_eq!(snap_zoom(1.13), 1.15);
        assert_eq!(snap_zoom(0.5), UI_ZOOM_MIN);
        assert_eq!(snap_zoom(3.0), UI_ZOOM_MAX);
        assert_eq!(zoom_percent(snap_zoom(1.2)), "120%");
    }

    #[test]
    fn steps_stop_at_the_ends_and_report_no_change() {
        let mut prefs = DevicePrefs::default();
        assert!(prefs.step_ui_zoom(1));
        assert_eq!(zoom_percent(prefs.ui_zoom()), "105%");
        assert!(prefs.set_ui_zoom(UI_ZOOM_MAX));
        assert!(!prefs.step_ui_zoom(1), "already the largest");
        assert!(!prefs.set_ui_zoom(f32::NAN));
        assert!(!prefs.ui_zoom_is_default());
    }

    #[test]
    fn the_desktop_file_keeps_the_scale_beside_the_database() {
        let folder =
            std::env::temp_dir().join(format!("onspot-rune-device-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let home = PrefsHome::beside(&folder.join("onspot.db"));

        assert_eq!(DevicePrefs::load(home.clone()).ui_zoom(), DEFAULT_UI_ZOOM);
        let mut prefs = DevicePrefs::load(home.clone());
        prefs.set_ui_zoom(1.25);
        assert_eq!(DevicePrefs::load(home.clone()).ui_zoom(), 1.25);
        prefs.set_appearance(Appearance::Dark);
        let reloaded = DevicePrefs::load(home.clone());
        assert_eq!(reloaded.appearance(), Some(Appearance::Dark));
        assert_eq!(reloaded.ui_zoom(), 1.25, "the theme keeps the scale");

        // A damaged file is the default, not a failure.
        let PrefsHome::File(path) = &home else {
            unreachable!()
        };
        std::fs::write(path, b"{ not json").unwrap();
        assert_eq!(DevicePrefs::load(home).ui_zoom(), DEFAULT_UI_ZOOM);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
