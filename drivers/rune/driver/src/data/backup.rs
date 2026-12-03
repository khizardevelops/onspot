// SPDX-License-Identifier: AGPL-3.0-or-later

//! A backup file of everything, and putting one back (Settings → Your data).
//!
//! The window asks the learner where to save or which file to open, then
//! hands the core that answer with the request: a dialog belongs to the
//! window's thread, while the core's `fs.save` and `fs.pick` calls are
//! answered on host threads. On the web the page asks instead, so requests
//! carry no path there.

use std::path::PathBuf;

use rune::{FileDialogOptions, FileDialogResult, Tx};
use serde::Deserialize;

use super::{DataRequest, Outcome};
use crate::app::State;
use crate::model::{CoreError, Request};

/// On the web the page's own pickers ask (the browser has no path to give),
/// so the window skips Rune's dialogs there.
const PAGE_ASKS_FOR_FILES: bool = cfg!(target_arch = "wasm32");

/// The file type a backup is saved as and opened from.
const BACKUP_FILTER_NAME: &str = "onspot backup (SQLite)";
const BACKUP_EXTENSIONS: &[&str] = &["sqlite"];

/// The driver's code for a dialog the system could not show.
const DIALOG_FAILED: &str = "driver.file_dialog_failed";

/// `export.database`'s answer.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    /// False when the learner cancelled the page's Save dialog.
    pub saved: bool,
    pub file_name: String,
}

/// `restore.confirm`'s answer: what the device holds now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct RestoredCounts {
    pub sessions: u32,
    /// Takes across those sessions.
    pub attempts: u32,
}

/// The Export row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BackupPanel {
    pub step: BackupStep,
    /// How the last backup ended, under the row.
    pub outcome: Option<Outcome>,
}

/// Where a backup is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackupStep {
    #[default]
    Idle,
    /// The Save dialog is open.
    ChoosingFile,
    /// The core is writing the file.
    Saving,
}

/// The Restore row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RestorePanel {
    pub step: RestoreStep,
    /// How the last restore ended, under the row.
    pub outcome: Option<Outcome>,
}

/// Where a restore is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RestoreStep {
    #[default]
    Idle,
    /// The Open dialog is open.
    ChoosingFile,
    /// The core is reading and checking the chosen file.
    Checking,
    /// A valid backup waits for the learner to confirm replacing everything.
    Staged { file_name: String },
    /// The core is replacing this device's data.
    Restoring,
}

impl State {
    /// Asks where to save a backup of everything, then has the core write it.
    pub fn export_database(&mut self, tx: &mut Tx) {
        if self.data.backup.step != BackupStep::Idle {
            return;
        }
        self.data.backup.outcome = None;
        if PAGE_ASKS_FOR_FILES {
            self.export_to(None);
            return;
        }

        self.data.backup.step = BackupStep::ChoosingFile;
        let options = FileDialogOptions {
            title: String::from("Export onspot database"),
            file_name: Some(onspot_app::backup_file_name(&onspot_app::backup_date())),
            ..FileDialogOptions::default()
        }
        .filter(BACKUP_FILTER_NAME, BACKUP_EXTENSIONS);
        tx.save_file(options, |state: &mut State, answer, _: &mut Tx| {
            state.backup_destination_chosen(answer);
        });
    }

    /// Takes the Save dialog's answer: a path to write, or nothing (cancelled).
    pub fn backup_destination_chosen(&mut self, answer: FileDialogResult) {
        match answer {
            Ok(Some(path)) => self.export_to(Some(path)),
            Ok(None) => self.data.backup.step = BackupStep::Idle,
            Err(error) => {
                self.data.backup.step = BackupStep::Idle;
                self.data.backup.outcome = Some(dialog_failed(&error));
            }
        }
    }

    fn export_to(&mut self, path: Option<PathBuf>) {
        self.data.backup.step = BackupStep::Saving;
        self.send(Request::Data(DataRequest::Export { path }));
    }

    /// Asks which backup to restore, then has the core check and hold it.
    pub fn choose_restore(&mut self, tx: &mut Tx) {
        if self.data.restore.step != RestoreStep::Idle {
            return;
        }
        self.data.restore.outcome = None;
        if PAGE_ASKS_FOR_FILES {
            self.stage_restore(None);
            return;
        }

        self.data.restore.step = RestoreStep::ChoosingFile;
        let options = FileDialogOptions {
            title: String::from("Restore an onspot database"),
            ..FileDialogOptions::default()
        }
        .filter(BACKUP_FILTER_NAME, BACKUP_EXTENSIONS);
        tx.open_file(options, |state: &mut State, answer, _: &mut Tx| {
            state.restore_file_chosen(answer);
        });
    }

    /// Takes the Open dialog's answer: the backup to check, or nothing (cancelled).
    pub fn restore_file_chosen(&mut self, answer: FileDialogResult) {
        match answer {
            Ok(Some(path)) => self.stage_restore(Some(path)),
            Ok(None) => self.data.restore.step = RestoreStep::Idle,
            Err(error) => {
                self.data.restore.step = RestoreStep::Idle;
                self.data.restore.outcome = Some(dialog_failed(&error));
            }
        }
    }

    fn stage_restore(&mut self, path: Option<PathBuf>) {
        self.data.restore.step = RestoreStep::Checking;
        self.send(Request::Data(DataRequest::StageRestore { path }));
    }

    /// Replaces this device's data with the backup the learner confirmed.
    pub fn confirm_restore(&mut self) {
        if !matches!(self.data.restore.step, RestoreStep::Staged { .. }) {
            return;
        }
        self.data.restore.step = RestoreStep::Restoring;
        self.send(Request::Data(DataRequest::ConfirmRestore));
    }

    /// Keeps this device's data and drops the held backup.
    pub fn cancel_restore(&mut self) {
        if !matches!(self.data.restore.step, RestoreStep::Staged { .. }) {
            return;
        }
        self.data.restore.step = RestoreStep::Idle;
        self.send(Request::Data(DataRequest::CancelRestore));
    }

    /// Adopts how a backup ended.
    pub(super) fn take_exported(&mut self, result: Result<Exported, CoreError>) {
        self.data.backup.step = BackupStep::Idle;
        self.data.backup.outcome = match result {
            Ok(exported) if exported.saved => {
                Some(Outcome::Done(format!("Saved {}", exported.file_name)))
            }
            Ok(_) => None,
            Err(error) => {
                eprintln!("[onspot-rune] the backup failed: {error}");
                Some(Outcome::Failed(error))
            }
        };
    }

    /// Adopts the checked backup, which now waits for the learner's answer.
    pub(super) fn take_staged_restore(&mut self, result: Result<Option<String>, CoreError>) {
        self.data.restore.step = match result {
            Ok(Some(file_name)) => RestoreStep::Staged { file_name },
            Ok(None) => RestoreStep::Idle,
            Err(error) => {
                eprintln!("[onspot-rune] the backup could not be opened: {error}");
                self.data.restore.outcome = Some(Outcome::Failed(error));
                RestoreStep::Idle
            }
        };
    }

    /// Adopts how a restore ended; on success everything is read again.
    pub(super) fn take_restored(&mut self, result: Result<RestoredCounts, CoreError>) {
        self.data.restore.step = RestoreStep::Idle;
        match result {
            Ok(counts) => {
                self.data.restore.outcome = Some(Outcome::Done(restored_words(counts)));
                self.reload_replaced_database();
            }
            Err(error) => {
                eprintln!("[onspot-rune] the restore failed: {error}");
                self.data.restore.outcome = Some(Outcome::Failed(error));
            }
        }
    }
}

/// "Restored 3 sessions and 12 takes".
fn restored_words(counts: RestoredCounts) -> String {
    format!(
        "Restored {} and {}",
        counted(counts.sessions, "session"),
        counted(counts.attempts, "take")
    )
}

/// "1 take", "12 takes".
fn counted(count: u32, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

fn dialog_failed(error: &rune::FileDialogError) -> Outcome {
    eprintln!("[onspot-rune] a file dialog could not open: {error}");
    Outcome::Failed(CoreError::new(DIALOG_FAILED, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restore_reads_back_what_it_put_on_the_device() {
        let one = RestoredCounts {
            sessions: 1,
            attempts: 12,
        };
        assert_eq!(restored_words(one), "Restored 1 session and 12 takes");
        let none = RestoredCounts {
            sessions: 0,
            attempts: 1,
        };
        assert_eq!(restored_words(none), "Restored 0 sessions and 1 take");
    }
}
