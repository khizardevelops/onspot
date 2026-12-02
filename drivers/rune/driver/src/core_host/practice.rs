// SPDX-License-Identifier: AGPL-3.0-or-later

//! The practice loop's configuration, built from the settings and the keys
//! the way the Svelte store's `coreConfig` builds it.
//!
//! Endpoint resolution is the core's (`resolve_endpoint`, `is_configured`);
//! the driver only reads the key from its store and passes the core the key's
//! hash, never the key.

use onspot_app::language;
use onspot_app::providers::{EndpointSettings, is_configured, resolve_endpoint};
use onspot_app::{AppSettings, PracticeConfig};
use onspot_domain::LlmEndpoint;
use onspot_ports::EngineMode;

use crate::host::keys::{KeySlot, KeyStore, key_id};

/// The take limit, in seconds (the Svelte store's `MAX_RECORDING_SEC`).
pub use crate::model::MAX_RECORDING_SECONDS;

/// The practice configuration for `settings`, with the key its endpoint uses.
pub fn config(settings: &AppSettings, keys: &KeyStore) -> PracticeConfig {
    let api_key = endpoint_key(settings, keys);
    let endpoint_settings = EndpointSettings {
        correction_mode: &settings.correction_mode,
        local_llm_url: &settings.local_llm_url,
        local_llm_model: &settings.local_llm_model,
        llm_provider: &settings.llm_provider,
        llm_model: &settings.llm_model,
        custom_base_url: &settings.custom_base_url,
        custom_model: &settings.custom_model,
        target_language: &settings.target_language,
        instruction_language: &settings.instruction_language,
        api_key: &api_key,
    };
    let resolved = resolve_endpoint(&endpoint_settings);
    let configured = is_configured(&endpoint_settings);

    PracticeConfig {
        target_language_id: settings.target_language.clone(),
        target_language_name: study_name(&settings.target_language),
        instruction_language_id: settings.instruction_language.clone(),
        instruction_language_name: instruction_name(&settings.instruction_language),
        level: settings.level.clone(),
        mode: settings.mode.clone(),
        tts_mode: engine_mode(&settings.tts_mode),
        stt_mode: engine_mode(&settings.stt_mode),
        tts_voice: settings.tts_voice.clone(),
        explanation_voice: settings.explanation_voice.clone(),
        llm_endpoint: LlmEndpoint {
            base_url: resolved.base_url,
            provider: resolved.provider,
            model: resolved.model,
            fallback_models: resolved.fallback_models,
            key_id: key_id(&api_key),
        },
        llm_configured: configured,
        pace: settings.target_speech_pace as f32,
        explanation_audio_available: true,
        max_seconds: MAX_RECORDING_SECONDS,
    }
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

fn engine_mode(mode: &str) -> EngineMode {
    if mode == "cloud" {
        EngineMode::Cloud
    } else {
        EngineMode::Local
    }
}

fn study_name(id: &str) -> String {
    language::language(id).map_or_else(|| id.to_owned(), |language| language.name.clone())
}

fn instruction_name(id: &str) -> String {
    language::catalog()
        .instruction_languages
        .iter()
        .find(|language| language.id == id)
        .map_or_else(|| id.to_owned(), |language| language.name.clone())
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
