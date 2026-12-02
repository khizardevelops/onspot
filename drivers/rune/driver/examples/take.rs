// SPDX-License-Identifier: AGPL-3.0-or-later

//! R4's end-to-end harness: one real take through the practice loop.
//!
//!   GROQ_API_KEY=… cargo run --release -p onspot-rune-driver --example take -- ../../eval/eval2
//!
//! The core runs the loop over an in-memory database; the host answers it
//! natively: a recorded French clip stands in for the microphone, Whisper
//! transcribes it on this machine, and Groq judges it with the key given in
//! the environment (kept in a throwaway key store). Nothing is played.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use onspot_app::{AppSettings, PracticePhase, PracticeSnapshot};
use onspot_bridge::practice::{
    PRACTICE_NEXT_PROMPT, PRACTICE_START_RECORDING, PRACTICE_STOP_AND_ANALYZE,
};
use onspot_ports::{
    AudioCapture, AudioFrame, AudioLevelSink, AudioPlayback, BlobHandle, CaptureOptions, CoreError,
    PlaybackRequest,
};
use onspot_rune_driver::core_host::{CoreClient, DatabaseLocation, Reply, Request, boot_with};
use onspot_rune_driver::host::HostEngines;
use onspot_rune_driver::host::http::NativeHttp;
use onspot_rune_driver::host::keys::{KeySlot, KeyStore};
use onspot_rune_driver::speech::{SupertonicTts, WhisperStt, pcm};
use serde_json::Value;

/// A take as long as the clip, heard from a file.
struct ClipMicrophone(AudioFrame);

#[async_trait]
impl AudioCapture for ClipMicrophone {
    async fn start(
        &self,
        _: &CaptureOptions,
        levels: Arc<dyn AudioLevelSink>,
    ) -> Result<(), CoreError> {
        levels.level(0.5);
        Ok(())
    }

    async fn stop(&self) -> Result<AudioFrame, CoreError> {
        Ok(self.0.clone())
    }

    async fn cancel(&self) -> Result<(), CoreError> {
        Ok(())
    }
}

/// Harness runs make no sound.
struct Silent;

#[async_trait]
impl AudioPlayback for Silent {
    fn prime(&self) {}

    async fn play(&self, _: PlaybackRequest) -> Result<(), CoreError> {
        Ok(())
    }

    fn stop(&self) {}
}

fn main() {
    let folder = std::env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("eval/eval2"), PathBuf::from);
    let key = std::env::var("GROQ_API_KEY").expect("set GROQ_API_KEY to judge the take");
    let clip = std::fs::read_dir(&folder)
        .expect("read the clip folder")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| path.extension().is_some_and(|extension| extension == "mp3"))
        .expect("the folder holds an mp3");

    let (samples, rate) =
        pcm::decode(std::fs::read(&clip).expect("read the clip")).expect("decode");
    let pcm16k = pcm::resample(&samples, rate, pcm::WHISPER_RATE).expect("resample");
    let frame = AudioFrame {
        blob: BlobHandle {
            mime: String::from(pcm::WAV_MIME),
            bytes: pcm::encode_wav(&pcm16k, pcm::WHISPER_RATE).expect("encode"),
        },
        duration_sec: pcm16k.len() as f64 / f64::from(pcm::WHISPER_RATE),
        sample_rate: pcm::WHISPER_RATE,
        pcm: pcm16k,
    };

    let keys = KeyStore::memory();
    keys.write(&KeySlot::new("groq").expect("plain"), &key)
        .expect("store the key");
    let engines = HostEngines {
        capture: Arc::new(ClipMicrophone(frame)),
        stt: Arc::new(WhisperStt::default()),
        tts: Arc::new(SupertonicTts::default()),
        playback: Arc::new(Silent),
        http: Arc::new(NativeHttp),
        keys,
        cache: Arc::new(onspot_rune_driver::speech::language_data::Disk),
        fetcher: Arc::new(onspot_rune_driver::speech::language_data::Network),
    };
    let (client, _) = boot_with(&DatabaseLocation::InMemory, engines).expect("boot");

    let started = Instant::now();
    let settings = AppSettings::default(); // French, B1, exam mode, Groq.
    run(&client, Request::ConfigurePractice(Box::new(settings)));
    let prompted = run(&client, practice(PRACTICE_NEXT_PROMPT));
    println!("prompt: {}", prompted.prompt.text);
    run(&client, practice(PRACTICE_START_RECORDING));
    let judged = run(&client, practice(PRACTICE_STOP_AND_ANALYZE));
    let seconds = started.elapsed().as_secs_f64();

    if let Some(error) = &judged.error {
        eprintln!("FAIL: {} — {}", error.code, error.message);
        std::process::exit(1);
    }
    let take = &judged.attempts.last().expect("the take is saved").attempt;
    println!("heard: {}", take.transcript);
    println!(
        "better: {}",
        take.corrected_text.as_deref().unwrap_or("(none)")
    );
    println!(
        "corrections: {}",
        judged
            .attempts
            .last()
            .map_or(0, |take| take.corrections.len())
    );
    println!(
        "explanation: {}",
        take.explanation.as_deref().unwrap_or("(none)")
    );
    println!("took {seconds:.1} s for a {:.0} s take", take.duration_sec);
    assert_eq!(judged.phase, PracticePhase::Idle);
    assert!(
        take.corrected_text
            .as_deref()
            .is_some_and(|text| !text.is_empty())
    );
}

fn practice(command: &'static str) -> Request {
    Request::Practice {
        command,
        payload: Value::Null,
    }
}

/// Sends `request` and waits (up to five minutes) for the snapshot it answers with.
fn run(client: &CoreClient, request: Request) -> PracticeSnapshot {
    client.send(request);
    let deadline = Instant::now() + Duration::from_secs(300);
    while Instant::now() < deadline {
        for reply in client.drain() {
            match reply {
                Reply::Practice(Ok(snapshot)) => return *snapshot,
                Reply::Practice(Err(error)) => panic!("practice failed: {error}"),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("no answer within five minutes");
}
