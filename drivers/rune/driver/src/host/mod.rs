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
pub mod http;
pub mod keys;
mod transcribe;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use futures::executor::block_on;
use onspot_bridge::practice::{CORE_HOST_REPLY, PRACTICE_AUDIO_LEVEL, PRACTICE_STT_PROGRESS};
use onspot_bridge::{Core, dispatch};
use onspot_ports::{
    AudioCapture, AudioFrame, AudioLevelSink, AudioPlayback, CancelToken, CaptureOptions,
    CoreError, HttpClient, HttpRequest, ModelProgress, PlaybackRequest, SpeechPiece, SpeechTrack,
    SttEngine, SttOptions, SttProgressSink, TtsEngine,
};
use serde::Deserialize;
use serde_json::{Value, json};

use self::keys::KeyStore;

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
}

/// Answers the core's host requests.
pub struct Host {
    core: Arc<Core>,
    engines: HostEngines,
    /// The last take, which `stt.transcribe` reads (the core sends only options).
    last_frame: Mutex<Option<AudioFrame>>,
    /// Live reports (levels, recognizer progress) for the core, sent from a
    /// thread of their own: a sink may be called inside an engine's own
    /// `block_on`, and executors must not nest.
    reports: Mutex<mpsc::Sender<Report>>,
}

/// One live report for the core: a `practice.*` command and its payload.
type Report = (&'static str, Value);

impl Host {
    pub fn new(core: Arc<Core>, engines: HostEngines) -> Arc<Self> {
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
            last_frame: Mutex::new(None),
            reports: Mutex::new(reports),
        })
    }

    /// A sender of live reports for an engine's sink.
    fn reporter(&self) -> mpsc::Sender<Report> {
        self.reports
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The learner's keys, for the Settings screen.
    pub fn keys(&self) -> &KeyStore {
        &self.engines.keys
    }

    /// Reads `piece` aloud: synthesizes it, then starts it on the speakers
    /// (a newer clip stops the one playing). Returns once playback starts.
    pub fn speak(
        &self,
        piece: &SpeechPiece,
        attempt_id: &str,
        track: SpeechTrack,
    ) -> Result<(), CoreError> {
        let clip = block_on(self.engines.tts.synthesize(piece, &CancelToken::new()))?;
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
                )
                .map_err(|error| failed("practice.transcription_failed", error))?;
                to_value(&transcript)
            }
            "tts.synthesize" => {
                let piece: SpeechPiece = parse(method, arguments)?;
                let clip = block_on(self.engines.tts.synthesize(&piece, &CancelToken::new()))?;
                to_value(&clip)
            }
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
