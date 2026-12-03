// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words a learner reads when something fails.
//!
//! The core and the bridge return stable error codes and a diagnostic that is
//! never shown (BRIDGE.md's error-code rule); each driver owns the sentence a
//! code becomes. English first; translations come with the driver's i18n.

/// One learner-facing explanation of a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorCopy {
    /// What went wrong, in a few words.
    pub title: &'static str,
    /// What it means for the learner, and what to try.
    pub detail: &'static str,
}

/// Said for any code the table does not know yet.
const FALLBACK: ErrorCopy = ErrorCopy {
    title: "Something went wrong",
    detail: "onspot hit a problem it did not expect. Your saved work is untouched; try again, \
             and if it keeps happening, report it with the code below.",
};

/// Every code the Rune driver's screens can meet, worded for a learner.
const TABLE: &[(&str, ErrorCopy)] = &[
    (
        "storage.open_failed",
        ErrorCopy {
            title: "Could not open your practice data",
            detail: "onspot could not open its database file. Check that the disk is not full \
                     and that this folder is yours to write to.",
        },
    ),
    (
        "storage.migration_failed",
        ErrorCopy {
            title: "Could not update your practice data",
            detail: "Your database could not be brought up to this version of onspot. Nothing \
                     was changed; a newer onspot may have written it.",
        },
    ),
    (
        "storage.failed",
        ErrorCopy {
            title: "Could not read or save",
            detail: "onspot could not reach its database just now. Try again in a moment.",
        },
    ),
    (
        "bridge.store_failed",
        ErrorCopy {
            title: "Could not read or save",
            detail: "onspot could not reach its database just now. Try again in a moment.",
        },
    ),
    (
        "insights.persistence_failed",
        ErrorCopy {
            title: "Could not build your insights",
            detail: "Your past sessions could not be read to find repeated mistakes. Your \
                     history itself is untouched.",
        },
    ),
    (
        "bridge.unavailable",
        ErrorCopy {
            title: "Not available here yet",
            detail: "This part of onspot is not part of the desktop app yet.",
        },
    ),
    (
        "bridge.unknown_command",
        ErrorCopy {
            title: "Not available in this version",
            detail: "This build of onspot does not know how to do that. Updating may help.",
        },
    ),
    (
        "bridge.invalid_payload",
        ErrorCopy {
            title: "Something went wrong",
            detail: "onspot sent itself a request it could not read. This is a bug; please \
                     report it with the code below.",
        },
    ),
    (
        "driver.unexpected_response",
        ErrorCopy {
            title: "Something went wrong",
            detail: "onspot received an answer it could not read. This is a bug; please report \
                     it with the code below.",
        },
    ),
    (
        "export.failed",
        ErrorCopy {
            title: "Could not save the backup",
            detail: "onspot could not write the file where you chose. Check that the disk has \
                     space and that you can save to that folder, then try again.",
        },
    ),
    (
        "export.not_sqlite",
        ErrorCopy {
            title: "Could not make a backup",
            detail: "Your database could not be read as an onspot backup, so nothing was \
                     saved. Report it with the code below.",
        },
    ),
    (
        "export.not_onspot",
        ErrorCopy {
            title: "Could not make a backup",
            detail: "Your database could not be read as an onspot backup, so nothing was \
                     saved. Report it with the code below.",
        },
    ),
    (
        "storage.snapshot_failed",
        ErrorCopy {
            title: "Could not copy your data",
            detail: "onspot could not copy its database. Nothing was replaced; check that the \
                     disk has space and try again.",
        },
    ),
    (
        "restore.failed",
        ErrorCopy {
            title: "Could not open that file",
            detail: "onspot could not read the file you chose. Check that it is still there and \
                     try again.",
        },
    ),
    (
        "restore.not_sqlite",
        ErrorCopy {
            title: "Not a database file",
            detail: "That file is not an SQLite database. Choose a .sqlite backup that onspot \
                     exported. Your data is unchanged.",
        },
    ),
    (
        "restore.not_onspot",
        ErrorCopy {
            title: "Not an onspot backup",
            detail: "That database was not made by onspot. Your data is unchanged.",
        },
    ),
    (
        "restore.not_staged",
        ErrorCopy {
            title: "Choose the backup again",
            detail: "The backup waiting for your answer was dropped. Choose the file again.",
        },
    ),
    (
        "driver.file_dialog_failed",
        ErrorCopy {
            title: "Could not open a file chooser",
            detail: "This desktop did not show a file chooser. On Linux onspot asks the desktop \
                     portal (xdg-desktop-portal); check that it is installed and running.",
        },
    ),
    (
        "sync.unauthorized",
        ErrorCopy {
            title: "The server refused the login",
            detail: "The WebDAV server did not accept the username or password. Check them (many \
                     servers want an app password) and test the connection again.",
        },
    ),
    (
        "sync.reconnect_required",
        ErrorCopy {
            title: "Connect to Google Drive again",
            detail: "Google no longer accepts onspot's sign-in. Press Connect again and sign in; \
                     your cloud backup is still there.",
        },
    ),
    (
        "sync.request_failed",
        ErrorCopy {
            title: "Could not reach the cloud",
            detail: "The sync server did not answer as expected. Check your connection and the \
                     server address, then try again. Your data is unchanged.",
        },
    ),
    (
        "sync.no_remote",
        ErrorCopy {
            title: "No cloud backup yet",
            detail: "There is nothing in the cloud to use yet. Keep this device's data to make \
                     the first backup.",
        },
    ),
    (
        "sync.invalid_backup",
        ErrorCopy {
            title: "The cloud copy is not usable",
            detail: "The backup in the cloud is not an onspot database, so onspot did not use \
                     it. Keep this device's data to replace it.",
        },
    ),
    (
        "sync.metadata_failed",
        ErrorCopy {
            title: "Could not read the sync record",
            detail: "onspot could not read when this device last synced. Try again; report it \
                     with the code below if it keeps happening.",
        },
    ),
    (
        "sync.webdav_url_missing",
        ErrorCopy {
            title: "Add the server address",
            detail: "Type the WebDAV server URL in Settings first.",
        },
    ),
    (
        "sync.webdav_username_missing",
        ErrorCopy {
            title: "Add the username",
            detail: "Type the WebDAV username in Settings first.",
        },
    ),
    (
        "sync.webdav_unreadable",
        ErrorCopy {
            title: "The server's answer was unreadable",
            detail: "The WebDAV server answered with something onspot could not read. Check that \
                     the URL points at a WebDAV folder.",
        },
    ),
    (
        "sync.webdav_upload_missing",
        ErrorCopy {
            title: "The upload did not arrive",
            detail: "The WebDAV server accepted the backup but did not show it afterwards. Try \
                     again; your data is unchanged.",
        },
    ),
    (
        "sync.drive_unreadable",
        ErrorCopy {
            title: "Google Drive's answer was unreadable",
            detail: "Google Drive answered with something onspot could not read. Try again in a \
                     moment.",
        },
    ),
    (
        "sync.drive_upload_missing",
        ErrorCopy {
            title: "The upload did not finish",
            detail: "Google Drive did not confirm the backup. Try again; your data is unchanged.",
        },
    ),
    (
        "sync.drive_session_missing",
        ErrorCopy {
            title: "The upload did not start",
            detail: "Google Drive did not open an upload. Try again in a moment.",
        },
    ),
    (
        "sync.unknown_provider",
        ErrorCopy {
            title: "Choose where to sync",
            detail: "Pick Google Drive or WebDAV in Settings first.",
        },
    ),
    (
        "sync.google_not_configured",
        ErrorCopy {
            title: "Google Drive is not set up in this build",
            detail: "This copy of onspot was built without a Google sign-in. Use WebDAV, or an \
                     official build.",
        },
    ),
    (
        "sync.google_sign_in_failed",
        ErrorCopy {
            title: "Google sign-in did not finish",
            detail: "The browser did not come back to onspot with a sign-in. Press Connect to \
                     try again.",
        },
    ),
    (
        "http.request_failed",
        ErrorCopy {
            title: "Could not reach the server",
            detail: "onspot could not connect. Check your internet connection and try again.",
        },
    ),
    (
        "http.keys_unavailable",
        ErrorCopy {
            title: "Could not read your saved logins",
            detail: "The system keyring did not answer. Unlock it (or start it) and try again.",
        },
    ),
    (
        "driver.browser_failed",
        ErrorCopy {
            title: "Could not open your browser",
            detail: "onspot could not open a browser for sign-in. Check that a default browser \
                     is set and try again.",
        },
    ),
    (
        "driver.thread_failed",
        ErrorCopy {
            title: "Could not start onspot",
            detail: "The system would not let onspot start its background worker. Close some \
                     apps and open onspot again.",
        },
    ),
];

/// The learner's words for `code`.
pub fn error_copy(code: &str) -> ErrorCopy {
    TABLE
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, copy)| *copy)
        .unwrap_or(FALLBACK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_code_has_its_own_words_and_an_unknown_one_falls_back() {
        assert_eq!(
            error_copy("storage.open_failed").title,
            "Could not open your practice data"
        );
        assert_eq!(error_copy("never.heard_of_it"), FALLBACK);
    }

    #[test]
    fn every_code_is_listed_once() {
        let mut codes: Vec<&str> = TABLE.iter().map(|(code, _)| *code).collect();
        codes.sort_unstable();
        let before = codes.len();
        codes.dedup();

        assert_eq!(codes.len(), before);
    }
}
