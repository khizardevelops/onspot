// SPDX-License-Identifier: AGPL-3.0-or-later

//! Per-device values that never enter the database: the usage ledger, which
//! counts what this machine's keys spent.
//!
//! The file is the CLI's (`<config dir>/onspot/device.json`, one JSON object,
//! replaced whole), so the CLI and the desktop app share one budget per key.
//! Headless runs keep their values in memory.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use onspot_ports::{CoreError, DeviceStore};

/// The code for a device file that could not be read or written.
const DEVICE_STORE_FAILED: &str = "driver.device_store";

/// The CLI's device file.
pub fn device_file_path() -> PathBuf {
    let config_dir = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    config_dir.join("onspot").join("device.json")
}

/// Device values in one JSON file.
pub struct FileDeviceStore {
    path: PathBuf,
    /// Serialises read-modify-write between the core's concurrent calls.
    writing: Mutex<()>,
}

impl FileDeviceStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            writing: Mutex::new(()),
        }
    }

    fn read_all(&self) -> Result<BTreeMap<String, String>, CoreError> {
        if !self.path.exists() {
            return Ok(BTreeMap::new());
        }
        let raw = std::fs::read_to_string(&self.path).map_err(device_error)?;
        // An unreadable file starts empty, like cleared browser storage.
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }
}

#[async_trait]
impl DeviceStore for FileDeviceStore {
    async fn read(&self, key: &str) -> Result<Option<String>, CoreError> {
        Ok(self.read_all()?.remove(key))
    }

    async fn write(&self, key: &str, value: &str) -> Result<(), CoreError> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut values = self.read_all()?;
        values.insert(key.to_owned(), value.to_owned());
        let text = serde_json::to_string_pretty(&values)
            .map_err(|error| CoreError::new(DEVICE_STORE_FAILED, error.to_string()))?;
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder).map_err(device_error)?;
        }
        // Written beside and renamed over, so a crash never leaves half a file.
        let staged = self.path.with_extension("json.tmp");
        std::fs::write(&staged, text).map_err(device_error)?;
        std::fs::rename(&staged, &self.path).map_err(device_error)
    }
}

/// Device values for one headless run.
#[derive(Default)]
pub struct MemoryDeviceStore {
    values: Mutex<BTreeMap<String, String>>,
}

#[async_trait]
impl DeviceStore for MemoryDeviceStore {
    async fn read(&self, key: &str) -> Result<Option<String>, CoreError> {
        Ok(self
            .values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(key)
            .cloned())
    }

    async fn write(&self, key: &str, value: &str) -> Result<(), CoreError> {
        self.values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), value.to_owned());
        Ok(())
    }
}

fn device_error(error: std::io::Error) -> CoreError {
    CoreError::new(DEVICE_STORE_FAILED, error.to_string())
}

#[cfg(test)]
mod tests {
    use futures::executor::block_on;

    use super::*;

    #[test]
    fn a_written_value_reads_back_and_others_are_kept() {
        let folder =
            std::env::temp_dir().join(format!("onspot-rune-device-{}", std::process::id()));
        let store = FileDeviceStore::new(folder.join("device.json"));

        block_on(store.write("first", "1")).unwrap();
        block_on(store.write("second", "2")).unwrap();
        let first = block_on(store.read("first")).unwrap();
        let _ = std::fs::remove_dir_all(&folder);

        assert_eq!(first.as_deref(), Some("1"));
    }

    #[test]
    fn the_desktop_shares_the_clis_device_file() {
        assert!(device_file_path().ends_with("onspot/device.json"));
    }
}
