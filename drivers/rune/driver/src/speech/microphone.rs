// SPDX-License-Identifier: AGPL-3.0-or-later

//! The microphone for one take, through rodio (cpal).
//!
//! A take records on its own thread, which owns the input stream (a cpal
//! stream is not `Send` on every platform). The thread meters every 10 ms
//! block for the live level and stops at the practice limit; `stop` turns
//! what it heard into Whisper's 16 kHz mono and a WAV clip for storage.

use std::num::NonZero;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use async_trait::async_trait;
use onspot_ports::{
    AudioCapture, AudioFrame, AudioLevelSink, BlobHandle, CaptureOptions, CoreError,
};
use rodio::Source;
use rodio::microphone::MicrophoneBuilder;

use super::pcm::{self, WAV_MIME, WHISPER_RATE};

/// The code the core's practice loop words as "no microphone".
const MICROPHONE_UNAVAILABLE: &str = "practice.microphone_unavailable";

/// The code for a take that failed while recording.
const RECORDING_FAILED: &str = "practice.recording_failed";

/// Levels are reported per block of this many milliseconds.
const LEVEL_BLOCK_MS: u32 = 10;

/// Captures takes from the default input device.
#[derive(Default)]
pub struct MicrophoneCapture {
    take: Mutex<Option<Take>>,
}

/// A take in progress.
struct Take {
    stop: Arc<AtomicBool>,
    recorder: JoinHandle<Result<Heard, CoreError>>,
}

/// What a take heard: mono samples at the device's rate.
struct Heard {
    samples: Vec<f32>,
    sample_rate: u32,
}

#[async_trait]
impl AudioCapture for MicrophoneCapture {
    async fn start(
        &self,
        options: &CaptureOptions,
        levels: Arc<dyn AudioLevelSink>,
    ) -> Result<(), CoreError> {
        // A new take replaces one still running.
        self.finish(false).ok();

        let stop = Arc::new(AtomicBool::new(false));
        let (opened_sender, opened) = mpsc::channel::<Result<(), CoreError>>();
        let max_seconds = options.max_seconds;
        let thread_stop = stop.clone();
        let recorder = thread::Builder::new()
            .name(String::from("onspot-microphone"))
            .spawn(move || record(max_seconds, &thread_stop, levels.as_ref(), &opened_sender))
            .map_err(|error| CoreError::new(RECORDING_FAILED, error.to_string()))?;

        // Report a missing or refused microphone to the caller, not later.
        match opened.recv() {
            Ok(Ok(())) => {
                *self.take.lock().unwrap_or_else(PoisonError::into_inner) =
                    Some(Take { stop, recorder });
                Ok(())
            }
            Ok(Err(error)) => Err(error),
            Err(_) => Err(CoreError::new(
                RECORDING_FAILED,
                "the microphone thread ended before it opened",
            )),
        }
    }

    async fn stop(&self) -> Result<AudioFrame, CoreError> {
        let heard = self
            .finish(true)?
            .ok_or_else(|| CoreError::new("capture.stop", "no take is recording"))?;
        take_frame(heard)
    }

    async fn cancel(&self) -> Result<(), CoreError> {
        self.finish(false).map(|_| ())
    }
}

impl MicrophoneCapture {
    /// Ends the running take, returning what it heard when `keep` is set.
    fn finish(&self, keep: bool) -> Result<Option<Heard>, CoreError> {
        let Some(take) = self
            .take
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        else {
            return Ok(None);
        };
        take.stop.store(true, Ordering::Relaxed);
        let heard = take
            .recorder
            .join()
            .map_err(|_| CoreError::new(RECORDING_FAILED, "the microphone thread panicked"))??;
        Ok(keep.then_some(heard))
    }
}

/// Records until `stop` or the practice limit, metering as it goes.
fn record(
    max_seconds: u32,
    stop: &AtomicBool,
    levels: &dyn AudioLevelSink,
    opened: &mpsc::Sender<Result<(), CoreError>>,
) -> Result<Heard, CoreError> {
    let microphone = match open_microphone() {
        Ok(microphone) => {
            let _ = opened.send(Ok(()));
            microphone
        }
        Err(error) => {
            let _ = opened.send(Err(error.clone()));
            return Err(error);
        }
    };
    let channels = microphone.channels().get();
    let sample_rate = microphone.sample_rate().get();
    let block = (sample_rate * LEVEL_BLOCK_MS / 1000) as usize * usize::from(channels);
    let limit = sample_rate as usize * max_seconds as usize * usize::from(channels);

    let mut interleaved = Vec::with_capacity(limit.min(sample_rate as usize * 60 * 2));
    let mut since_level = 0;
    for sample in microphone {
        if stop.load(Ordering::Relaxed) || interleaved.len() >= limit {
            break;
        }
        interleaved.push(sample);
        since_level += 1;
        if since_level == block {
            levels.level(pcm::meter_level(&interleaved[interleaved.len() - block..]));
            since_level = 0;
        }
    }
    levels.level(0.0);
    Ok(Heard {
        samples: pcm::to_mono(&interleaved, channels),
        sample_rate,
    })
}

fn open_microphone() -> Result<rodio::microphone::Microphone, CoreError> {
    let unavailable =
        |error: &dyn std::fmt::Display| CoreError::new(MICROPHONE_UNAVAILABLE, error.to_string());
    let builder = MicrophoneBuilder::new()
        .default_device()
        .map_err(|error| unavailable(&error))?
        .default_config()
        .map_err(|error| unavailable(&error))?;
    // Mono when the device offers it; the take is mixed down either way.
    let builder = builder
        .prefer_channel_counts([NonZero::new(1).expect("one"), NonZero::new(2).expect("two")]);
    builder.open_stream().map_err(|error| unavailable(&error))
}

/// A heard take as the core stores and transcribes it.
fn take_frame(heard: Heard) -> Result<AudioFrame, CoreError> {
    let duration_sec = heard.samples.len() as f64 / f64::from(heard.sample_rate.max(1));
    let pcm = pcm::resample(&heard.samples, heard.sample_rate, WHISPER_RATE)?;
    let bytes = pcm::encode_wav(&pcm, WHISPER_RATE)?;
    Ok(AudioFrame {
        pcm,
        sample_rate: WHISPER_RATE,
        blob: BlobHandle {
            mime: String::from(WAV_MIME),
            bytes,
        },
        duration_sec,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heard_take_becomes_16_khz_audio_and_a_wav_clip() {
        let heard = Heard {
            samples: vec![0.1; 48_000],
            sample_rate: 48_000,
        };

        let frame = take_frame(heard).expect("frame");

        assert_eq!(frame.sample_rate, WHISPER_RATE);
        assert_eq!(frame.pcm.len(), 16_000);
        assert_eq!(frame.duration_sec, 1.0);
        assert_eq!(frame.blob.mime, WAV_MIME);
        assert!(frame.blob.bytes.starts_with(b"RIFF"));
    }
}
