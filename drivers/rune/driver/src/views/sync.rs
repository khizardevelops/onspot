// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settings → Cloud sync: where the whole-database backup goes, the account
//! or server it goes to, and Sync now (the Svelte `SyncSection`). Errors and
//! results show under the row whose action caused them.

use onspot_app::{SyncChoice, SyncComparison};
use rune::{El, TextEdit, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Select, TextInput};

use super::data::with_outcome;
use super::format;
use super::parts::{caption, section, setting_row, value};
use super::settings::{CREDENTIALS_HOME, picker, setting_text_row};
use crate::app::State;
use crate::data::sync::{
    FeedbackPlace, GOOGLE_DRIVE, SYNC_OFF, SyncAction, SyncPanel, WEBDAV, WEBDAV_PASSWORD_SLOT,
    WEBDAV_USERNAME_SLOT, google_drive_offered,
};
use crate::theme::Theme;

const PROVIDER_PICKER: &str = "pick-sync-provider";

/// A destination: stored value, label, and what it means.
struct Destination {
    value: &'static str,
    label: &'static str,
    detail: &'static str,
}

const OFF: Destination = Destination {
    value: SYNC_OFF,
    label: "Off",
    detail: "Export and restore .sqlite files by hand",
};
const DRIVE: Destination = Destination {
    value: GOOGLE_DRIVE,
    label: "Google Drive",
    detail: "An app-private folder, hidden from your normal Drive listing",
};
const DAV: Destination = Destination {
    value: WEBDAV,
    label: "WebDAV",
    detail: "Nextcloud, ownCloud, pCloud and other WebDAV servers",
};

pub fn section_view(state: &State, theme: &Theme, overlays: &mut Vec<El>) -> El {
    let provider = state.settings.sync_provider.as_str();
    let sync = &state.data.sync;

    let mut rows = vec![destination_row(state, theme, overlays)];
    match provider {
        GOOGLE_DRIVE => rows.push(google_row(sync, theme)),
        WEBDAV => rows.extend(webdav_rows(state, theme)),
        _ => {}
    }
    if provider != SYNC_OFF {
        rows.push(match &sync.conflict {
            Some(comparison) => conflict(theme, comparison),
            None => sync_now_row(sync, theme),
        });
    }

    section(theme, "cloud-sync", "Cloud sync", None, rows)
}

fn destination_row(state: &State, theme: &Theme, overlays: &mut Vec<El>) -> El {
    let current = state.settings.sync_provider.as_str();
    // Google Drive needs a client id built in; a destination chosen on
    // another device still shows, with its explanation below.
    let destinations: Vec<&Destination> = [&OFF, &DRIVE, &DAV]
        .into_iter()
        .filter(|choice| {
            choice.value != GOOGLE_DRIVE || google_drive_offered() || current == GOOGLE_DRIVE
        })
        .collect();
    let labels: Vec<&str> = destinations.iter().map(|choice| choice.label).collect();
    let details: Vec<Option<&str>> = destinations
        .iter()
        .map(|choice| Some(choice.detail))
        .collect();
    let chosen = destinations
        .iter()
        .find(|choice| choice.value == current)
        .map(|choice| choice.label);

    let select = picker(
        Select::new(PROVIDER_PICKER, &labels),
        state,
        PROVIDER_PICKER,
    )
    .label("Cloud sync destination")
    .details(&details)
    .current(chosen)
    .menu_width(320.0)
    .on_choose(|state: &mut State, label: &str, _: &mut Tx| {
        let chosen = [&OFF, &DRIVE, &DAV]
            .into_iter()
            .find(|choice| choice.label == label)
            .map(|choice| choice.value);
        if let Some(value) = chosen {
            state.choose_sync_provider(value);
        }
        state.open_picker = None;
    })
    .build(&theme.kit, overlays);

    setting_row(
        theme,
        "row-sync-destination",
        "Destination",
        Some(
            "A whole-database backup in your own cloud account. Nothing passes through an onspot server.",
        ),
        select,
    )
}

fn google_row(sync: &SyncPanel, theme: &Theme) -> El {
    if !google_drive_offered() {
        return setting_row(
            theme,
            "row-google-account",
            "Google account",
            Some(
                "This build of onspot has no Google sign-in. Use WebDAV here, or export a backup \
                 by hand.",
            ),
            el(),
        );
    }

    let control = if sync.running == Some(SyncAction::Connect) {
        row()
            .key("controls")
            .gap(8.0)
            .center_y()
            .child(value(theme, "waiting", "Finish signing in in your browser"))
            .child(action_button(
                theme,
                "connect",
                "Waiting for Google…",
                true,
                |state| {
                    state.connect_sync();
                },
            ))
    } else if sync.shows_connected() {
        let label = sync.account.as_deref().unwrap_or_default();
        row()
            .key("controls")
            .gap(8.0)
            .center_y()
            .child(value(theme, "connected", &format!("Connected as {label}")))
            .child(disconnect_button(sync, theme, "Disconnect"))
    } else {
        let words = if sync.account.is_some() {
            "Connect again"
        } else {
            "Connect"
        };
        row().key("controls").child(action_button(
            theme,
            "connect",
            words,
            sync.busy(),
            |state| state.connect_sync(),
        ))
    };

    with_outcome(
        theme,
        "google-account",
        setting_row(
            theme,
            "row-google-account",
            "Google account",
            Some(
                "Only the app-private folder is requested. The backup never appears in your normal Drive listing.",
            ),
            control,
        ),
        sync.feedback_at(FeedbackPlace::Account),
    )
}

fn webdav_rows(state: &State, theme: &Theme) -> Vec<El> {
    let sync = &state.data.sync;
    let connection_hint = match (&sync.account, sync.shows_connected()) {
        (Some(label), true) => format!("Connected to {label}"),
        _ => String::from("Checks that onspot can reach the folder with this login"),
    };
    let testing = sync.running == Some(SyncAction::Connect);
    let mut controls = row()
        .key("controls")
        .gap(8.0)
        .center_y()
        .child(action_button(
            theme,
            "test-connection",
            if testing {
                "Testing…"
            } else {
                "Test connection"
            },
            sync.busy(),
            |state| state.connect_sync(),
        ));
    if sync.account.is_some() {
        controls = controls.child(disconnect_button(sync, theme, "Forget"));
    }

    vec![
        setting_text_row(
            state,
            theme,
            "webdavUrl",
            "webdav-url",
            "Server URL",
            "Your WebDAV folder's address",
            "https://cloud.example.com/remote.php/dav/files/you",
        ),
        setting_text_row(
            state,
            theme,
            "webdavPath",
            "webdav-path",
            "Backup path",
            "Where the backup is kept inside that folder",
            "/onspot/onspot.sqlite",
        ),
        login_row(state, theme, WEBDAV_USERNAME_SLOT, "Username", false),
        login_row(state, theme, WEBDAV_PASSWORD_SLOT, "Password", true),
        with_outcome(
            theme,
            "webdav-connection",
            setting_row(
                theme,
                "row-webdav-connection",
                "Connection",
                Some(connection_hint.as_str()),
                controls,
            ),
            sync.feedback_at(FeedbackPlace::Account),
        ),
    ]
}

/// One half of the WebDAV login, kept in the credential store like an API
/// key: typed here, never shown again, replaced by typing a new one.
fn login_row(state: &State, theme: &Theme, slot: &'static str, label: &str, secure: bool) -> El {
    let saved = state.key_status.get(slot).copied().unwrap_or(false);
    let empty = TextEdit::default();
    let draft = state.key_drafts.get(slot).unwrap_or(&empty);
    let typing = !draft.text.trim().is_empty();

    let placeholder = match (saved, secure) {
        (true, _) => "Saved · type to replace it",
        (false, true) => "App password",
        (false, false) => "Your WebDAV username",
    };
    let mut field = TextInput::new(draft)
        .label(label)
        .placeholder(placeholder)
        .width(Some(260.0))
        .on_edit(move |state: &mut State| state.key_drafts.entry(slot).or_default())
        .on_submit(move |state: &mut State, _: &mut Tx| state.save_key(slot));
    if secure {
        field = field.secure();
    }

    let mut controls = row()
        .key("controls")
        .gap(8.0)
        .center_y()
        .child(field.build(&theme.kit).key(format!("login-{slot}")));
    if typing {
        controls = controls.child(
            Button::new("Save")
                .on_press(move |state: &mut State| state.save_key(slot))
                .build(&theme.kit)
                .key("save"),
        );
    }
    let hint = format!("{CREDENTIALS_HOME}, never in your practice data");
    setting_row(
        theme,
        &format!("row-{slot}"),
        label,
        Some(hint.as_str()),
        controls,
    )
}

fn sync_now_row(sync: &SyncPanel, theme: &Theme) -> El {
    let status = match sync.sync_blocker() {
        Some(blocker) => blocker.to_owned(),
        None => match &sync.last_synced_at {
            Some(at) => format!("Last synced {}", format::date(at)),
            None => String::from("Not synced yet"),
        },
    };
    let syncing = sync.running == Some(SyncAction::Sync);
    let controls = row()
        .key("controls")
        .gap(12.0)
        .center_y()
        .child(value(theme, "status", &status))
        .child(action_button(
            theme,
            "sync-now",
            if syncing { "Syncing…" } else { "Sync now" },
            !sync.can_sync() || sync.busy(),
            |state| state.sync_now(),
        ));

    with_outcome(
        theme,
        "sync",
        setting_row(
            theme,
            "row-sync-now",
            "Sync now",
            Some(
                "Compares this device with the cloud copy. Uploading is safe; using the cloud \
                 copy replaces local data and always asks first.",
            ),
            controls,
        ),
        sync.feedback_at(FeedbackPlace::Sync),
    )
}

/// Which copy to keep when both changed: each copy with what is known about
/// it and its own button; Cancel leaves both alone (`SyncConflictDialog`).
fn conflict(theme: &Theme, comparison: &SyncComparison) -> El {
    let first_sync = comparison.last_synced_at.is_none();
    let (title, description) = if first_sync {
        (
            "Cloud backup found",
            "This device has not synced with this backup before. Choose the copy to keep; the \
             other is overwritten.",
        )
    } else if comparison.has_local_changes {
        (
            "Both copies changed",
            "This device and the cloud backup were both changed since the last sync. Choose the \
             copy to keep; the other is overwritten.",
        )
    } else {
        (
            "The cloud copy changed",
            "The cloud backup was changed since the last sync. Keep this device's copy, or use \
             the cloud copy.",
        )
    };

    let size =
        |bytes: Option<u64>| bytes.map_or_else(|| String::from("Size unknown"), format::bytes);
    let local_synced = match &comparison.last_synced_at {
        Some(at) => format!("Last synced {}", format::date(at)),
        None => String::from("Not synced yet"),
    };
    let remote_changed = comparison
        .remote
        .as_ref()
        .filter(|remote| !remote.modified_at.is_empty())
        .map_or_else(
            || String::from("Change date unknown"),
            |remote| format!("Changed {}", format::date(&remote.modified_at)),
        );

    let this_device = copy_column(
        theme,
        "this-device",
        "This device",
        [size(comparison.local_size), local_synced],
        "Uploads it over the cloud backup.",
        Button::new("Keep this device")
            .on_press(|state: &mut State| state.choose_sync_copy(SyncChoice::Upload))
            .build(&theme.kit)
            .key("keep-this-device"),
    );
    let cloud_copy = copy_column(
        theme,
        "cloud-copy",
        "Cloud copy",
        [
            size(comparison.remote.as_ref().and_then(|remote| remote.size)),
            remote_changed,
        ],
        "Replaces every session, recording and setting on this device.",
        Button::new("Use cloud copy")
            .variant(ButtonVariant::Danger)
            .on_press(|state: &mut State| state.choose_sync_copy(SyncChoice::Download))
            .build(&theme.kit)
            .key("use-cloud-copy"),
    );

    col()
        .key("sync-conflict")
        .w_full()
        .py(10.0)
        .gap(10.0)
        .role("alert")
        .child(
            text(title)
                .key("title")
                .font(theme.kit.ty.ui_medium)
                .color(theme.desk.ink),
        )
        .child(caption(theme, "description", description))
        .child(
            row()
                .key("copies")
                .w_full()
                .gap(16.0)
                .child(this_device)
                .child(cloud_copy),
        )
        .child(
            // In a row, so it lines up with the copies' buttons.
            row().key("dismiss").child(
                Button::new("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .on_press(|state: &mut State| state.dismiss_sync_conflict())
                    .build(&theme.kit)
                    .key("keep-both"),
            ),
        )
}

fn copy_column(
    theme: &Theme,
    key: &str,
    name: &str,
    facts: [String; 2],
    effect: &str,
    choose: El,
) -> El {
    col()
        .key(key)
        .grow(1.0)
        .min_w(0.0)
        .gap(4.0)
        .child(
            text(name)
                .key("name")
                .font(theme.kit.ty.body_medium)
                .color(theme.desk.ink),
        )
        .child(caption(theme, "size", &facts[0]))
        .child(caption(theme, "when", &facts[1]))
        .child(caption(theme, "effect", effect))
        .child(row().key("choose").pt(4.0).child(choose))
}

fn action_button(
    theme: &Theme,
    key: &str,
    words: &str,
    disabled: bool,
    press: impl Fn(&mut State) + 'static,
) -> El {
    Button::new(words)
        .disabled(disabled)
        .on_press(press)
        .build(&theme.kit)
        .key(key)
}

fn disconnect_button(sync: &SyncPanel, theme: &Theme, words: &str) -> El {
    let words = if sync.running == Some(SyncAction::Disconnect) {
        "Forgetting…"
    } else {
        words
    };
    Button::new(words)
        .variant(ButtonVariant::Ghost)
        .disabled(sync.busy())
        .on_press(|state: &mut State| state.disconnect_sync())
        .build(&theme.kit)
        .key("disconnect")
}
