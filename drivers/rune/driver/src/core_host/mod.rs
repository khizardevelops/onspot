// SPDX-License-Identifier: AGPL-3.0-or-later

//! Boots onspot's Rust core in-process and serves it to the UI.
//!
//! The recipe is the Tauri shell's (`drivers/mobile/tauri/src/lib.rs`) and the
//! CLI's: open the one database, migrate it, build the SQL-backed host
//! adapters and hand them to `Core::with_hosts`. Every command then goes
//! through the bridge's `dispatch`, as for every other driver (I3), but
//! in-process: no IPC, no webview.
//!
//! [`boot`] reads what every screen needs (settings, the language list) before
//! the window opens, then moves the core onto its own thread ([`CoreClient`]).
//! History and insights load there after the first frame.

mod database;
pub mod practice;
mod reads;
mod usage;
mod worker;

use std::sync::Arc;

use futures::executor::block_on;
use onspot_adapter_repo_sql::{
    RusqliteDriver, SqlHistoryStore, SqlRecordsStore, SqlSettingsStore, migrate,
};
use onspot_app::{AppSettings, Catalog};
use onspot_bridge::practice::LANGUAGE_CATALOG;
use onspot_bridge::storage::SETTINGS_LOAD;
use onspot_bridge::{BridgeError, Core, CoreConfig, HostAdapters};
use onspot_ports::{DatabaseFile, DeviceStore, SqlDriver};
use serde_json::Value;

pub use database::{DATABASE_ENV, DatabaseLocation, desktop_database_path};
pub use reads::{HistoryEntry, OfflineBadge};
pub use worker::{CoreClient, KEY_SLOTS, LanguageDownloadOutcome, Reply, Request};

use crate::host::device::{FileDeviceStore, MemoryDeviceStore, device_file_path};
use crate::host::http::NativeHttp;
use crate::host::keys::KeyStore;
use crate::host::{Host, HostEngines};
use crate::speech::{MicrophoneCapture, SpeakerPlayback, SupertonicTts, WhisperStt};

/// onspot's product version, as the About screen and the core report it.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A command that failed: a stable code the copy table words, and a
/// diagnostic for logs (never shown to a learner).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreError {
    pub code: String,
    pub message: String,
}

impl CoreError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
        }
    }
}

impl From<BridgeError> for CoreError {
    fn from(error: BridgeError) -> Self {
        Self {
            code: error.code,
            message: error.message,
        }
    }
}

/// A port's failure (the host's engines) as the driver shows it.
impl From<onspot_ports::CoreError> for CoreError {
    fn from(error: onspot_ports::CoreError) -> Self {
        Self {
            code: error.code,
            message: error.message,
        }
    }
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

/// What every screen needs, read while the app starts.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub settings: AppSettings,
    pub catalog: Catalog,
}

/// Opens the database at `location`, boots the core over it, reads the
/// settings and the language list, and starts the core thread.
///
/// The app is unusable without settings and languages, so their failure
/// fails the boot.
pub fn boot(location: &DatabaseLocation) -> Result<(CoreClient, Snapshot), CoreError> {
    boot_with(location, native_engines(location)?)
}

/// [`boot`] with the host's engines given, so tests can hear a fake microphone.
pub fn boot_with(
    location: &DatabaseLocation,
    engines: HostEngines,
) -> Result<(CoreClient, Snapshot), CoreError> {
    // A throwaway database keeps its device values (the usage ledger) in memory too.
    let device: Arc<dyn DeviceStore> = match location {
        DatabaseLocation::File(_) => Arc::new(FileDeviceStore::new(device_file_path())),
        DatabaseLocation::InMemory => Arc::new(MemoryDeviceStore::default()),
    };
    let core = Arc::new(open_core(location, device)?);

    let settings = worker::command(&core, SETTINGS_LOAD, Value::Null).and_then(reads::settings)?;
    let catalog = worker::command(&core, LANGUAGE_CATALOG, Value::Null).and_then(reads::catalog)?;

    let host = Host::new(core.clone(), engines, settings.clone());
    let client = CoreClient::spawn(core, host)?;
    Ok((client, Snapshot { settings, catalog }))
}

/// This machine's microphone, speech engines and key store. A throwaway
/// database gets a key store of its own, so a test never reads real keys.
fn native_engines(location: &DatabaseLocation) -> Result<HostEngines, CoreError> {
    let keys = match location {
        DatabaseLocation::File(_) => KeyStore::system(),
        DatabaseLocation::InMemory => KeyStore::memory(),
    };
    Ok(HostEngines {
        capture: Arc::new(MicrophoneCapture::default()),
        stt: Arc::new(WhisperStt::default()),
        tts: Arc::new(SupertonicTts::default()),
        // Opens no device until the first clip plays.
        playback: Arc::new(SpeakerPlayback::new()?),
        http: Arc::new(NativeHttp),
        keys,
        cache: Arc::new(crate::speech::language_data::Disk),
        fetcher: Arc::new(crate::speech::language_data::Network),
    })
}

/// The database, migrated, behind the core's host adapters.
fn open_core(location: &DatabaseLocation, device: Arc<dyn DeviceStore>) -> Result<Core, CoreError> {
    let database = Arc::new(open_database(location)?);
    block_on(migrate(database.as_ref()))
        .map_err(|error| CoreError::new("storage.migration_failed", error.to_string()))?;

    let sql: Arc<dyn SqlDriver> = database.clone();
    let database_file: Arc<dyn DatabaseFile> = database;
    let hosts = HostAdapters {
        history: Some(Arc::new(SqlHistoryStore::new(sql.clone()))),
        settings: Some(Arc::new(SqlSettingsStore::new(sql.clone()))),
        records: Some(Arc::new(SqlRecordsStore::new(sql))),
        database_file: Some(database_file),
        device: Some(device),
        sql: None,
    };
    let config = CoreConfig {
        app_version: String::from(APP_VERSION),
    };
    Ok(Core::with_hosts(config, hosts))
}

fn open_database(location: &DatabaseLocation) -> Result<RusqliteDriver, CoreError> {
    let opened = match location.file() {
        None => RusqliteDriver::open_in_memory(),
        Some(path) => {
            // SQLite creates the file but never its folder (a fresh install).
            if let Some(folder) = path
                .parent()
                .filter(|folder| !folder.as_os_str().is_empty())
            {
                std::fs::create_dir_all(folder)
                    .map_err(|error| CoreError::new("storage.open_failed", error.to_string()))?;
            }
            RusqliteDriver::open(path)
        }
    };
    opened.map_err(|error| CoreError::new("storage.open_failed", error.to_string()))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::time::{Duration, Instant};

    use super::*;

    /// Waits for the core thread's next reply that `pick` accepts.
    fn next_reply<T>(client: &CoreClient, pick: impl Fn(Reply) -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if let Some(found) = client.drain().into_iter().find_map(&pick) {
                return found;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the core thread did not reply within 10 s");
    }

    #[test]
    fn a_fresh_database_boots_with_default_settings_and_no_history() {
        let (client, snapshot) = boot(&DatabaseLocation::InMemory).expect("boot");

        // The core normalises the defaults (it remembers each language's voice), so
        // compare what a learner sees rather than the whole document.
        let defaults = AppSettings::default();
        assert_eq!(snapshot.settings.target_language, defaults.target_language);
        assert_eq!(
            snapshot.settings.instruction_language,
            defaults.instruction_language
        );
        assert_eq!(snapshot.settings.level, defaults.level);
        assert!(!snapshot.catalog.languages.is_empty());

        client.send(Request::LoadHistory);
        let history = next_reply(&client, |reply| match reply {
            Reply::History(result) => Some(result.expect("history")),
            _ => None,
        });
        assert_eq!(history, Vec::new());
    }

    #[test]
    fn a_settings_patch_round_trips_through_the_core_thread() {
        let (client, _) = boot(&DatabaseLocation::InMemory).expect("boot");

        let patch = BTreeMap::from([(String::from("level"), String::from("\"C1\""))]);
        client.send(Request::PatchSettings(patch));
        let settings = next_reply(&client, |reply| match reply {
            Reply::Settings(result) => Some(result.expect("patch")),
            _ => None,
        });

        assert_eq!(settings.level, "C1");
    }

    #[test]
    fn a_settings_change_persists_in_the_file_another_driver_opens() {
        let folder =
            std::env::temp_dir().join(format!("onspot-rune-interop-{}", std::process::id()));
        let location = DatabaseLocation::File(folder.join("onspot.db"));

        {
            let (client, _) = boot(&location).expect("first boot");
            let patch = BTreeMap::from([(String::from("showWordPos"), String::from("true"))]);
            client.send(Request::PatchSettings(patch));
            next_reply(&client, |reply| match reply {
                Reply::Settings(result) => Some(result.expect("patch")),
                _ => None,
            });
        }
        let (_client, reopened) = boot(&location).expect("second boot");
        let _ = std::fs::remove_dir_all(&folder);

        assert!(reopened.settings.show_word_pos);
    }
}
