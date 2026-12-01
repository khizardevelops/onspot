// SPDX-License-Identifier: AGPL-3.0-or-later

//! On-device speech-to-text: whisper.cpp through whisper-rs, with the same
//! weights, folder and progress wording as the Tauri plugin.
//!
//! One model stays loaded between takes, so a second take skips the load.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use onspot_app::language;
use onspot_ports::{
    AudioFrame, CancelToken, CoreError, EngineMode, ModelProgress, SttEngine, SttOptions,
    SttProgressSink, Transcript,
};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

use super::files::{self, ModelDownload};
use super::pcm::WHISPER_RATE;

/// Progress the download may reach; loading takes the last percent.
const DOWNLOAD_SHARE: f32 = 99.0;

/// Speech-to-text on this device.
#[derive(Default)]
pub struct WhisperStt {
    loaded: Mutex<Option<Loaded>>,
}

struct Loaded {
    path: String,
    context: WhisperContext,
}

#[async_trait]
impl SttEngine for WhisperStt {
    async fn transcribe(
        &self,
        frame: &AudioFrame,
        options: &SttOptions,
        progress: &dyn SttProgressSink,
        token: &CancelToken,
    ) -> Result<Transcript, CoreError> {
        if options.mode == EngineMode::Cloud {
            return Err(CoreError::new(
                "speech.cloud_unconfigured",
                "cloud speech-to-text needs an API key, which the desktop app does not keep yet",
            ));
        }
        if frame.sample_rate != WHISPER_RATE {
            return Err(CoreError::new(
                "speech.sample_rate",
                format!(
                    "Whisper needs {WHISPER_RATE} Hz audio, got {}",
                    frame.sample_rate
                ),
            ));
        }
        let (download, whisper_code) = model_for(&options.language_id)?;

        files::ensure(&download, token, |received, total| {
            progress.progress(&ModelProgress {
                progress: if total > 0 {
                    received as f32 / total as f32 * DOWNLOAD_SHARE
                } else {
                    0.0
                },
                status: format!(
                    "Downloading {} / {} MB",
                    megabytes(received),
                    megabytes(total)
                ),
            });
        })?;
        progress.progress(&ModelProgress {
            progress: DOWNLOAD_SHARE,
            status: String::from("Loading the speech model…"),
        });
        let text = self.transcribe_pcm(&download.path, &frame.pcm, &whisper_code)?;
        progress.progress(&ModelProgress {
            progress: 100.0,
            status: String::from("Speech model ready."),
        });
        Ok(Transcript { text })
    }
}

impl WhisperStt {
    /// 16 kHz mono in, text out; `language` is Whisper's code (`fr`).
    pub fn transcribe_pcm(
        &self,
        model: &Path,
        pcm: &[f32],
        language: &str,
    ) -> Result<String, CoreError> {
        let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        let key = model.to_string_lossy().into_owned();
        if loaded.as_ref().is_none_or(|current| current.path != key) {
            // Drop the old model before loading the new one, so two never coexist.
            *loaded = None;
            let context =
                WhisperContext::new_with_params(&key, WhisperContextParameters::default())
                    .map_err(whisper_error)?;
            *loaded = Some(Loaded { path: key, context });
        }
        let context = &loaded.as_ref().expect("loaded above").context;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(Some(language));
        params.set_n_threads(inference_threads());
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_special(false);
        params.set_print_timestamps(false);

        let mut state = context.create_state().map_err(whisper_error)?;
        state.full(params, pcm).map_err(whisper_error)?;
        let segments: Vec<String> = state
            .as_iter()
            .map(|segment| segment.to_str_lossy().map(|text| text.trim().to_owned()))
            .collect::<Result<_, _>>()
            .map_err(whisper_error)?;
        Ok(segments.join(" ").trim().to_owned())
    }
}

/// The language's Whisper weights (downloaded to the shared models folder)
/// and its whisper.cpp language code (`stt.code`, as the plugin sends it;
/// `decoderLanguage` is the Transformers.js name).
pub fn model_for(language_id: &str) -> Result<(ModelDownload, String), CoreError> {
    let language = language::language(language_id).ok_or_else(|| {
        CoreError::new(
            "speech.unknown_language",
            format!("no language {language_id}"),
        )
    })?;
    let stt = language.stt.as_ref().ok_or_else(|| {
        CoreError::new(
            "speech.no_local_model",
            format!("{language_id} has no speech recognition"),
        )
    })?;
    if !language.local.stt {
        return Err(CoreError::new(
            "speech.no_local_model",
            format!("{language_id} is recognised in the cloud only"),
        ));
    }
    let model = &stt.models.whisper_cpp;
    if !files::is_plain_file_name(&model.file) {
        return Err(CoreError::new(
            "speech.model_files",
            format!("not a model file name: {}", model.file),
        ));
    }
    let download = ModelDownload {
        url: model.url.clone(),
        sha256: model.sha256.clone(),
        bytes: model.bytes,
        path: files::models_dir().join(&model.file),
    };
    Ok((download, stt.code.clone()))
}

/// About one thread per physical core: whisper.cpp's threads spin-wait on each
/// other, so hyper-threads add load without speed (measured for the plugin).
fn inference_threads() -> i32 {
    let logical = std::thread::available_parallelism().map_or(4, |count| count.get());
    (logical / 2).clamp(2, 8) as i32
}

fn megabytes(bytes: u64) -> String {
    format!("{:.0}", bytes as f64 / 1e6)
}

fn whisper_error(error: whisper_rs::WhisperError) -> CoreError {
    CoreError::new("speech.recognition_failed", error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_uses_the_shared_small_model_in_the_tauri_folder() {
        let (download, code) = model_for("fr").expect("French has local recognition");

        assert_eq!(code, "fr");
        assert!(
            download
                .path
                .ends_with("app.onspot.desktop/models/ggml-small-q5_1.bin")
        );
        assert_eq!(download.sha256.len(), 64);
    }

    #[test]
    fn a_cloud_only_language_has_no_local_model() {
        let error = model_for("fa").expect_err("Persian is recognised in the cloud");

        assert_eq!(error.code, "speech.no_local_model");
    }
}
