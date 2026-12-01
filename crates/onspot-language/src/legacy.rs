// SPDX-License-Identifier: AGPL-3.0-or-later

//! L0 parity: rebuild the legacy `languages.json` from the expanded catalog.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::{
    catalog, Approval, AudioProcessingProfile, InstructionLanguage, LocalSupport, SttModels, Voice,
    VoiceAsset,
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LegacyCatalog {
    captured_from: String,
    languages: Vec<LegacyLanguage>,
    instruction_languages: Vec<InstructionLanguage>,
    voices_by_language: BTreeMap<String, Vec<LegacyVoice>>,
    default_language_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LegacyLanguage {
    id: String,
    locale: String,
    writing: String,
    direction: String,
    scripts: Vec<String>,
    local: LocalSupport,
    name: String,
    native_name: String,
    web_text_percent: f64,
    approval: LegacyApproval,
    stt: LegacyStt,
    default_voice: Option<String>,
    preview: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LegacyStt {
    models: SttModels,
    decoder_language: String,
    code: String,
    approval: LegacyApproval,
}

#[derive(Serialize)]
struct LegacyApproval {
    status: &'static str,
    by: String,
    at: String,
    evidence: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LegacyVoice {
    id: String,
    name: String,
    engine: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    voice_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sample_path: Option<String>,
    download_size: String,
    download_bytes: u64,
    processing: Option<AudioProcessingProfile>,
    approval: LegacyApproval,
    assets: Vec<VoiceAsset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    style: Option<u32>,
}

fn legacy_approval(approval: &Approval) -> LegacyApproval {
    LegacyApproval {
        status: approval.status.as_str(),
        by: approval.decided_by.clone(),
        at: approval.decided_at.clone(),
        evidence: approval.evidence.join(", "),
    }
}

fn legacy_voice(voice: &Voice) -> LegacyVoice {
    LegacyVoice {
        id: voice.id.clone(),
        name: voice.name.clone(),
        engine: voice.engine.clone(),
        voice_path: voice.voice_path.clone(),
        sample_path: voice.sample_path.clone(),
        download_size: voice.download_size.clone(),
        download_bytes: voice.download_bytes,
        processing: voice.processing.clone(),
        approval: legacy_approval(&voice.approval),
        assets: voice.assets.clone(),
        model_language: voice.model_language.clone(),
        language: voice.language.clone(),
        style: voice.style,
    }
}

fn legacy_catalog() -> LegacyCatalog {
    let catalog = catalog();
    LegacyCatalog {
        captured_from: catalog.captured_from.clone(),
        languages: catalog
            .languages
            .iter()
            .map(|language| {
                let stt = language
                    .stt
                    .as_ref()
                    .expect("every language carries its shared STT facts");
                LegacyLanguage {
                    id: language.id.clone(),
                    locale: language.locale.clone(),
                    writing: language.writing.clone(),
                    direction: language.direction.clone(),
                    scripts: language.scripts.clone(),
                    local: language.local.clone(),
                    name: language.name.clone(),
                    native_name: language.native_name.clone(),
                    web_text_percent: language.web_text_percent,
                    approval: legacy_approval(&language.approval),
                    stt: LegacyStt {
                        models: stt.models.clone(),
                        decoder_language: stt.decoder_language.clone(),
                        code: stt.code.clone(),
                        approval: legacy_approval(&stt.approval),
                    },
                    default_voice: language.default_voice.clone(),
                    preview: language.preview.clone(),
                }
            })
            .collect(),
        instruction_languages: catalog.instruction_languages.clone(),
        voices_by_language: catalog
            .voices_by_language
            .iter()
            .map(|(id, voices)| {
                (
                    id.clone(),
                    voices.iter().map(legacy_voice).collect::<Vec<_>>(),
                )
            })
            .collect(),
        default_language_id: catalog.default_language_id.clone(),
    }
}

/// The legacy `languages.json` view of the expanded catalog, as pretty JSON.
pub fn legacy_catalog_json() -> String {
    serde_json::to_string_pretty(&legacy_catalog()).expect("the legacy view serializes")
}

#[cfg(test)]
fn first_difference(
    actual: &serde_json::Value,
    expected: &serde_json::Value,
    path: &str,
) -> Option<String> {
    match (actual, expected) {
        (serde_json::Value::Object(actual), serde_json::Value::Object(expected)) => {
            for (key, expected_value) in expected {
                let Some(actual_value) = actual.get(key) else {
                    return Some(format!("{path}.{key}: missing from the actual catalog"));
                };
                if let Some(difference) =
                    first_difference(actual_value, expected_value, &format!("{path}.{key}"))
                {
                    return Some(difference);
                }
            }
            for key in actual.keys() {
                if !expected.contains_key(key) {
                    return Some(format!("{path}.{key}: unexpected extra key"));
                }
            }
            None
        }
        (serde_json::Value::Array(actual), serde_json::Value::Array(expected)) => {
            if actual.len() != expected.len() {
                return Some(format!(
                    "{path}: actual length {}, expected length {}",
                    actual.len(),
                    expected.len()
                ));
            }
            for (index, expected_value) in expected.iter().enumerate() {
                if let Some(difference) =
                    first_difference(&actual[index], expected_value, &format!("{path}[{index}]"))
                {
                    return Some(difference);
                }
            }
            None
        }
        _ if actual == expected => None,
        _ => Some(format!("{path}: actual {actual:?}, expected {expected:?}")),
    }
}

#[test]
fn the_expanded_catalog_reproduces_the_legacy_languages_json() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../onspot-app/assets/languages.json"
    );
    let expected: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(path).expect("the legacy catalog is readable"),
    )
    .expect("the legacy catalog is valid JSON");
    let actual: serde_json::Value =
        serde_json::to_value(legacy_catalog()).expect("the legacy view serializes");

    if let Some(difference) = first_difference(&actual, &expected, "$") {
        panic!("legacy catalog mismatch at {difference}");
    }
}
