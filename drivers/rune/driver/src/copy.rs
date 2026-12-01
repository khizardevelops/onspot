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
