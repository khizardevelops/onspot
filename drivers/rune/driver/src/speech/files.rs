// SPDX-License-Identifier: AGPL-3.0-or-later

//! Model files on disk, shared with the Tauri app: `<app data>/models/`.
//!
//! The Tauri speech plugin keeps Whisper's weights there, so a learner who
//! already downloaded them never downloads them again. A download goes to
//! `<file>.part`, is checked against its SHA-256, and only then renamed into
//! place, so a half-written or corrupt file is never loaded (ported from
//! `drivers/mobile/tauri/plugins/speech/src/models.rs`).

use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use onspot_ports::{CancelToken, CoreError};
use sha2::{Digest, Sha256};

/// The Tauri shell's bundle identifier, which names its data folder.
const DESKTOP_IDENTIFIER: &str = "app.onspot.desktop";

/// Models only ever come from Hugging Face, as the catalog lists them.
const ALLOWED_SOURCE: &str = "https://huggingface.co/";

/// How much of a download is read between progress reports and cancel checks.
const CHUNK_BYTES: usize = 256 * 1024;

/// One file a model needs: where it comes from and the hash it must match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelDownload {
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
    pub path: PathBuf,
}

/// `<app data>/models`, the Tauri app's model folder.
pub fn models_dir() -> PathBuf {
    let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    data_dir.join(DESKTOP_IDENTIFIER).join("models")
}

/// A plain file name (no folders, no traversal), as the plugin accepts.
pub fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// Makes sure `download.path` holds the verified file, downloading it when it
/// is missing. `progress` hears bytes received and bytes expected.
pub fn ensure(
    download: &ModelDownload,
    token: &CancelToken,
    mut progress: impl FnMut(u64, u64),
) -> Result<(), CoreError> {
    if download.path.is_file() {
        return Ok(());
    }
    if !download.url.starts_with(ALLOWED_SOURCE) {
        return Err(CoreError::new(
            "speech.model_source",
            format!(
                "models are only downloaded from {ALLOWED_SOURCE}: {}",
                download.url
            ),
        ));
    }
    if let Some(folder) = download.path.parent() {
        fs::create_dir_all(folder).map_err(io_error)?;
    }

    let partial = partial_path(&download.path);
    let result = fetch_verified(download, &partial, token, &mut progress);
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result?;
    fs::rename(&partial, &download.path).map_err(io_error)
}

fn fetch_verified(
    download: &ModelDownload,
    partial: &Path,
    token: &CancelToken,
    progress: &mut impl FnMut(u64, u64),
) -> Result<(), CoreError> {
    let response = ureq::get(&download.url)
        .call()
        .map_err(|error| CoreError::new("speech.model_download", error.to_string()))?;
    let mut body = response.into_body().into_reader();
    let mut file = BufWriter::new(File::create(partial).map_err(io_error)?);
    let mut hasher = Sha256::new();
    let mut received = 0u64;
    let mut chunk = vec![0u8; CHUNK_BYTES];

    loop {
        if token.is_cancelled() {
            return Err(CoreError::new(
                "speech.cancelled",
                "the model download was cancelled",
            ));
        }
        let read = body
            .read(&mut chunk)
            .map_err(|error| CoreError::new("speech.model_download", error.to_string()))?;
        if read == 0 {
            break;
        }
        hasher.update(&chunk[..read]);
        file.write_all(&chunk[..read]).map_err(io_error)?;
        received += read as u64;
        progress(received, download.bytes);
    }
    file.flush().map_err(io_error)?;

    let digest: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if !digest.eq_ignore_ascii_case(&download.sha256) {
        return Err(CoreError::new(
            "speech.model_checksum",
            format!("{} does not match its SHA-256", download.url),
        ));
    }
    Ok(())
}

fn partial_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    path.with_file_name(name)
}

fn io_error(error: std::io::Error) -> CoreError {
    CoreError::new("speech.model_files", error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_names_are_model_files() {
        assert!(is_plain_file_name("ggml-small-q5_1.bin"));
        assert!(!is_plain_file_name("../etc/passwd"));
        assert!(!is_plain_file_name("models/a.bin"));
        assert!(!is_plain_file_name(".hidden"));
    }

    #[test]
    fn models_share_the_tauri_apps_folder() {
        assert!(models_dir().ends_with("app.onspot.desktop/models"));
    }

    #[test]
    fn a_present_file_is_never_fetched_again() {
        let folder = std::env::temp_dir().join(format!("onspot-rune-files-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("present.bin");
        fs::write(&path, b"weights").unwrap();
        // A source that would be refused proves no download was attempted.
        let download = ModelDownload {
            url: String::from("https://example.invalid/present.bin"),
            sha256: String::new(),
            bytes: 7,
            path: path.clone(),
        };

        let result = ensure(&download, &CancelToken::new(), |_, _| {});
        let _ = fs::remove_dir_all(&folder);

        assert!(result.is_ok());
    }
}
