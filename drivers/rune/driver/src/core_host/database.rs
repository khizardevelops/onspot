// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where the driver's database lives.
//!
//! The desktop app keeps one `onspot.db` in its config folder (the Tauri
//! shell's `app_config_dir`, `<config dir>/app.onspot.desktop/onspot.db`). The
//! Rune driver opens that same file, so a learner who switches drivers keeps
//! their settings and history (R3's interop gate). The CLI resolves the same
//! path and honours the same `ONSPOT_DB` override.

use std::path::{Path, PathBuf};

/// The Tauri shell's bundle identifier, which names its config folder.
const DESKTOP_IDENTIFIER: &str = "app.onspot.desktop";

/// The database file inside that folder.
const DATABASE_FILE_NAME: &str = "onspot.db";

/// The environment variable that points every onspot driver at another file.
pub const DATABASE_ENV: &str = "ONSPOT_DB";

/// The command-line flag that does the same for one run.
const DATABASE_FLAG: &str = "--db";

/// Which database one run of the driver opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseLocation {
    /// A SQLite file on disk.
    File(PathBuf),
    /// A throwaway database. Headless snapshots and tests use it so they
    /// never read or write the learner's own file.
    InMemory,
}

impl DatabaseLocation {
    /// Picks this run's database.
    ///
    /// `--db PATH` wins, then `ONSPOT_DB`. Without either, a window opens the
    /// desktop app's file and a headless run uses memory.
    pub fn resolve(args: &[String], headless: bool) -> Self {
        if let Some(path) = flag_value(args, DATABASE_FLAG) {
            return Self::File(PathBuf::from(path));
        }
        if let Some(path) = std::env::var_os(DATABASE_ENV) {
            return Self::File(PathBuf::from(path));
        }
        if headless {
            return Self::InMemory;
        }
        Self::File(desktop_database_path())
    }

    /// The file's path, or `None` for an in-memory database.
    pub fn file(&self) -> Option<&Path> {
        match self {
            Self::File(path) => Some(path),
            Self::InMemory => None,
        }
    }
}

/// The file the Tauri desktop app reads and writes.
pub fn desktop_database_path() -> PathBuf {
    let config_dir = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    config_dir.join(DESKTOP_IDENTIFIER).join(DATABASE_FILE_NAME)
}

/// The value after `flag` in `args` (`--db PATH` or `--db=PATH`).
fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let mut remaining = args.iter();
    while let Some(argument) = remaining.next() {
        if argument == flag {
            return remaining.next().map(String::as_str);
        }
        if let Some(value) = argument
            .strip_prefix(flag)
            .and_then(|rest| rest.strip_prefix('='))
        {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|argument| (*argument).to_owned()).collect()
    }

    #[test]
    fn the_db_flag_names_the_file_in_either_spelling() {
        let spaced = DatabaseLocation::resolve(&args(&["--db", "/tmp/a.db"]), true);
        let joined = DatabaseLocation::resolve(&args(&["--db=/tmp/b.db"]), false);

        assert_eq!(spaced, DatabaseLocation::File(PathBuf::from("/tmp/a.db")));
        assert_eq!(joined, DatabaseLocation::File(PathBuf::from("/tmp/b.db")));
    }

    #[test]
    fn the_desktop_file_sits_in_the_tauri_config_folder() {
        let path = desktop_database_path();

        assert!(path.ends_with("app.onspot.desktop/onspot.db"));
    }
}
