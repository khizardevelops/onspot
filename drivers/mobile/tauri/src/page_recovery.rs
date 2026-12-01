// SPDX-License-Identifier: AGPL-3.0-or-later

//! Bringing the Linux desktop app's page back after its web process dies.
//!
//! WebKitGTK runs the page in a process of its own. When that process ends
//! (during testing it ran out of memory: JavaScriptCore's
//! `pas_panic_on_out_of_memory_error`, 2026-11-21), the window was left blank
//! and only restarting the app brought it back. This reloads the page instead.
//! Takes, settings and history live in the database the core owns in this
//! process, so a reload loses at most what was on screen. A page that keeps
//! dying is left alone after a few tries, so a crash on load cannot loop.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::{Manager, Runtime};
use webkit2gtk::{WebProcessTerminationReason, WebViewExt};

/// The page is reloaded at most this many times within `CRASH_WINDOW`.
const MAX_RELOADS: usize = 3;
/// How far back crashes count towards `MAX_RELOADS`.
const CRASH_WINDOW: Duration = Duration::from_secs(60);

/// Reloads the main window's page whenever its web process crashes or runs
/// out of memory, up to `MAX_RELOADS` times a minute.
pub fn reload_after_crash<R: Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    let recent_crashes: Arc<Mutex<Vec<Instant>>> = Arc::default();

    window.with_webview(move |webview| {
        webview
            .inner()
            .connect_web_process_terminated(move |view, reason| {
                // The app ending the process itself (for example when closing) is not a crash.
                if reason == WebProcessTerminationReason::TerminatedByApi {
                    return;
                }

                let now = Instant::now();
                let mut crashes = recent_crashes
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                crashes.retain(|crashed_at| now.duration_since(*crashed_at) < CRASH_WINDOW);
                crashes.push(now);

                if crashes.len() > MAX_RELOADS {
                    log::error!(
                        "The page's web process ended again ({reason:?}); not reloading after {} crashes in a minute.",
                        crashes.len()
                    );
                    return;
                }
                log::warn!("The page's web process ended ({reason:?}); reloading the page.");
                view.reload();
            });
    })
}
