// SPDX-License-Identifier: AGPL-3.0-or-later

//! The learner's data as a whole: a backup file of everything, putting one
//! back ([`backup`]), and keeping a copy in their own cloud ([`sync`]).
//! Settings → Your data and Cloud sync.
//!
//! The core owns these flows and their checks (`export.database`,
//! `restore.*`, `sync.*`). The window decides what to ask for; whoever runs
//! the request supplies what only the device has: the file the learner chose,
//! the WebDAV login from the credential store, Google's sign-in.
//!
//! This module is portable: the native core thread and the web shell send
//! the same commands ([`DataRequest::command`]) and read the same answers
//! ([`DataReply::from_response`]).

pub mod backup;
pub mod sync;

use std::path::PathBuf;

use onspot_app::SyncChoice;
use onspot_bridge::portability::{EXPORT_DATABASE, RESTORE_CANCEL, RESTORE_CONFIRM, RESTORE_PICK};
use onspot_bridge::records::SYNC_METADATA;
use onspot_bridge::sync::{SYNC_ACCOUNT, SYNC_CONNECT, SYNC_DISCONNECT, SYNC_NOW};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub use self::backup::{
    BackupPanel, BackupStep, Exported, RestorePanel, RestoreStep, RestoredCounts,
};
pub use self::sync::{SyncOutcome, SyncPanel, SyncTarget};
use crate::app::State;
use crate::model::CoreError;

/// Everything Settings shows about the learner's data.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DataPanel {
    pub backup: BackupPanel,
    pub restore: RestorePanel,
    pub sync: SyncPanel,
}

/// How an action ended, in the line under its row.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Done(String),
    Failed(CoreError),
}

/// What the window asks of the core about the learner's data.
#[derive(Debug, Clone, PartialEq)]
pub enum DataRequest {
    /// Writes a backup of everything to `path`, chosen in a Save dialog
    /// (`None`: the page asks where).
    Export { path: Option<PathBuf> },
    /// Reads and checks the backup at `path` and holds it until the learner
    /// confirms (`None`: the page asks which file).
    StageRestore { path: Option<PathBuf> },
    /// Replaces this device's data with the backup being held.
    ConfirmRestore,
    /// Drops the backup being held; nothing on the device changes.
    CancelRestore,
    /// The account `target` is connected as, if any.
    SyncAccount { target: SyncTarget },
    /// When this device last synced with `provider`.
    SyncStatus { provider: String },
    /// Signs in (Google Drive) or tests the login (WebDAV).
    SyncConnect { target: SyncTarget },
    /// Forgets this device's sign-in; the cloud copy stays.
    SyncDisconnect { target: SyncTarget },
    /// Compares this device with the cloud copy and moves the newer one;
    /// `choice` is the learner's answer after a conflict.
    SyncNow {
        target: SyncTarget,
        choice: Option<SyncChoice>,
    },
}

impl DataRequest {
    /// The file the learner chose, which the host hands the core.
    pub fn chosen_path(&self) -> Option<PathBuf> {
        match self {
            Self::Export { path } | Self::StageRestore { path } => path.clone(),
            _ => None,
        }
    }

    /// The sync destination, for the runner to add the stored login to.
    pub fn sync_target_mut(&mut self) -> Option<&mut SyncTarget> {
        match self {
            Self::SyncAccount { target }
            | Self::SyncConnect { target }
            | Self::SyncDisconnect { target }
            | Self::SyncNow { target, .. } => Some(target),
            _ => None,
        }
    }

    /// The core command this request runs, and its payload.
    pub fn command(&self) -> (&'static str, Value) {
        match self {
            Self::Export { .. } => (EXPORT_DATABASE, Value::Null),
            Self::StageRestore { .. } => (RESTORE_PICK, Value::Null),
            Self::ConfirmRestore => (RESTORE_CONFIRM, Value::Null),
            Self::CancelRestore => (RESTORE_CANCEL, Value::Null),
            Self::SyncAccount { target } => (SYNC_ACCOUNT, target.payload()),
            Self::SyncStatus { provider } => (SYNC_METADATA, json!({ "provider": provider })),
            Self::SyncConnect { target } => (SYNC_CONNECT, target.payload()),
            Self::SyncDisconnect { target } => (SYNC_DISCONNECT, target.payload()),
            Self::SyncNow { target, choice } => {
                let mut payload = target.payload();
                payload["choice"] = json!(choice);
                (SYNC_NOW, payload)
            }
        }
    }
}

/// What the core answered about the learner's data.
#[derive(Debug, Clone, PartialEq)]
pub enum DataReply {
    /// The backup was written (`saved`), or the page's dialog was cancelled.
    Exported(Result<Exported, CoreError>),
    /// The chosen backup is valid and held; `None` when the page's picker was cancelled.
    RestoreStaged(Result<Option<String>, CoreError>),
    /// What the restored database holds.
    Restored(Result<RestoredCounts, CoreError>),
    /// The held backup was dropped.
    RestoreCancelled,
    /// A sync answer, tagged with the provider it was about: the learner may
    /// have chosen another destination while it was in flight.
    Sync {
        provider: String,
        answer: SyncAnswer,
    },
}

/// The core's answer to one sync request.
#[derive(Debug, Clone, PartialEq)]
pub enum SyncAnswer {
    /// The connected account's label; `None` when this device must connect.
    Account(Result<Option<String>, CoreError>),
    /// When this device last synced (RFC 3339); `None` when it never has.
    Status(Result<Option<String>, CoreError>),
    Connected(Result<String, CoreError>),
    Disconnected(Result<(), CoreError>),
    Synced(Result<SyncOutcome, CoreError>),
}

impl DataReply {
    /// Reads the core's answer to `request`.
    pub fn from_response(request: &DataRequest, response: Result<Value, CoreError>) -> Self {
        let sync = |provider: &str, answer: SyncAnswer| Self::Sync {
            provider: provider.to_owned(),
            answer,
        };
        match request {
            DataRequest::Export { .. } => Self::Exported(response.and_then(decode)),
            DataRequest::StageRestore { .. } => Self::RestoreStaged(
                response
                    .and_then(decode::<StagedWire>)
                    .map(|staged| staged.file_name),
            ),
            DataRequest::ConfirmRestore => Self::Restored(response.and_then(decode)),
            DataRequest::CancelRestore => Self::RestoreCancelled,
            DataRequest::SyncAccount { target } => sync(
                &target.provider,
                SyncAnswer::Account(
                    response
                        .and_then(decode::<LabelWire>)
                        .map(|wire| wire.label),
                ),
            ),
            DataRequest::SyncStatus { provider } => sync(
                provider,
                SyncAnswer::Status(
                    response
                        .and_then(decode::<MetadataWire>)
                        .map(|wire| wire.metadata.and_then(|metadata| metadata.last_synced_at)),
                ),
            ),
            DataRequest::SyncConnect { target } => sync(
                &target.provider,
                SyncAnswer::Connected(
                    response
                        .and_then(decode::<LabelWire>)
                        .map(|wire| wire.label.unwrap_or_default()),
                ),
            ),
            DataRequest::SyncDisconnect { target } => sync(
                &target.provider,
                SyncAnswer::Disconnected(response.map(|_| ())),
            ),
            DataRequest::SyncNow { target, .. } => sync(
                &target.provider,
                SyncAnswer::Synced(response.and_then(decode)),
            ),
        }
    }
}

impl State {
    /// Folds the core's answer about the learner's data into Settings.
    pub(crate) fn apply_data(&mut self, reply: DataReply) {
        match reply {
            DataReply::Exported(result) => self.take_exported(result),
            DataReply::RestoreStaged(result) => self.take_staged_restore(result),
            DataReply::Restored(result) => self.take_restored(result),
            DataReply::RestoreCancelled => {}
            DataReply::Sync { provider, answer } => self.take_sync(&provider, answer),
        }
    }
}

/// `restore.pick`'s answer.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StagedWire {
    file_name: Option<String>,
}

/// `sync.account` and `sync.connect`'s answer.
#[derive(Deserialize)]
struct LabelWire {
    label: Option<String>,
}

/// `sync.metadata`'s answer.
#[derive(Deserialize)]
struct MetadataWire {
    metadata: Option<MetadataFields>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MetadataFields {
    last_synced_at: Option<String>,
}

fn decode<T: DeserializeOwned>(response: Value) -> Result<T, CoreError> {
    serde_json::from_value(response)
        .map_err(|error| CoreError::new("driver.unexpected_response", error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_backup_request_runs_its_core_command() {
        let export = DataRequest::Export {
            path: Some(PathBuf::from("/tmp/a.sqlite")),
        };
        assert_eq!(export.command().0, EXPORT_DATABASE);
        assert_eq!(export.chosen_path(), Some(PathBuf::from("/tmp/a.sqlite")));
        assert_eq!(
            DataRequest::StageRestore { path: None }.command().0,
            RESTORE_PICK
        );
        assert_eq!(DataRequest::ConfirmRestore.command().0, RESTORE_CONFIRM);
        assert_eq!(DataRequest::ConfirmRestore.chosen_path(), None);
    }

    #[test]
    fn the_backup_answers_read_as_replies() {
        let exported = DataReply::from_response(
            &DataRequest::Export { path: None },
            Ok(json!({ "saved": true, "fileName": "onspot-backup-2026-12-03.sqlite" })),
        );
        assert_eq!(
            exported,
            DataReply::Exported(Ok(Exported {
                saved: true,
                file_name: String::from("onspot-backup-2026-12-03.sqlite"),
            }))
        );

        let cancelled_pick = DataReply::from_response(
            &DataRequest::StageRestore { path: None },
            Ok(json!({ "fileName": null })),
        );
        assert_eq!(cancelled_pick, DataReply::RestoreStaged(Ok(None)));

        let restored = DataReply::from_response(
            &DataRequest::ConfirmRestore,
            Ok(json!({ "sessions": 1, "attempts": 12 })),
        );
        assert_eq!(
            restored,
            DataReply::Restored(Ok(RestoredCounts {
                sessions: 1,
                attempts: 12
            }))
        );
    }

    #[test]
    fn a_malformed_answer_is_an_unexpected_response() {
        let reply = DataReply::from_response(
            &DataRequest::ConfirmRestore,
            Ok(json!({ "restored": true })),
        );
        let DataReply::Restored(Err(error)) = reply else {
            panic!("expected an error");
        };
        assert_eq!(error.code, "driver.unexpected_response");
    }

    #[test]
    fn a_sync_now_payload_is_the_flattened_target_and_the_choice() {
        let target = SyncTarget::webdav("https://dav.example.com/files/me", "/onspot.sqlite")
            .with_login("me", "secret");
        let (command, payload) = DataRequest::SyncNow {
            target,
            choice: Some(SyncChoice::Download),
        }
        .command();

        assert_eq!(command, SYNC_NOW);
        assert_eq!(payload["provider"], "webdav");
        assert_eq!(
            payload["webdav"]["baseUrl"],
            "https://dav.example.com/files/me"
        );
        assert_eq!(payload["webdav"]["username"], "me");
        assert_eq!(payload["choice"], "download");
    }

    #[test]
    fn sync_answers_are_tagged_with_their_provider() {
        let status = DataReply::from_response(
            &DataRequest::SyncStatus {
                provider: String::from("webdav"),
            },
            Ok(
                json!({ "metadata": { "provider": "webdav", "lastSyncedAt": "2026-12-01T10:00:00Z" } }),
            ),
        );
        assert_eq!(
            status,
            DataReply::Sync {
                provider: String::from("webdav"),
                answer: SyncAnswer::Status(Ok(Some(String::from("2026-12-01T10:00:00Z")))),
            }
        );

        let never = DataReply::from_response(
            &DataRequest::SyncStatus {
                provider: String::from("google-drive"),
            },
            Ok(json!({ "metadata": null })),
        );
        assert!(matches!(
            never,
            DataReply::Sync {
                answer: SyncAnswer::Status(Ok(None)),
                ..
            }
        ));
    }
}
