// SPDX-License-Identifier: AGPL-3.0-or-later

//! The practice loop's configuration, built from the settings and the keys
//! the way the Svelte store's `coreConfig` builds it.
//!
//! Endpoint resolution is the core's (`resolve_endpoint`, `is_configured`);
//! the driver only reads the key from its store and passes the core the key's
//! hash, never the key.

use onspot_app::{AppSettings, PracticeConfig};

use crate::host::keys::{KeySlot, KeyStore, key_id};

/// The take limit, in seconds (the Svelte store's `MAX_RECORDING_SEC`).
pub use crate::model::MAX_RECORDING_SECONDS;

/// The practice configuration for `settings`, with the key its endpoint uses.
pub fn config(settings: &AppSettings, keys: &KeyStore) -> PracticeConfig {
    let api_key = endpoint_key(settings, keys);
    crate::practice_config::config(settings, &api_key, &key_id(&api_key), false)
}

/// The slot whose key the current endpoint sends: the local server's, or the
/// chosen cloud provider's (as `llmKeySlot` in the Svelte driver).
pub fn endpoint_slot(settings: &AppSettings) -> Option<KeySlot> {
    if settings.correction_mode == "local" {
        return KeySlot::new("local");
    }
    KeySlot::new(&settings.llm_provider)
}

fn endpoint_key(settings: &AppSettings, keys: &KeyStore) -> String {
    let Some(slot) = endpoint_slot(settings) else {
        return String::new();
    };
    match keys.read(&slot) {
        Ok(key) => key.unwrap_or_default(),
        Err(error) => {
            eprintln!("[onspot-rune] the key store could not be read: {error}");
            String::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_groq_key_configures_the_loop_without_reaching_the_core() {
        let keys = KeyStore::memory();
        let settings = AppSettings::default();
        assert!(!config(&settings, &keys).llm_configured);

        keys.write(&KeySlot::new("groq").unwrap(), "gsk_secret")
            .unwrap();
        let configured = config(&settings, &keys);

        assert!(configured.llm_configured);
        assert_eq!(configured.llm_endpoint.provider, "groq");
        assert_eq!(configured.llm_endpoint.key_id, key_id("gsk_secret"));
        assert!(!format!("{configured:?}").contains("gsk_secret"));
        assert_eq!(configured.target_language_name, "French");
    }
}

#[cfg(test)]
#[path = "practice_tests.rs"]
mod end_to_end;
