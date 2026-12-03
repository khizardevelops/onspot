// SPDX-License-Identifier: AGPL-3.0-or-later

//! The driver side of the core's host calls (R4).
//!
//! The core's practice loop reaches the microphone, the speech engines and
//! the network through `HostRequest` events and waits for `core.host_reply`
//! (one bridge, I3). The Svelte driver answers them in TypeScript; this host
//! answers them natively, in-process.
//!
//! The core thread is blocked while it waits for an answer, so every request
//! is answered on a thread of its own and the reply dispatched from there.

pub mod device;
#[cfg(test)]
pub mod fakes;
mod files;
mod google;
pub mod http;
pub mod keys;
mod transcribe;
mod tts;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use futures::executor::block_on;
use onspot_app::{AppSettings, CallReport};
use onspot_bridge::language::LANGUAGE_DOWNLOAD_PROGRESS;
use onspot_bridge::practice::{CORE_HOST_REPLY, PRACTICE_AUDIO_LEVEL, PRACTICE_STT_PROGRESS};
use onspot_bridge::{Core, dispatch};
use onspot_ports::{
    AudioCapture, AudioClip, AudioFrame, AudioLevelSink, AudioPlayback, CancelToken,
    CaptureOptions, CoreError, HttpClient, HttpRequest, ModelProgress, PlaybackRequest,
    SpeechPiece, SpeechTrack, SttEngine, SttOptions, SttProgressSink, TtsEngine,
};
use serde::Deserialize;
use serde_json::{Value, json};

use self::files::ChosenFile;
use self::google::{GoogleAuth, GoogleContext};
use self::keys::KeyStore;
use crate::speech::language_data;

/// Levels go to the core at most this often (the meter needs no more).
const LEVEL_INTERVAL: Duration = Duration::from_millis(50);

/// What the host answers with.
pub struct HostEngines {
    pub capture: Arc<dyn AudioCapture>,
    pub stt: Arc<dyn SttEngine>,
    pub tts: Arc<dyn TtsEngine>,
    pub playback: Arc<dyn AudioPlayback>,
    /// Sends the core's HTTP once the host has added the key.
    pub http: Arc<dyn HttpClient>,
    pub keys: KeyStore,
    /// Which required model files are on this device (a seam for tests).
    pub cache: Arc<dyn language_data::LanguageCache>,
    /// Fetches a model file's bytes (the network in the app, instant in tests).
    pub fetcher: Arc<dyn language_data::Fetcher>,
}

/// Answers the core's host requests.
pub struct Host {
    core: Arc<Core>,
    engines: HostEngines,
    /// The latest settings the core was configured with, so a cloud read-back
    /// can choose its provider, model and voice (the core's `SpeechPiece`
    /// carries only the text and the local voice).
    settings: Mutex<AppSettings>,
    /// The last take, which `stt.transcribe` reads (the core sends only options).
    last_frame: Mutex<Option<AudioFrame>>,
    /// The language download in flight; `language.cancel` marks it cancelled.
    stop_download: Mutex<Option<CancelToken>>,
    /// The backup file the learner chose, for the core's `fs.save`/`fs.pick`.
    chosen_file: ChosenFile,
    /// Google Drive sign-in and its access token (`oauth.*`).
    google: GoogleAuth,
    /// Asks the window to open a page in the browser; set once it exists.
    page_opener: Mutex<Option<PageOpener>>,
    /// Live reports (levels, recognizer progress) for the core, sent from a
    /// thread of their own: a sink may be called inside an engine's own
    /// `block_on`, and executors must not nest.
    reports: Mutex<mpsc::Sender<Report>>,
}

/// One live report for the core: a `practice.*` command and its payload.
type Report = (&'static str, Value);

/// Hands a page to the window to open in the browser.
pub type PageOpener = Box<dyn Fn(String) + Send>;

impl Host {
    pub fn new(core: Arc<Core>, engines: HostEngines, settings: AppSettings) -> Arc<Self> {
        let (reports, queue) = mpsc::channel::<Report>();
        let reporter_core = core.clone();
        let spawned = std::thread::Builder::new()
            .name(String::from("onspot-host-reports"))
            .spawn(move || {
                for (command, payload) in queue {
                    let _ = block_on(dispatch(&reporter_core, command, payload));
                }
            });
        if let Err(error) = spawned {
            eprintln!("[onspot-rune] live reports are off: {error}");
        }
        Arc::new(Self {
            core,
            engines,
            settings: Mutex::new(settings),
            last_frame: Mutex::new(None),
            stop_download: Mutex::new(None),
            chosen_file: ChosenFile::default(),
            google: GoogleAuth::new(crate::data::sync::google_client_id()),
            page_opener: Mutex::new(None),
            reports: Mutex::new(reports),
        })
    }

    /// Keeps the settings a cloud read-back needs; the core sends them
    /// whenever it configures the practice loop.
    pub fn remember_settings(&self, settings: &AppSettings) {
        *self.settings.lock().unwrap_or_else(PoisonError::into_inner) = settings.clone();
    }

    fn current_settings(&self) -> AppSettings {
        self.settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Records a cloud call a driver-side engine made in the core's usage
    /// ledger (`usage.record_call`'s work, without a bridge round trip).
    pub(super) fn record_cloud(&self, report: CallReport) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as u64)
            .unwrap_or_default();
        block_on(self.core.usage_ledger().record_call(&report, now));
    }

    /// Reports one language download part's progress to the core (blocking:
    /// a download runs on its own host thread, not inside an executor).
    fn language_report(&self) -> impl Fn(&ModelProgress) + '_ {
        move |progress| {
            let payload = serde_json::json!({ "progress": progress });
            if let Err(error) = block_on(dispatch(&self.core, LANGUAGE_DOWNLOAD_PROGRESS, payload))
            {
                eprintln!("[onspot-rune] language download progress was refused: {error}");
            }
        }
    }

    /// A fresh cancellation token for one language download, kept so
    /// `language.cancel` can stop it.
    fn begin_engine(&self) -> CancelToken {
        let token = CancelToken::new();
        *self
            .stop_download
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(token.clone());
        token
    }

    /// Stops the language download in flight.
    fn cancel_engine(&self) {
        let running = self
            .stop_download
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(token) = running.as_ref() {
            token.cancel();
        }
    }

    /// A sender of live reports for an engine's sink.
    fn reporter(&self) -> mpsc::Sender<Report> {
        self.reports
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Lets the host open pages in the browser through the window (only a
    /// frame can reach the system).
    pub fn set_page_opener(&self, opener: PageOpener) {
        *self
            .page_opener
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(opener);
    }

    fn open_page(&self, url: String) {
        let opener = self
            .page_opener
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        match opener.as_ref() {
            Some(open) => open(url),
            None => eprintln!("[onspot-rune] no window to open {url}"),
        }
    }

    fn google_context(&self) -> GoogleContext<'_> {
        GoogleContext {
            keys: &self.engines.keys,
            http: self.engines.http.as_ref(),
        }
    }

    /// Hands the core's next `fs.save` or `fs.pick` the file the learner
    /// chose (`None`: cancelled).
    pub fn choose_file(&self, path: Option<PathBuf>) {
        self.chosen_file.choose(path);
    }

    /// The learner's keys, for the Settings screen.
    pub fn keys(&self) -> &KeyStore {
        &self.engines.keys
    }

    /// The network, for the usage monitor's account probes.
    pub fn http(&self) -> &Arc<dyn HttpClient> {
        &self.engines.http
    }

    /// Which required model files are on this device.
    pub fn language_cache(&self) -> &dyn language_data::LanguageCache {
        self.engines.cache.as_ref()
    }

    /// Reads `piece` aloud: synthesizes it, then starts it on the speakers
    /// (a newer clip stops the one playing). Returns once playback starts.
    pub fn speak(
        &self,
        piece: &SpeechPiece,
        attempt_id: &str,
        track: SpeechTrack,
    ) -> Result<(), CoreError> {
        let clip = tts::synthesize(
            &*self.engines.tts,
            piece,
            &self.current_settings(),
            &self.engines.keys,
            self,
        )?;
        let request = PlaybackRequest {
            attempt_id: attempt_id.to_owned(),
            track,
            label: piece.text.clone(),
            segment_index: None,
            clip,
        };
        block_on(self.engines.playback.play(request))
    }

    /// Stops whatever is playing.
    pub fn stop_speaking(&self) {
        self.engines.playback.stop();
    }

    /// Plays a take's stored recording through the shared player.
    pub fn play_recording(
        &self,
        attempt_id: &str,
        mime: &str,
        bytes: Vec<u8>,
    ) -> Result<(), CoreError> {
        let request = PlaybackRequest {
            attempt_id: attempt_id.to_owned(),
            track: SpeechTrack::Recording,
            label: String::from("Your recording"),
            segment_index: None,
            clip: AudioClip {
                mime: mime.to_owned(),
                bytes,
            },
        };
        block_on(self.engines.playback.play(request))
    }

    /// Answers one request on a thread of its own.
    pub fn handle(self: &Arc<Self>, id: u32, method: String, payload: String) {
        let host = self.clone();
        let spawned = std::thread::Builder::new()
            .name(format!("onspot-host-{method}"))
            .spawn(move || {
                let arguments = serde_json::from_str(&payload).unwrap_or(Value::Null);
                // A panicking engine must still answer, or the core waits forever.
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    host.answer(&method, arguments)
                }))
                .unwrap_or_else(|_| {
                    Err(CoreError::new(
                        "driver.host_panicked",
                        format!("{method} panicked"),
                    ))
                });
                if let Err(error) = &outcome {
                    eprintln!(
                        "[onspot-rune] host {method} failed: {}: {}",
                        error.code, error.message
                    );
                }
                host.reply(id, outcome);
            });
        if let Err(error) = spawned {
            self.reply(
                id,
                Err(CoreError::new("driver.thread_failed", error.to_string())),
            );
        }
    }

    fn answer(&self, method: &str, arguments: Value) -> Result<Value, CoreError> {
        match method {
            "capture.start" => {
                let options: CaptureOptions = parse(method, arguments)?;
                let levels = Arc::new(LevelForwarder::new(self.reporter()));
                block_on(self.engines.capture.start(&options, levels))?;
                Ok(json!({}))
            }
            "capture.stop" => {
                let frame = block_on(self.engines.capture.stop())?;
                *self
                    .last_frame
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = Some(frame.clone());
                to_value(&frame)
            }
            "capture.cancel" => {
                block_on(self.engines.capture.cancel())?;
                Ok(json!({}))
            }
            "stt.transcribe" => {
                #[derive(Deserialize)]
                struct Request {
                    options: SttOptions,
                }
                let request: Request = parse(method, arguments)?;
                let frame = self
                    .last_frame
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone()
                    .ok_or_else(|| {
                        CoreError::new("practice.transcription_failed", "no take was captured")
                    })?;
                let progress = ProgressForwarder(Mutex::new(self.reporter()));
                let transcript = transcribe::run(
                    &*self.engines.stt,
                    &frame,
                    &request.options,
                    &progress,
                    &self.engines.keys,
                    self,
                )
                .map_err(|error| failed("practice.transcription_failed", error))?;
                to_value(&transcript)
            }
            "tts.synthesize" => {
                let piece: SpeechPiece = parse(method, arguments)?;
                let clip = tts::synthesize(
                    &*self.engines.tts,
                    &piece,
                    &self.current_settings(),
                    &self.engines.keys,
                    self,
                )?;
                to_value(&clip)
            }
            "language.download_stt" => {
                #[derive(Deserialize)]
                #[serde(rename_all = "camelCase")]
                struct Request {
                    language_id: String,
                }
                let request: Request = parse(method, arguments)?;
                let report = self.language_report();
                let token = self.begin_engine();
                language_data::download_stt(
                    &request.language_id,
                    &report,
                    &token,
                    self.engines.fetcher.as_ref(),
                )
                .map(|()| json!({}))
                .map_err(|error| failed("language.download_failed", error))
            }
            "language.download_voice" => {
                #[derive(Deserialize)]
                #[serde(rename_all = "camelCase")]
                struct Request {
                    voice_id: String,
                }
                let request: Request = parse(method, arguments)?;
                let report = self.language_report();
                let token = self.begin_engine();
                language_data::download_voice(
                    &request.voice_id,
                    &report,
                    &token,
                    self.engines.fetcher.as_ref(),
                )
                .map(|()| json!({}))
                .map_err(|error| failed("language.download_failed", error))
            }
            "language.cancel" => {
                self.cancel_engine();
                Ok(json!({}))
            }
            "fs.save" => files::save(&self.chosen_file, &parse(method, arguments)?),
            "fs.pick" => files::pick(&self.chosen_file),
            "http.sync" => http::sync(self.engines.http.as_ref(), parse(method, arguments)?),
            "oauth.connect" => self
                .google
                .connect(&self.google_context(), &|url| self.open_page(url)),
            "oauth.access_token" => {
                #[derive(Deserialize)]
                #[serde(rename_all = "camelCase")]
                struct Request {
                    #[serde(default)]
                    force_refresh: bool,
                }
                let request: Request = parse(method, arguments)?;
                self.google
                    .access_token(&self.google_context(), request.force_refresh)
            }
            "oauth.account" => self.google.account(&self.google_context()),
            "oauth.disconnect" => self.google.disconnect(&self.google_context()),
            "http.request" => {
                let request =
                    http::with_key(parse::<HttpRequest>(method, arguments)?, &self.engines.keys)?;
                to_value(&block_on(
                    self.engines.http.send(&request, &CancelToken::new()),
                )?)
            }
            other => Err(CoreError::new(
                "bridge.unavailable",
                format!("the desktop app does not answer `{other}` yet"),
            )),
        }
    }

    fn reply(&self, id: u32, outcome: Result<Value, CoreError>) {
        let payload = match outcome {
            Ok(result) => json!({ "id": id, "result": result }),
            Err(error) => {
                json!({ "id": id, "error": { "code": error.code, "message": error.message } })
            }
        };
        if let Err(error) = block_on(dispatch(&self.core, CORE_HOST_REPLY, payload)) {
            eprintln!("[onspot-rune] a host reply was refused: {error}");
        }
    }
}

/// The host in `scheme://host[:port]/...` (the Svelte `hostOf`).
pub(super) fn host_of(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or(url)
        .rsplit('@')
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// Keeps the inner failure's code readable in the message the core logs.
fn failed(code: &str, error: CoreError) -> CoreError {
    if error.code == code {
        return error;
    }
    CoreError::new(code, format!("{}: {}", error.code, error.message))
}

fn parse<T: serde::de::DeserializeOwned>(method: &str, arguments: Value) -> Result<T, CoreError> {
    serde_json::from_value(arguments)
        .map_err(|error| CoreError::new("bridge.invalid_payload", format!("{method}: {error}")))
}

fn to_value<T: serde::Serialize>(value: &T) -> Result<Value, CoreError> {
    serde_json::to_value(value)
        .map_err(|error| CoreError::new("driver.unexpected_response", error.to_string()))
}

/// Sends live microphone levels to the core, at most every [`LEVEL_INTERVAL`].
struct LevelForwarder {
    reports: Mutex<mpsc::Sender<Report>>,
    started: Instant,
    /// Milliseconds after `started` when a level was last sent.
    last_sent_ms: AtomicU64,
}

impl LevelForwarder {
    fn new(reports: mpsc::Sender<Report>) -> Self {
        Self {
            reports: Mutex::new(reports),
            started: Instant::now(),
            last_sent_ms: AtomicU64::new(0),
        }
    }
}

impl AudioLevelSink for LevelForwarder {
    fn level(&self, level: f32) {
        let now_ms = self.started.elapsed().as_millis() as u64;
        let last = self.last_sent_ms.load(Ordering::Relaxed);
        // Always pass the closing zero; otherwise throttle.
        if level > 0.0 && now_ms.saturating_sub(last) < LEVEL_INTERVAL.as_millis() as u64 {
            return;
        }
        self.last_sent_ms.store(now_ms, Ordering::Relaxed);
        let reports = self.reports.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = reports.send((PRACTICE_AUDIO_LEVEL, json!({ "level": level })));
    }
}

/// Sends recognizer progress to the core.
struct ProgressForwarder(Mutex<mpsc::Sender<Report>>);

impl SttProgressSink for ProgressForwarder {
    fn progress(&self, progress: &ModelProgress) {
        let reports = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = reports.send((PRACTICE_STT_PROGRESS, json!({ "progress": progress })));
    }
}
