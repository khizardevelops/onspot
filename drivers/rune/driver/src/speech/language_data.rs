// SPDX-License-Identifier: AGPL-3.0-or-later

//! The model files a language's local speech needs, fetched for the core's
//! `language.download` session (R4, slice 2).
//!
//! The core plans and sequences the parts; this host fetches one part per
//! host call and reports through `language.download_progress`. Both live in
//! the engine's own models folder (`~/.local/share/app.onspot.desktop/models/`),
//! so a download made here is the one the desktop recognizer and read-back open.

use std::path::PathBuf;

use onspot_app::language;
use onspot_ports::{CancelToken, CoreError, ModelProgress};

use super::files::{self, ModelDownload};

/// Reports 0–100 for the part in flight (the core folds parts together).
pub type Progress<'a> = dyn Fn(&ModelProgress) + 'a;

/// Fetches one verified file; `files::ensure` over the network in the app,
/// a stand-in in tests so no download reaches the internet or the models folder.
pub trait Fetcher: Send + Sync {
    /// Downloads (when missing) and verifies `download`.
    fn fetch(
        &self,
        download: &ModelDownload,
        token: &CancelToken,
        progress: &mut dyn FnMut(u64, u64),
    ) -> Result<(), CoreError>;
}

/// The app's fetcher: the speech module's own verified download.
pub struct Network;

impl Fetcher for Network {
    fn fetch(
        &self,
        download: &ModelDownload,
        token: &CancelToken,
        progress: &mut dyn FnMut(u64, u64),
    ) -> Result<(), CoreError> {
        files::ensure(download, token, progress)
    }
}

/// The per-voice folder, beside the recognizer's weights.
pub fn voice_folder(voice_id: &str) -> Result<PathBuf, CoreError> {
    if !files::is_plain_file_name(voice_id) {
        return Err(CoreError::new(
            "speech.model_files",
            format!("not a voice id: {voice_id}"),
        ));
    }
    Ok(files::models_dir().join(voice_id))
}

/// Fetches and verifies every model file of `language_id`'s recognizer.
pub fn download_stt(
    language_id: &str,
    report: &Progress<'_>,
    token: &CancelToken,
    fetcher: &dyn Fetcher,
) -> Result<(), CoreError> {
    let (download, _code) = super::whisper::model_for(language_id)?;
    let mut chunked = |received, total| {
        report(&ModelProgress {
            progress: percent(received, total),
            status: downloading(received, total),
        });
    };
    fetcher.fetch(&download, token, &mut chunked)?;
    report(&ModelProgress {
        progress: 100.0,
        status: String::from("Speech model ready."),
    });
    Ok(())
}

/// Fetches and verifies every asset of one Supertonic voice.
///
/// The voice is a language and a style on the one shared model, so its assets
/// are the same files for every style. Piper voices are not spoken natively yet
/// (`supertonic.rs`); a Piper choice reads with this model's voice for its
/// language, so downloading it here is what makes that read-back local.
pub fn download_voice(
    voice_id: &str,
    report: &Progress<'_>,
    token: &CancelToken,
    fetcher: &dyn Fetcher,
) -> Result<(), CoreError> {
    let folder = voice_folder(voice_id)?;
    let model = language::supertonic_model();
    let total: u64 = model.files.iter().map(|file| file.bytes).sum();
    let mut finished = 0u64;

    for file in &model.files {
        let download = ModelDownload {
            url: file.url.clone(),
            sha256: file.sha256.clone(),
            bytes: file.bytes,
            path: folder.join(&file.name),
        };
        // A part's progress crosses its own bytes and the ones before it.
        let before = finished;
        fetcher.fetch(&download, token, &mut |received, _| {
            let done = (before + received).min(total);
            report(&ModelProgress {
                progress: percent(done, total),
                status: downloading(done, total),
            });
        })?;
        finished += file.bytes;
    }
    report(&ModelProgress {
        progress: 100.0,
        status: String::from("Voice ready."),
    });
    Ok(())
}

/// Which required local parts already sit on this device, plus every asset URL
/// whose file is present, so the core prices only what is missing.
///
/// A seam so a headless test can say "everything is installed" without writing
/// the models folder; the app uses [`Disk`].
pub trait LanguageCache: Send + Sync {
    /// `(stt, voice, cached asset URLs)` for the required parts.
    fn installed(
        &self,
        language_id: &str,
        need_stt: bool,
        need_voice: bool,
        voice_id: Option<&str>,
    ) -> (bool, bool, Vec<String>);
}

/// The real models folder.
pub struct Disk;

impl LanguageCache for Disk {
    fn installed(
        &self,
        language_id: &str,
        need_stt: bool,
        need_voice: bool,
        voice_id: Option<&str>,
    ) -> (bool, bool, Vec<String>) {
        let mut cached = Vec::new();

        let stt = if need_stt {
            match super::whisper::model_for(language_id) {
                Ok((download, _)) if download.path.is_file() => {
                    cached.push(download.url.clone());
                    true
                }
                _ => false,
            }
        } else {
            false
        };

        let voice = if need_voice {
            match voice_id.and_then(|id| voice_folder(id).ok()) {
                Some(folder) => {
                    let model = language::supertonic_model();
                    let mut every_file = true;
                    for file in &model.files {
                        if folder.join(&file.name).is_file() {
                            cached.push(file.url.clone());
                        } else {
                            every_file = false;
                        }
                    }
                    every_file
                }
                None => false,
            }
        } else {
            false
        };

        (stt, voice, cached)
    }
}

fn percent(received: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (received as f64 / total as f64 * 100.0).min(100.0) as f32
    }
}

fn downloading(received: u64, total: u64) -> String {
    format!(
        "Downloading {:.0} / {:.0} MB",
        received as f64 / 1e6,
        total as f64 / 1e6
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    use super::*;

    /// Fetches nothing: reports every chunk at once and completes (or cancels
    /// once `token` asks), so the test never touches the network or the folder.
    #[derive(Default)]
    struct Recording {
        files: Mutex<Vec<String>>,
        reports: AtomicU32,
        cancelled_midway: AtomicBool,
    }

    impl Fetcher for Recording {
        fn fetch(
            &self,
            download: &ModelDownload,
            token: &CancelToken,
            progress: &mut dyn FnMut(u64, u64),
        ) -> Result<(), CoreError> {
            self.files
                .lock()
                .expect("files")
                .push(download.path.to_string_lossy().into_owned());
            progress(download.bytes / 2, download.bytes);
            self.reports.fetch_add(1, Ordering::Relaxed);
            if token.is_cancelled() {
                self.cancelled_midway.store(true, Ordering::Relaxed);
                return Err(CoreError::new("speech.cancelled", "cancelled"));
            }
            progress(download.bytes, download.bytes);
            Ok(())
        }
    }

    #[test]
    fn a_voice_fetch_downloads_the_shared_model_into_its_own_folder() {
        let fetcher = Recording::default();
        let reports = Mutex::new(Vec::new());

        download_voice(
            "supertonic-fr-f1",
            &|progress| {
                reports.lock().expect("reports").push(progress.clone());
            },
            &CancelToken::new(),
            &fetcher,
        )
        .expect("the voice downloads");

        let files = fetcher.files.lock().expect("files");
        let expected = language::supertonic_model().files.len();
        assert_eq!(files.len(), expected);
        assert!(
            files
                .iter()
                .all(|path| path.contains("models/") && path.contains("supertonic-fr-f1"))
        );

        let reports = reports.lock().expect("reports");
        let last = reports.last().expect("a final report");
        assert_eq!(last.progress, 100.0);
        assert_eq!(last.status, "Voice ready.");
    }

    #[test]
    fn a_cancelled_token_stops_the_fetch_at_the_midway_reading() {
        let fetcher = Recording::default();
        let token = CancelToken::new();
        token.cancel();

        // The first (midway) chunk check sees the cancel and fails.
        let result = download_voice("supertonic-fr-f1", &|_| {}, &token, &fetcher);

        assert!(result.is_err());
        assert!(fetcher.cancelled_midway.load(Ordering::Relaxed));
    }

    #[test]
    fn a_folder_escaping_voice_id_is_refused_before_any_fetch() {
        let fetcher = Recording::default();
        let result = download_voice("../secrets", &|_| {}, &CancelToken::new(), &fetcher);

        assert!(result.is_err());
        assert!(fetcher.files.lock().expect("files").is_empty());
    }
}
