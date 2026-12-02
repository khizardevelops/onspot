// SPDX-License-Identifier: AGPL-3.0-or-later

//! The practice configuration built from settings, shared by the native and
//! web cores. The driver supplies the endpoint key (and its hash); the core
//! still resolves the endpoint and decides whether it is configured.

use onspot_app::language;
use onspot_app::providers::{EndpointSettings, is_configured, resolve_endpoint};
use onspot_app::{AppSettings, PracticeConfig};
use onspot_domain::LlmEndpoint;
use onspot_ports::EngineMode;

use crate::model::MAX_RECORDING_SECONDS;

/// Builds the practice loop's configuration.
///
/// `assume_configured` lets the web driver proceed when its JS key store holds
/// the key: the core's `is_configured` only sees the (empty) key hash there.
pub fn config(
    settings: &AppSettings,
    api_key: &str,
    key_id: &str,
    assume_configured: bool,
) -> PracticeConfig {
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
        api_key,
    };
    let resolved = resolve_endpoint(&endpoint_settings);
    let configured = assume_configured || is_configured(&endpoint_settings);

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
            key_id: key_id.to_owned(),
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
    fn an_empty_key_is_not_configured_unless_the_web_host_says_so() {
        let settings = AppSettings::default();
        assert!(!config(&settings, "", "none", false).llm_configured);
        assert!(config(&settings, "", "none", true).llm_configured);
    }
}
