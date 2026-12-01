// SPDX-License-Identifier: AGPL-3.0-or-later

//! On-device read-back: Supertonic 3 on the native sherpa-onnx library, with
//! the model files, steps, speed and peak ceiling the web worker uses
//! (`drivers/mobile/app/lib/speech/tts/supertonic/`).
//!
//! Piper voices are not spoken natively yet: the catalog's Piper downloads are
//! the raw rhasspy models, which sherpa-onnx cannot load without its metadata
//! and espeak-ng data. A Piper choice falls back to the language's Supertonic
//! voice until the catalog gains sherpa-format Piper assets.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use onspot_app::language::{self, ModelFile, SupertonicModel, Voice};
use onspot_ports::{AudioClip, CancelToken, CoreError, EngineMode, SpeechPiece, TtsEngine};
use sherpa_onnx::{
    GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsModelConfig,
    OfflineTtsSupertonicModelConfig,
};

use super::files::{self, ModelDownload};
use super::pcm::{self, WAV_MIME};

/// The voice engine this module speaks.
const SUPERTONIC: &str = "supertonic";

/// Supertonic can overshoot full scale; louder output is scaled to this peak.
const PEAK_CEILING: f32 = 0.95;

/// Read-back on this device.
#[derive(Default)]
pub struct SupertonicTts {
    loaded: Mutex<Option<OfflineTts>>,
}

/// What one request speaks with: the model's language code and a style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupertonicVoice {
    pub language: String,
    pub style: u32,
    /// The voice asked for, when it was not a Supertonic voice.
    pub replaced: Option<String>,
}

#[async_trait]
impl TtsEngine for SupertonicTts {
    async fn synthesize(
        &self,
        piece: &SpeechPiece,
        token: &CancelToken,
    ) -> Result<AudioClip, CoreError> {
        if piece.mode == EngineMode::Cloud {
            return Err(CoreError::new(
                "speech.cloud_unconfigured",
                "cloud read-back needs an API key, which the desktop app does not keep yet",
            ));
        }
        let voice = resolve_voice(&piece.language_id, &piece.voice)?;
        if let Some(asked) = &voice.replaced {
            eprintln!("[onspot-rune] {asked} has no native engine yet; reading with Supertonic");
        }
        let samples = self.speak(&piece.text, &voice, piece.pace, token)?;
        Ok(AudioClip {
            mime: String::from(WAV_MIME),
            bytes: pcm::encode_wav(&samples.0, samples.1)?,
        })
    }
}

impl SupertonicTts {
    /// Mono samples and their rate for `text`, downloading the model first if needed.
    pub fn speak(
        &self,
        text: &str,
        voice: &SupertonicVoice,
        pace: f32,
        token: &CancelToken,
    ) -> Result<(Vec<f32>, u32), CoreError> {
        let model = language::supertonic_model();
        let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        if loaded.is_none() {
            *loaded = Some(load(model, token)?);
        }
        let tts = loaded.as_ref().expect("loaded above");

        let config = GenerationConfig {
            sid: voice.style as i32,
            speed: model.speed as f32 * pace,
            num_steps: model.steps as i32,
            extra: Some(HashMap::from([(
                String::from("lang"),
                serde_json::Value::from(voice.language.as_str()),
            )])),
            ..GenerationConfig::default()
        };
        let audio = tts
            .generate_with_config(text, &config, None::<fn(&[f32], f32) -> bool>)
            .ok_or_else(|| {
                CoreError::new("speech.synthesis_failed", "Supertonic produced nothing")
            })?;
        let mut samples = audio.samples().to_vec();
        if samples.is_empty() {
            return Err(CoreError::new(
                "speech.synthesis_failed",
                "Supertonic could not speak this text",
            ));
        }
        pcm::limit_peak(&mut samples, PEAK_CEILING);
        Ok((samples, audio.sample_rate() as u32))
    }
}

/// The Supertonic voice that reads `voice_id` in `language_id`.
pub fn resolve_voice(language_id: &str, voice_id: &str) -> Result<SupertonicVoice, CoreError> {
    let voices = language::voices_for(language_id);
    let chosen = voices.iter().find(|voice| voice.id == voice_id);
    if let Some(voice) = chosen.filter(|voice| voice.engine == SUPERTONIC) {
        return Ok(supertonic_voice(voice, language_id, None));
    }
    let fallback = voices
        .iter()
        .find(|voice| voice.engine == SUPERTONIC)
        .ok_or_else(|| {
            CoreError::new(
                "speech.voice_unavailable",
                format!("{language_id} has no voice the desktop app can speak on this device yet"),
            )
        })?;
    let replaced = Some(voice_id.to_owned()).filter(|id| !id.is_empty());
    Ok(supertonic_voice(fallback, language_id, replaced))
}

fn supertonic_voice(voice: &Voice, language_id: &str, replaced: Option<String>) -> SupertonicVoice {
    SupertonicVoice {
        language: voice
            .language
            .clone()
            .unwrap_or_else(|| language_id.to_owned()),
        style: voice.style.unwrap_or(0),
        replaced,
    }
}

/// Downloads (once) and loads the shared model.
fn load(model: &SupertonicModel, token: &CancelToken) -> Result<OfflineTts, CoreError> {
    let folder = files::models_dir().join(SUPERTONIC);
    let mut paths: HashMap<&str, String> = HashMap::new();
    for file in &model.files {
        let path = file_path(&folder, file)?;
        let download = ModelDownload {
            url: file.url.clone(),
            sha256: file.sha256.clone(),
            bytes: file.bytes,
            path: path.clone(),
        };
        files::ensure(&download, token, |_, _| {})?;
        paths.insert(file.role.as_str(), path.to_string_lossy().into_owned());
    }
    let role = |name: &str| paths.get(name).cloned();

    let config = OfflineTtsConfig {
        model: OfflineTtsModelConfig {
            supertonic: OfflineTtsSupertonicModelConfig {
                duration_predictor: role("durationPredictor"),
                text_encoder: role("textEncoder"),
                vector_estimator: role("vectorEstimator"),
                vocoder: role("vocoder"),
                tts_json: role("ttsJson"),
                unicode_indexer: role("unicodeIndexer"),
                voice_style: role("voiceStyle"),
            },
            num_threads: synthesis_threads(),
            ..OfflineTtsModelConfig::default()
        },
        ..OfflineTtsConfig::default()
    };
    OfflineTts::create(&config).ok_or_else(|| {
        CoreError::new(
            "speech.voice_load_failed",
            "sherpa-onnx could not load Supertonic",
        )
    })
}

fn file_path(folder: &std::path::Path, file: &ModelFile) -> Result<PathBuf, CoreError> {
    if !files::is_plain_file_name(&file.name) {
        return Err(CoreError::new(
            "speech.model_files",
            format!("not a model file name: {}", file.name),
        ));
    }
    Ok(folder.join(&file.name))
}

fn synthesis_threads() -> i32 {
    let logical = std::thread::available_parallelism().map_or(4, |count| count.get());
    (logical / 2).clamp(1, 4) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_supertonic_voice_keeps_its_style() {
        let voice = resolve_voice("fr", "supertonic-fr-m2").expect("French has Supertonic voices");

        assert_eq!(voice.language, "fr");
        assert_eq!(voice.style, 6);
        assert_eq!(voice.replaced, None);
    }

    #[test]
    fn a_piper_voice_falls_back_to_supertonic_and_says_so() {
        let voice =
            resolve_voice("fr", "piper-tom-medium").expect("French has a Supertonic fallback");

        assert_eq!(voice.replaced.as_deref(), Some("piper-tom-medium"));
        assert_eq!(voice.language, "fr");
    }
}
