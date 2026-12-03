// SPDX-License-Identifier: AGPL-3.0-or-later

//! The backup file the learner chose, for the core's `fs.save` and `fs.pick`.
//!
//! The core's export and restore ask the driver to save or open a file
//! (`FileSystemSink`). The window asks the learner first, in Rune's own
//! dialogs (they belong to the window's thread), and sends the chosen path
//! with its request ([`crate::data::DataRequest`]); the host answers the core's
//! call with that path. No path means the learner cancelled.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use onspot_ports::CoreError;
use serde::Deserialize;
use serde_json::{Value, json};

/// The codes the Svelte host reports for the same failures.
const EXPORT_FAILED: &str = "export.failed";
const RESTORE_FAILED: &str = "restore.failed";

/// Shown when a picked path has no file name (never expected).
const FALLBACK_FILE_NAME: &str = "onspot-backup.sqlite";

/// The path the learner chose for the request in flight.
#[derive(Default)]
pub struct ChosenFile(Mutex<Option<PathBuf>>);

impl ChosenFile {
    /// Remembers the path for the core's next `fs.*` call.
    pub fn choose(&self, path: Option<PathBuf>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = path;
    }

    /// The chosen path, used once.
    fn take(&self) -> Option<PathBuf> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// `fs.save`'s payload. Its suggested `fileName` is not read: the learner
/// already chose the real name in the Save dialog.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveRequest {
    bytes_base64: String,
}

/// `fs.save`: writes the backup where the learner chose.
pub fn save(chosen: &ChosenFile, request: &SaveRequest) -> Result<Value, CoreError> {
    let Some(path) = chosen.take() else {
        return Ok(json!({ "saved": false }));
    };
    let bytes = BASE64.decode(&request.bytes_base64).map_err(|error| {
        CoreError::new(
            EXPORT_FAILED,
            format!("the backup bytes were not base64: {error}"),
        )
    })?;
    write_whole(&path, &bytes).map_err(|error| {
        CoreError::new(
            EXPORT_FAILED,
            format!("{} could not be written: {error}", path.display()),
        )
    })?;
    Ok(json!({ "saved": true }))
}

/// `fs.pick`: the chosen backup's name and bytes, or no file.
pub fn pick(chosen: &ChosenFile) -> Result<Value, CoreError> {
    let Some(path) = chosen.take() else {
        return Ok(json!({ "file": null }));
    };
    let bytes = std::fs::read(&path).map_err(|error| {
        CoreError::new(
            RESTORE_FAILED,
            format!("{} could not be read: {error}", path.display()),
        )
    })?;
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| String::from(FALLBACK_FILE_NAME));
    Ok(json!({ "file": { "fileName": file_name, "bytesBase64": BASE64.encode(bytes) } }))
}

/// Writes beside `path`, then renames over it, so a failed write never leaves
/// half a backup under the learner's chosen name.
fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut partial_name = path.file_name().unwrap_or_default().to_os_string();
    partial_name.push(".partial");
    let partial = path.with_file_name(partial_name);

    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&partial);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("onspot-rune-files-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("scratch folder");
        folder
    }

    #[test]
    fn a_saved_backup_can_be_picked_back() {
        let folder = scratch("round-trip");
        let path = folder.join("backup.sqlite");
        let chosen = ChosenFile::default();
        let request = SaveRequest {
            bytes_base64: BASE64.encode(b"SQLite format 3\0rows"),
        };

        chosen.choose(Some(path.clone()));
        assert_eq!(save(&chosen, &request).unwrap(), json!({ "saved": true }));
        assert!(!folder.join("backup.sqlite.partial").exists());

        chosen.choose(Some(path));
        let picked = pick(&chosen).unwrap();
        let _ = std::fs::remove_dir_all(&folder);

        assert_eq!(picked["file"]["fileName"], "backup.sqlite");
        let bytes = BASE64
            .decode(picked["file"]["bytesBase64"].as_str().unwrap())
            .unwrap();
        assert_eq!(bytes, b"SQLite format 3\0rows");
    }

    #[test]
    fn without_a_chosen_path_nothing_is_saved_or_picked() {
        let chosen = ChosenFile::default();
        let request = SaveRequest {
            bytes_base64: String::new(),
        };

        assert_eq!(save(&chosen, &request).unwrap(), json!({ "saved": false }));
        assert_eq!(pick(&chosen).unwrap(), json!({ "file": null }));
    }

    #[test]
    fn a_path_is_used_once() {
        let folder = scratch("once");
        let chosen = ChosenFile::default();
        chosen.choose(Some(folder.join("missing.sqlite")));

        let error = pick(&chosen).unwrap_err();
        let _ = std::fs::remove_dir_all(&folder);

        assert_eq!(error.code, RESTORE_FAILED);
        assert_eq!(pick(&chosen).unwrap(), json!({ "file": null }));
    }
}
