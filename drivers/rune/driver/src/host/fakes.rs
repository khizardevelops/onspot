// SPDX-License-Identifier: AGPL-3.0-or-later

//! Fake devices for tests: a microphone that hears a tone, a recognizer that
//! hears one sentence, a voice, silent speakers (tests never make a sound),
//! and an LLM that judges every take the same way. Nothing goes online.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use onspot_ports::{
    AudioCapture, AudioClip, AudioFrame, AudioLevelSink, BlobHandle, CancelToken, CaptureOptions,
    CoreError, HttpBytesRequest, HttpBytesResponse, HttpClient, HttpRequest, HttpResponse,
    SpeechPiece, SttEngine, SttOptions, SttProgressSink, Transcript, TtsEngine,
};
use serde_json::json;

use super::HostEngines;
use super::keys::{KeySlot, KeyStore};
use crate::speech::language_data::{Fetcher, LanguageCache};
use crate::speech::pcm::{WAV_MIME, WHISPER_RATE};

/// What the fake recognizer hears. It has one real mistake ("à le"), so
/// the card shows the correct version (a correction that only adds
/// punctuation shows none).
pub const SPOKEN: &str = "Le week-end dernier je suis allé à le montagne";

struct FakeMicrophone;

#[async_trait]
impl AudioCapture for FakeMicrophone {
    async fn start(
        &self,
        _: &CaptureOptions,
        levels: Arc<dyn AudioLevelSink>,
    ) -> Result<(), CoreError> {
        levels.level(0.5);
        Ok(())
    }

    async fn stop(&self) -> Result<AudioFrame, CoreError> {
        // Three seconds of a tone: loud enough not to be a silent take.
        let pcm: Vec<f32> = (0..WHISPER_RATE * 3)
            .map(|index| (index as f32 * 0.05).sin() * 0.4)
            .collect();
        Ok(AudioFrame {
            blob: BlobHandle {
                mime: String::from(WAV_MIME),
                bytes: crate::speech::pcm::encode_wav(&pcm, WHISPER_RATE)?,
            },
            pcm,
            sample_rate: WHISPER_RATE,
            duration_sec: 3.0,
        })
    }

    async fn cancel(&self) -> Result<(), CoreError> {
        Ok(())
    }
}

struct FakeRecognizer;

#[async_trait]
impl SttEngine for FakeRecognizer {
    async fn transcribe(
        &self,
        _: &AudioFrame,
        _: &SttOptions,
        _: &dyn SttProgressSink,
        _: &CancelToken,
    ) -> Result<Transcript, CoreError> {
        Ok(Transcript {
            text: String::from(SPOKEN),
        })
    }
}

/// Never makes a sound (tests must not play audio).
struct FakeSpeakers;

#[async_trait]
impl onspot_ports::AudioPlayback for FakeSpeakers {
    fn prime(&self) {}

    async fn play(&self, _: onspot_ports::PlaybackRequest) -> Result<(), CoreError> {
        Ok(())
    }

    fn stop(&self) {}
}

pub(crate) struct FakeVoice;

#[async_trait]
impl TtsEngine for FakeVoice {
    async fn synthesize(&self, _: &SpeechPiece, _: &CancelToken) -> Result<AudioClip, CoreError> {
        Ok(AudioClip {
            mime: String::from(WAV_MIME),
            bytes: crate::speech::pcm::encode_wav(&[0.0; 160], WHISPER_RATE)?,
        })
    }
}

/// The LLM: answers every chat request with one evaluation (the core's own
/// fixture in `llm-openai/tests/evaluator.rs`) and keeps what it was sent.
#[derive(Default)]
pub struct FakeLlm {
    pub sent: Mutex<Vec<HttpRequest>>,
}

pub const CORRECTED: &str = "Le week-end dernier, je suis allé à la montagne.";

#[async_trait]
impl HttpClient for FakeLlm {
    async fn send(
        &self,
        request: &HttpRequest,
        _: &CancelToken,
    ) -> Result<HttpResponse, CoreError> {
        self.sent.lock().unwrap().push(request.clone());
        let evaluation = json!({
            "correctedText": CORRECTED,
            "spokenLanguage": "French",
            "explanation": { "note": "Très bien.", "mistakes": [] },
            "followUp": { "question": "Avec qui ?", "translation": "With whom?" },
            "corrections": [],
            "vocabulary": [],
            "connectors": []
        });
        let body = json!({
            "choices": [{ "message": { "content": evaluation.to_string() }, "finish_reason": "stop" }]
        });
        Ok(HttpResponse {
            status: 200,
            headers: BTreeMap::new(),
            body: body.to_string(),
        })
    }
}

/// A WebDAV folder in memory holding one backup file behind a login; the
/// LLM's requests still reach the fake LLM. Devices sharing one folder sync
/// with each other.
pub struct FakeWebdav {
    llm: Arc<FakeLlm>,
    /// The `Authorization` header the folder accepts.
    accepted_login: String,
    backup: Mutex<Option<StoredBackup>>,
}

struct StoredBackup {
    bytes: Vec<u8>,
    /// Bumped on every upload; the file's ETag.
    version: u32,
}

/// The login [`fake_engines_with_webdav`] stores.
pub const WEBDAV_USERNAME: &str = "learner";
pub const WEBDAV_PASSWORD: &str = "app-password";

impl FakeWebdav {
    pub fn new(llm: Arc<FakeLlm>) -> Self {
        use base64::Engine as _;
        let login = format!("{WEBDAV_USERNAME}:{WEBDAV_PASSWORD}");
        Self {
            llm,
            accepted_login: format!(
                "Basic {}",
                base64::engine::general_purpose::STANDARD.encode(login)
            ),
            backup: Mutex::new(None),
        }
    }

    /// The backup's bytes, once a device uploaded one.
    pub fn backup(&self) -> Option<Vec<u8>> {
        self.backup
            .lock()
            .unwrap()
            .as_ref()
            .map(|backup| backup.bytes.clone())
    }

    fn answer(&self, request: &HttpBytesRequest) -> HttpBytesResponse {
        let answer = |status: u16, body: Vec<u8>| HttpBytesResponse {
            status,
            headers: BTreeMap::new(),
            body,
        };
        if request.headers.get("Authorization") != Some(&self.accepted_login) {
            return answer(401, b"wrong login".to_vec());
        }

        let mut backup = self.backup.lock().unwrap();
        match (request.method.as_str(), backup.as_mut()) {
            ("PROPFIND", None) | ("GET", None) => answer(404, Vec::new()),
            ("PROPFIND", Some(stored)) => answer(207, propfind_answer(stored).into_bytes()),
            ("GET", Some(stored)) => answer(200, stored.bytes.clone()),
            // Every folder on the way already exists.
            ("MKCOL", _) => answer(405, Vec::new()),
            ("PUT", stored) => {
                let version = stored.map_or(1, |stored| stored.version + 1);
                *backup = Some(StoredBackup {
                    bytes: request.body.clone(),
                    version,
                });
                answer(201, Vec::new())
            }
            (method, _) => answer(405, format!("{method} is not allowed").into_bytes()),
        }
    }
}

fn propfind_answer(stored: &StoredBackup) -> String {
    format!(
        "<?xml version=\"1.0\"?><d:multistatus xmlns:d=\"DAV:\"><d:response><d:propstat><d:prop>\
         <d:getetag>&quot;v{}&quot;</d:getetag>\
         <d:getlastmodified>Thu, 03 Dec 2026 10:00:00 GMT</d:getlastmodified>\
         <d:getcontentlength>{}</d:getcontentlength>\
         </d:prop></d:propstat></d:response></d:multistatus>",
        stored.version,
        stored.bytes.len()
    )
}

#[async_trait]
impl HttpClient for FakeWebdav {
    async fn send(
        &self,
        request: &HttpRequest,
        token: &CancelToken,
    ) -> Result<HttpResponse, CoreError> {
        self.llm.send(request, token).await
    }

    async fn send_bytes(
        &self,
        request: &HttpBytesRequest,
        _: &CancelToken,
    ) -> Result<HttpBytesResponse, CoreError> {
        Ok(self.answer(request))
    }
}

/// A device whose language data is always installed (nothing to download).
struct FakeCache;

impl LanguageCache for FakeCache {
    fn installed(
        &self,
        _language_id: &str,
        _need_stt: bool,
        _need_voice: bool,
        _voice_id: Option<&str>,
    ) -> (bool, bool, Vec<String>) {
        (true, true, Vec::new())
    }
}

/// A device whose language data is missing, so the planner prices a download.
struct MissingCache;

impl LanguageCache for MissingCache {
    fn installed(
        &self,
        _language_id: &str,
        _need_stt: bool,
        _need_voice: bool,
        _voice_id: Option<&str>,
    ) -> (bool, bool, Vec<String>) {
        (false, false, Vec::new())
    }
}

/// Completes a fetch at once without the network or the models folder.
struct InstantFetch;

impl Fetcher for InstantFetch {
    fn fetch(
        &self,
        download: &crate::speech::files::ModelDownload,
        _token: &CancelToken,
        progress: &mut dyn FnMut(u64, u64),
    ) -> Result<(), CoreError> {
        progress(download.bytes, download.bytes);
        Ok(())
    }
}

pub fn fake_engines(llm: Arc<FakeLlm>, key: Option<&str>) -> HostEngines {
    let keys = KeyStore::memory();
    if let Some(key) = key {
        keys.write(&KeySlot::new("groq").unwrap(), key).unwrap();
    }
    HostEngines {
        capture: Arc::new(FakeMicrophone),
        stt: Arc::new(FakeRecognizer),
        tts: Arc::new(FakeVoice),
        playback: Arc::new(FakeSpeakers),
        http: llm,
        keys,
        cache: Arc::new(FakeCache),
        fetcher: Arc::new(InstantFetch),
    }
}

/// Engines whose HTTP reaches `folder`, with its WebDAV login stored.
pub fn fake_engines_with_webdav(folder: Arc<FakeWebdav>) -> HostEngines {
    let mut engines = fake_engines(folder.llm.clone(), Some("gsk_test"));
    let store = |slot: &str, value: &str| {
        engines
            .keys
            .write(&KeySlot::new(slot).unwrap(), value)
            .unwrap();
    };
    store(crate::data::sync::WEBDAV_USERNAME_SLOT, WEBDAV_USERNAME);
    store(crate::data::sync::WEBDAV_PASSWORD_SLOT, WEBDAV_PASSWORD);
    engines.http = folder;
    engines
}

/// Engines whose language data is missing; a download then "succeeds" at once.
pub fn fake_engines_missing_data(llm: Arc<FakeLlm>, key: Option<&str>) -> HostEngines {
    let mut engines = fake_engines(llm, key);
    engines.cache = Arc::new(MissingCache);
    engines
}
