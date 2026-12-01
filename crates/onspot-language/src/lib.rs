// SPDX-License-Identifier: AGPL-3.0-or-later

//! The language catalog owned by the core.
//!
//! `assets/catalog.json` is the single hand-authored artifact. This crate
//! expands the shared model rows (Supertonic's ten styles, the shared Whisper
//! weights) into the per-language facts the planner and the drivers read.

use std::collections::BTreeMap;

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

mod number {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(value: &f64, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if value.is_finite()
            && value.fract() == 0.0
            && *value >= i64::MIN as f64
            && *value <= i64::MAX as f64
        {
            serializer.serialize_i64(*value as i64)
        } else {
            serializer.serialize_f64(*value)
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<f64, D::Error>
    where
        D: Deserializer<'de>,
    {
        f64::deserialize(deserializer)
    }
}

pub mod plan;
pub mod readiness;

mod legacy;

pub use legacy::legacy_catalog_json;
pub use plan::{plan_language_data, LanguageParts, LanguagePlan, LanguagePlanInput, PendingBytes};
pub use readiness::{offline_readiness, LlmReadiness, OfflineReadiness, Readiness};

/// A language's approved local-engine support.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalSupport {
    #[serde(default)]
    pub stt: bool,
    #[serde(default)]
    pub tts: bool,
    #[serde(default)]
    pub correction: bool,
}

/// Where an approval stands. Evidence, not prose, decides the status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Requested,
    Candidate,
    ListeningTested,
    Approved,
}

impl ApprovalStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Candidate => "candidate",
            Self::ListeningTested => "listening_tested",
            Self::Approved => "approved",
        }
    }
}

/// One machine-readable approval decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Approval {
    pub status: ApprovalStatus,
    pub decided_by: String,
    pub decided_at: String,
    #[serde(default)]
    pub evidence: Vec<String>,
}

/// The whisper.cpp weights.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhisperCppModel {
    pub file: String,
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
}

/// The Transformers.js weights.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformersModel {
    pub repo: String,
    pub dtype: String,
    pub bytes: u64,
}

/// The shared Whisper weights, as each STT engine needs them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SttModels {
    pub whisper_cpp: WhisperCppModel,
    pub transformers: TransformersModel,
}

/// A language's speech recognition decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageStt {
    /// The cloud model the language uses; the local model is optional.
    #[serde(default)]
    pub cloud_model: Option<String>,
    /// The shared local weights, when local recognition is offered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local: Option<SttModels>,
    /// The shared weights, kept for the legacy exporter and readiness checks.
    pub models: SttModels,
    pub decoder_language: String,
    pub code: String,
    pub approval: Approval,
    #[serde(default)]
    pub wer_evidence: Vec<String>,
}

/// A low-shelf or high-shelf band.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioShelf {
    #[serde(with = "number")]
    pub frequency: f64,
    #[serde(with = "number")]
    pub gain_db: f64,
}

/// A peaking band with a Q.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioPeak {
    #[serde(with = "number")]
    pub frequency: f64,
    #[serde(with = "number")]
    pub gain_db: f64,
    #[serde(with = "number")]
    pub q: f64,
}

/// The compressor stage of a voice profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDynamics {
    #[serde(with = "number")]
    pub threshold: f64,
    #[serde(with = "number")]
    pub knee: f64,
    #[serde(with = "number")]
    pub ratio: f64,
    #[serde(with = "number")]
    pub attack: f64,
    #[serde(with = "number")]
    pub release: f64,
}

/// Declarative tone fixes for a local voice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioProcessingProfile {
    pub low_shelf: AudioShelf,
    pub body: AudioPeak,
    pub presence: AudioPeak,
    pub high_shelf: AudioShelf,
    #[serde(default)]
    pub dynamics: Option<AudioDynamics>,
}

/// One cached download a voice needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceAsset {
    pub url: String,
    pub bytes: u64,
    pub transfer_bytes: u64,
}

/// A downloadable voice, with shared model files expanded into assets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub engine: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_path: Option<String>,
    pub download_size: String,
    pub download_bytes: u64,
    #[serde(default)]
    pub processing: Option<AudioProcessingProfile>,
    pub approval: Approval,
    #[serde(default)]
    pub assets: Vec<VoiceAsset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<u32>,
}

/// Which cloud voices can speak a language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsCloud {
    pub elevenlabs: bool,
    pub openai: bool,
}

/// A cloud LLM decision for one language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudDecision {
    pub provider: String,
    pub model_id: String,
    #[serde(default)]
    pub eval_evidence: Vec<String>,
}

/// Whether a local OpenAI-compatible server is recommended for a language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalServer {
    Allowed,
    NotRecommended,
    Unknown,
}

/// The language's LLM decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Llm {
    #[serde(default)]
    pub cloud_decision: Option<CloudDecision>,
    pub local_server: LocalServer,
    #[serde(default)]
    pub note: Option<String>,
}

/// A language's text-to-speech facts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tts {
    pub voices: Vec<Voice>,
    #[serde(default)]
    pub default_voice: Option<String>,
    pub cloud: TtsCloud,
    #[serde(default)]
    pub listening_evidence: Vec<String>,
}

/// A study language, with its expanded voices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Language {
    pub id: String,
    pub locale: String,
    pub writing: String,
    pub direction: String,
    #[serde(default)]
    pub scripts: Vec<String>,
    pub name: String,
    pub native_name: String,
    #[serde(with = "number")]
    pub web_text_percent: f64,
    #[serde(default)]
    pub web_text_source: String,
    #[serde(default)]
    pub web_text_captured_at: String,
    pub approval: Approval,
    #[serde(default)]
    pub stt: Option<LanguageStt>,
    pub tts: Tts,
    pub llm: Llm,
    /// The default voice, kept at the language level for the existing callers.
    #[serde(default)]
    pub default_voice: Option<String>,
    pub preview: String,
    pub local: LocalSupport,
}

/// The instruction languages offered for explanations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstructionLanguage {
    pub id: String,
    pub name: String,
    pub native_name: String,
    #[serde(with = "number")]
    pub web_text_percent: f64,
}

/// The whole expanded registry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub captured_from: String,
    pub languages: Vec<Language>,
    pub instruction_languages: Vec<InstructionLanguage>,
    pub voices_by_language: BTreeMap<String, Vec<Voice>>,
    pub default_language_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogFile {
    schema: String,
    captured_from: String,
    default_language_id: String,
    instruction_languages: Vec<InstructionLanguage>,
    shared: Shared,
    languages: Vec<LanguageFile>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Shared {
    stt_models: BTreeMap<String, SttModels>,
    supertonic: SupertonicShared,
    piper: PiperShared,
    piper_plus: PiperPlusShared,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SupertonicShared {
    files: Vec<SupertonicFile>,
    styles: Vec<SupertonicStyle>,
    download_size: String,
    approval: Approval,
    #[serde(default)]
    steps: u32,
    #[serde(default)]
    speed: f64,
    #[serde(default)]
    license: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SupertonicFile {
    role: String,
    name: String,
    url: String,
    bytes: u64,
    sha256: String,
    #[serde(default)]
    transfer_bytes: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SupertonicStyle {
    code: String,
    description: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PiperShared {
    base_url: String,
    #[serde(default)]
    default_download_bytes: Option<u64>,
    #[serde(default = "default_sample_rate")]
    sample_rate_khz: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PiperPlusShared {
    g2p: G2pAsset,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct G2pAsset {
    url: String,
    bytes: u64,
    transfer_bytes: u64,
    sha256: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LanguageFile {
    id: String,
    locale: String,
    writing: String,
    direction: String,
    scripts: Vec<String>,
    name: String,
    native_name: String,
    web_text_percent: WebTextPercentFile,
    approval: Approval,
    stt: SttFile,
    tts: TtsFile,
    llm: Llm,
    local: LocalSupport,
    preview: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebTextPercentFile {
    value: f64,
    source: String,
    captured_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SttFile {
    #[serde(default)]
    cloud_model: Option<String>,
    #[serde(default)]
    local_model: Option<String>,
    decoder_language: String,
    code: String,
    approval: Approval,
    #[serde(default)]
    wer_evidence: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TtsFile {
    voices: Vec<VoiceSpec>,
    #[serde(default)]
    default_voice: Option<String>,
    cloud: TtsCloud,
    #[serde(default)]
    listening_evidence: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "engine", rename_all = "kebab-case")]
enum VoiceSpec {
    #[serde(rename_all = "camelCase")]
    Piper {
        id: String,
        name: String,
        voice_path: String,
        #[serde(default)]
        sample_path: Option<String>,
        download_bytes: u64,
        #[serde(default)]
        sample_rate_khz: Option<u32>,
        #[serde(default)]
        speakers: Option<u32>,
        #[serde(default)]
        processing: Option<AudioProcessingProfile>,
        approval: Approval,
    },
    #[serde(rename_all = "camelCase")]
    PiperPlus {
        id: String,
        name: String,
        voice_path: String,
        model_bytes: u64,
        model_language: String,
        #[serde(default)]
        processing: Option<AudioProcessingProfile>,
        approval: Approval,
    },
    #[serde(rename_all = "camelCase")]
    Supertonic { language: String },
}

fn default_sample_rate() -> u32 {
    22
}

/// The checked-in catalog, as authored.
const CATALOG_JSON: &str = include_str!("../assets/catalog.json");

static CATALOG: Lazy<Catalog> =
    Lazy::new(|| load_catalog(CATALOG_JSON).expect("the checked-in language catalog is valid"));

static SUPERTONIC_MODEL: Lazy<SupertonicModel> = Lazy::new(|| {
    let file: CatalogFile =
        serde_json::from_str(CATALOG_JSON).expect("the checked-in language catalog is valid");
    SupertonicModel::from(&file.shared.supertonic)
});

/// One downloadable file of a shared model, with the hash it must match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFile {
    /// What the file is to the engine, e.g. `durationPredictor` or `voiceStyle`.
    pub role: String,
    /// The file name to store it under.
    pub name: String,
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
}

/// The one Supertonic 3 model every Supertonic voice speaks with: its files
/// and how it is run. A voice adds only its language and style.
#[derive(Debug, Clone, PartialEq)]
pub struct SupertonicModel {
    pub files: Vec<ModelFile>,
    /// Generation steps per piece.
    pub steps: u32,
    /// Speaking rate, `1.0` being the model's own.
    pub speed: f64,
}

impl From<&SupertonicShared> for SupertonicModel {
    fn from(shared: &SupertonicShared) -> Self {
        let files = shared
            .files
            .iter()
            .map(|file| ModelFile {
                role: file.role.clone(),
                name: file.name.clone(),
                url: file.url.clone(),
                bytes: file.bytes,
                sha256: file.sha256.clone(),
            })
            .collect();
        Self {
            files,
            steps: shared.steps,
            speed: shared.speed,
        }
    }
}

fn load_catalog(json: &str) -> Result<Catalog, serde_json::Error> {
    let file: CatalogFile = serde_json::from_str(json)?;
    assert_eq!(
        file.schema, "language-catalog.v1",
        "the language catalog must use schema language-catalog.v1"
    );

    let whisper = file
        .shared
        .stt_models
        .get("whisper-small")
        .expect("the language catalog defines the shared whisper-small models")
        .clone();

    let mut languages = Vec::with_capacity(file.languages.len());
    let mut voices_by_language = BTreeMap::new();

    for language in file.languages {
        let local = language.stt.local_model.as_ref().map(|model| {
            file.shared
                .stt_models
                .get(model)
                .unwrap_or_else(|| {
                    panic!("the language catalog references unknown STT model {model}")
                })
                .clone()
        });
        let stt = LanguageStt {
            cloud_model: language.stt.cloud_model,
            local,
            models: whisper.clone(),
            decoder_language: language.stt.decoder_language,
            code: language.stt.code,
            approval: language.stt.approval,
            wer_evidence: language.stt.wer_evidence,
        };

        let mut voices = Vec::new();
        for spec in language.tts.voices {
            match spec {
                VoiceSpec::Piper {
                    id,
                    name,
                    voice_path,
                    sample_path,
                    download_bytes,
                    sample_rate_khz,
                    speakers,
                    processing,
                    approval,
                } => voices.push(expand_piper(
                    &file.shared.piper,
                    id,
                    name,
                    voice_path,
                    sample_path,
                    download_bytes,
                    sample_rate_khz,
                    speakers,
                    processing,
                    approval,
                )),
                VoiceSpec::PiperPlus {
                    id,
                    name,
                    voice_path,
                    model_bytes,
                    model_language,
                    processing,
                    approval,
                } => voices.push(expand_piper_plus(
                    &file.shared.piper_plus,
                    id,
                    name,
                    voice_path,
                    model_bytes,
                    model_language,
                    processing,
                    approval,
                )),
                VoiceSpec::Supertonic { language } => {
                    voices.extend(expand_supertonic(&file.shared.supertonic, &language));
                }
            }
        }

        let default_voice = language.tts.default_voice.clone();
        let entry = Language {
            id: language.id,
            locale: language.locale,
            writing: language.writing,
            direction: language.direction,
            scripts: language.scripts,
            name: language.name,
            native_name: language.native_name,
            web_text_percent: language.web_text_percent.value,
            web_text_source: language.web_text_percent.source,
            web_text_captured_at: language.web_text_percent.captured_at,
            approval: language.approval,
            stt: Some(stt),
            tts: Tts {
                voices: voices.clone(),
                default_voice: default_voice.clone(),
                cloud: language.tts.cloud,
                listening_evidence: language.tts.listening_evidence,
            },
            llm: language.llm,
            default_voice,
            preview: language.preview,
            local: language.local,
        };
        voices_by_language.insert(entry.id.clone(), voices);
        languages.push(entry);
    }

    Ok(Catalog {
        captured_from: file.captured_from,
        languages,
        instruction_languages: file.instruction_languages,
        voices_by_language,
        default_language_id: file.default_language_id,
    })
}

#[allow(clippy::too_many_arguments)]
fn expand_piper(
    shared: &PiperShared,
    id: String,
    name: String,
    voice_path: String,
    sample_path: Option<String>,
    download_bytes: u64,
    sample_rate_khz: Option<u32>,
    speakers: Option<u32>,
    processing: Option<AudioProcessingProfile>,
    approval: Approval,
) -> Voice {
    let sample_rate = sample_rate_khz.unwrap_or(shared.sample_rate_khz);
    let mut download_size = format!("~{} MB · {} kHz", megabytes(download_bytes), sample_rate);
    if let Some(speakers) = speakers {
        download_size.push_str(&format!(" · {speakers} speakers"));
    }
    Voice {
        id,
        name,
        engine: String::from("piper"),
        voice_path: Some(voice_path.clone()),
        sample_path,
        download_size,
        download_bytes,
        processing,
        approval,
        assets: vec![VoiceAsset {
            url: format!("{}{}", shared.base_url, voice_path),
            bytes: download_bytes,
            transfer_bytes: download_bytes,
        }],
        model_language: None,
        language: None,
        style: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn expand_piper_plus(
    shared: &PiperPlusShared,
    id: String,
    name: String,
    voice_path: String,
    model_bytes: u64,
    model_language: String,
    processing: Option<AudioProcessingProfile>,
    approval: Approval,
) -> Voice {
    let g2p = &shared.g2p;
    let download_bytes = model_bytes + g2p.bytes;
    Voice {
        id,
        name,
        engine: String::from("piper-plus"),
        voice_path: Some(voice_path.clone()),
        sample_path: None,
        download_size: format!(
            "~{} MB voice + {} MB Japanese dictionary · 22 kHz",
            megabytes(model_bytes),
            megabytes(g2p.transfer_bytes)
        ),
        download_bytes,
        processing,
        approval,
        assets: vec![
            VoiceAsset {
                url: voice_path,
                bytes: model_bytes,
                transfer_bytes: model_bytes,
            },
            VoiceAsset {
                url: g2p.url.clone(),
                bytes: g2p.bytes,
                transfer_bytes: g2p.transfer_bytes,
            },
        ],
        model_language: Some(model_language),
        language: None,
        style: None,
    }
}

fn expand_supertonic(shared: &SupertonicShared, language: &str) -> Vec<Voice> {
    let download_bytes = shared.files.iter().map(|file| file.bytes).sum();
    let assets: Vec<VoiceAsset> = shared
        .files
        .iter()
        .map(|file| VoiceAsset {
            url: file.url.clone(),
            bytes: file.bytes,
            transfer_bytes: file.transfer_bytes.unwrap_or(file.bytes),
        })
        .collect();

    shared
        .styles
        .iter()
        .enumerate()
        .map(|(style, preset)| Voice {
            id: format!(
                "supertonic-{}-{}",
                language,
                preset.code.to_ascii_lowercase()
            ),
            name: format!("Supertonic {} ({})", preset.code, preset.description),
            engine: String::from("supertonic"),
            voice_path: None,
            sample_path: None,
            download_size: shared.download_size.clone(),
            download_bytes,
            processing: None,
            approval: shared.approval.clone(),
            assets: assets.clone(),
            model_language: None,
            language: Some(language.to_owned()),
            style: Some(style as u32),
        })
        .collect()
}

fn megabytes(bytes: u64) -> u64 {
    (bytes as f64 / 1_000_000.0).round() as u64
}

/// The whole registry.
pub fn catalog() -> &'static Catalog {
    &CATALOG
}

/// The shared Supertonic 3 model, for native engines that download and
/// verify its files themselves.
pub fn supertonic_model() -> &'static SupertonicModel {
    &SUPERTONIC_MODEL
}

/// Finds a language by ISO id.
pub fn language(id: &str) -> Option<&'static Language> {
    CATALOG.languages.iter().find(|language| language.id == id)
}

/// The default study language id.
pub fn default_language_id() -> &'static str {
    &CATALOG.default_language_id
}

/// The approved voices for a language, in registry order.
pub fn voices_for(id: &str) -> &'static [Voice] {
    CATALOG
        .voices_by_language
        .get(id)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

/// The registry's default voice for a language, if it has one.
pub fn default_voice(id: &str) -> Option<&'static Voice> {
    let language = language(id)?;
    let preferred = language.default_voice.as_deref()?;
    voices_for(id).iter().find(|voice| voice.id == preferred)
}

/// The language a learner is taught in until they choose: English, or, for
/// learners of English, the language with the most text on the web after it.
pub fn default_instruction_language_for(target_id: &str) -> String {
    if target_id != "en" {
        return String::from("en");
    }
    let mut best: Option<&InstructionLanguage> = None;
    for language in &CATALOG.instruction_languages {
        if language.id == target_id {
            continue;
        }
        if best.map_or(true, |current| {
            language.web_text_percent > current.web_text_percent
        }) {
            best = Some(language);
        }
    }
    best.map(|language| language.id.clone())
        .unwrap_or_else(|| String::from("en"))
}

/// Common Crawl share, from the registry's high/medium/low thresholds.
pub fn resource_level(web_text_percent: f64) -> &'static str {
    if web_text_percent >= 1.0 {
        "high"
    } else if web_text_percent >= 0.1 {
        "medium"
    } else {
        "low"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalog_covers_every_support_tier() {
        use std::collections::BTreeSet;

        let languages = &catalog().languages;
        assert!(!languages.is_empty());
        let ids: BTreeSet<_> = languages.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids.len(), languages.len(), "language ids are unique");
        assert_eq!(
            catalog().instruction_languages.len(),
            languages.len(),
            "every study language has one instruction-language row"
        );

        let default = language(default_language_id()).expect("the default language exists");
        assert!(default.local.stt && default.local.tts && default.local.correction);
        assert_eq!(
            default.stt.as_ref().map(|stt| stt.approval.status),
            Some(ApprovalStatus::Approved)
        );
        assert_eq!(
            default_voice(default_language_id()).map(|voice| voice.approval.status),
            Some(ApprovalStatus::Approved)
        );

        assert!(languages
            .iter()
            .all(|entry| !entry.tts.voices.is_empty() && entry.default_voice.is_some()));
        assert!(languages
            .iter()
            .all(|entry| entry.stt.as_ref().is_some_and(|stt| !stt.code.is_empty())));
        assert!(
            languages.iter().any(|entry| entry.local.stt),
            "at least one language has local recognition"
        );
        assert!(
            languages.iter().any(|entry| !entry.local.stt),
            "at least one language is cloud-only"
        );
    }

    #[test]
    fn resource_levels_follow_the_registry_thresholds() {
        assert_eq!(resource_level(42.56), "high");
        assert_eq!(resource_level(0.5), "medium");
        assert_eq!(resource_level(0.01), "low");
    }

    #[test]
    fn the_supertonic_model_lists_every_file_with_its_hash() {
        let model = supertonic_model();
        let roles: Vec<&str> = model.files.iter().map(|file| file.role.as_str()).collect();

        for role in [
            "durationPredictor",
            "textEncoder",
            "vectorEstimator",
            "vocoder",
            "ttsJson",
            "unicodeIndexer",
            "voiceStyle",
        ] {
            assert!(roles.contains(&role), "the model has a {role} file");
        }
        assert!(model.files.iter().all(|file| file.sha256.len() == 64));
        assert!(model.steps > 0 && model.speed > 0.0);
    }

    #[test]
    fn supertonic_styles_expand_to_ten_voices() {
        let voices = voices_for("ar");
        assert_eq!(voices.len(), 10);
        assert_eq!(voices[0].id, "supertonic-ar-f1");
        assert_eq!(voices[9].id, "supertonic-ar-m5");
        assert_eq!(voices[9].style, Some(9));
        assert_eq!(voices[9].language.as_deref(), Some("ar"));
    }

    #[test]
    fn a_cloud_only_stt_language_has_no_local_decision() {
        let persian = language("fa").expect("Persian is in the catalog");
        assert!(!persian.local.stt);
        assert!(persian.stt.as_ref().is_some_and(|stt| stt.local.is_none()));
        assert!(persian
            .stt
            .as_ref()
            .is_some_and(|stt| !stt.models.whisper_cpp.sha256.is_empty()));
    }
}
