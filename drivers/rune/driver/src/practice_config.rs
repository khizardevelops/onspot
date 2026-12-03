// SPDX-License-Identifier: AGPL-3.0-or-later

//! The practice configuration built from settings, shared by the native and
//! web cores. The driver says whether the endpoint's key is stored and passes
//! its hash; the core still resolves the endpoint and decides whether it is
//! configured. The key itself never reaches the core.

use onspot_app::language;
use onspot_app::providers::{EndpointSettings, is_configured, resolve_endpoint};
use onspot_app::{AppSettings, PracticeConfig};
use onspot_domain::LlmEndpoint;
use onspot_ports::EngineMode;

use crate::model::MAX_RECORDING_SECONDS;

/// The key slot for a local OpenAI-compatible server.
const LOCAL_SLOT: &str = "local";

/// Stands in for a stored key when the core checks the endpoint: `is_configured`
/// only asks whether a key is present, so the secret stays with the driver.
const STORED_KEY_STAND_IN: &str = "stored";

/// What the driver knows about the endpoint's key.
#[derive(Debug, Clone, Copy)]
pub struct EndpointKey<'a> {
    /// A key is stored for the endpoint's slot.
    pub stored: bool,
    /// The key's hash (`key_id`), or `no-key`, for the usage ledger.
    pub key_id: &'a str,
}

/// The slot whose key the current endpoint sends: the local server's, or the
/// chosen cloud provider's (as `llmKeySlot` in the Svelte driver).
pub fn endpoint_slot(settings: &AppSettings) -> &str {
    if settings.correction_mode == "local" {
        LOCAL_SLOT
    } else {
        settings.llm_provider.as_str()
    }
}

/// Builds the practice loop's configuration.
pub fn config(settings: &AppSettings, key: EndpointKey<'_>) -> PracticeConfig {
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
        api_key: if key.stored { STORED_KEY_STAND_IN } else { "" },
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
            key_id: key.key_id.to_owned(),
        },
        llm_configured: configured,
        pace: settings.target_speech_pace as f32,
        explanation_audio_available: true,
        max_seconds: MAX_RECORDING_SECONDS,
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
    fn a_cloud_endpoint_needs_a_stored_key_and_carries_only_its_hash() {
        let settings = AppSettings::default(); // Groq.
        let missing = EndpointKey {
            stored: false,
            key_id: "no-key",
        };
        let stored = EndpointKey {
            stored: true,
            key_id: "1a47e90b-3",
        };

        assert!(!config(&settings, missing).llm_configured);
        let configured = config(&settings, stored);
        assert!(configured.llm_configured);
        assert_eq!(configured.llm_endpoint.key_id, "1a47e90b-3");
    }

    #[test]
    fn a_local_server_uses_its_own_slot() {
        let settings = AppSettings {
            correction_mode: String::from("local"),
            ..AppSettings::default()
        };

        assert_eq!(endpoint_slot(&settings), "local");
        assert_eq!(endpoint_slot(&AppSettings::default()), "groq");
    }
}
