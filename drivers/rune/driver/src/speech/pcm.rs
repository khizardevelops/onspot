// SPDX-License-Identifier: AGPL-3.0-or-later

//! Audio as the engines need it: 16 kHz mono for Whisper, WAV for storing and
//! playing clips, and a 0–1 level for the meter.

use std::io::Cursor;

use onspot_ports::CoreError;
use rodio::{Decoder, Source};
use rubato::{FftFixedIn, Resampler};

/// Whisper's input rate.
pub const WHISPER_RATE: u32 = 16_000;

/// The MIME type of every clip this driver makes.
pub const WAV_MIME: &str = "audio/wav";

/// Frames the resampler takes per step.
const RESAMPLE_CHUNK: usize = 1024;

/// The level meter's floor: quieter than this reads as silence (as Rune's meters).
const METER_FLOOR_DB: f32 = -60.0;

/// Averages interleaved channels into one.
pub fn to_mono(interleaved: &[f32], channels: u16) -> Vec<f32> {
    let channels = usize::from(channels.max(1));
    if channels == 1 {
        return interleaved.to_vec();
    }
    interleaved
        .chunks(channels)
        .map(|frame| frame.iter().sum::<f32>() / frame.len() as f32)
        .collect()
}

/// Resamples mono audio with a band-limited (FFT) resampler, so speech going
/// to Whisper keeps no aliasing from a 44.1 or 48 kHz microphone.
pub fn resample(samples: &[f32], from: u32, to: u32) -> Result<Vec<f32>, CoreError> {
    if from == to || samples.is_empty() {
        return Ok(samples.to_vec());
    }
    let mut resampler = FftFixedIn::<f32>::new(from as usize, to as usize, RESAMPLE_CHUNK, 2, 1)
        .map_err(|error| CoreError::new("speech.resample", error.to_string()))?;
    let delay = resampler.output_delay();
    let expected = (samples.len() as u64 * u64::from(to) / u64::from(from)) as usize;
    let mut output = Vec::with_capacity(expected + delay + RESAMPLE_CHUNK);

    let mut position = 0;
    while position < samples.len() {
        let needed = resampler.input_frames_next();
        let end = (position + needed).min(samples.len());
        let chunk = [&samples[position..end]];
        let produced = if end - position == needed {
            resampler.process(&chunk, None)
        } else {
            resampler.process_partial(Some(&chunk), None)
        }
        .map_err(|error| CoreError::new("speech.resample", error.to_string()))?;
        output.extend_from_slice(&produced[0]);
        position = end;
    }
    // Flush what the resampler still holds, then drop its start-up delay.
    let tail = resampler
        .process_partial::<&[f32]>(None, None)
        .map_err(|error| CoreError::new("speech.resample", error.to_string()))?;
    output.extend_from_slice(&tail[0]);
    let trimmed: Vec<f32> = output.into_iter().skip(delay).take(expected).collect();
    Ok(trimmed)
}

/// A 16-bit mono WAV file.
pub fn encode_wav(samples: &[f32], sample_rate: u32) -> Result<Vec<u8>, CoreError> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut bytes, spec)
        .map_err(|error| CoreError::new("speech.encode", error.to_string()))?;
    for sample in samples {
        let clamped = sample.clamp(-1.0, 1.0);
        writer
            .write_sample((clamped * f32::from(i16::MAX)) as i16)
            .map_err(|error| CoreError::new("speech.encode", error.to_string()))?;
    }
    writer
        .finalize()
        .map_err(|error| CoreError::new("speech.encode", error.to_string()))?;
    Ok(bytes.into_inner())
}

/// Any clip rodio can read (WAV, MP3, Ogg Vorbis), as mono samples and their rate.
pub fn decode(bytes: Vec<u8>) -> Result<(Vec<f32>, u32), CoreError> {
    let decoder = Decoder::new(Cursor::new(bytes))
        .map_err(|error| CoreError::new("speech.decode", error.to_string()))?;
    let channels = decoder.channels().get();
    let rate = decoder.sample_rate().get();
    let interleaved: Vec<f32> = decoder.collect();
    Ok((to_mono(&interleaved, channels), rate))
}

/// Scales `samples` down so no peak passes `ceiling`; quieter audio is untouched.
pub fn limit_peak(samples: &mut [f32], ceiling: f32) {
    let peak = samples
        .iter()
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    if peak > ceiling {
        let gain = ceiling / peak;
        samples.iter_mut().for_each(|sample| *sample *= gain);
    }
}

/// A block's loudness on the meter: RMS from -60 dBFS (0) to 0 dBFS (1).
pub fn meter_level(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let mean_square =
        samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32;
    let decibels = 10.0 * mean_square.max(1e-12).log10();
    ((decibels - METER_FLOOR_DB) / -METER_FLOOR_DB).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, seconds: f32, hz: f32) -> Vec<f32> {
        let count = (rate as f32 * seconds) as usize;
        (0..count)
            .map(|index| (index as f32 / rate as f32 * hz * std::f32::consts::TAU).sin() * 0.5)
            .collect()
    }

    #[test]
    fn a_48_khz_take_becomes_16_khz_of_the_same_length() {
        let take = tone(48_000, 2.0, 440.0);

        let resampled = resample(&take, 48_000, WHISPER_RATE).expect("resample");

        assert_eq!(resampled.len(), 32_000);
        // The tone survives at about the same loudness.
        let level = meter_level(&resampled[1000..31_000]);
        assert!((level - meter_level(&take)).abs() < 0.05, "level {level}");
    }

    #[test]
    fn a_wav_clip_decodes_back_to_its_samples() {
        let take = tone(WHISPER_RATE, 0.5, 220.0);

        let bytes = encode_wav(&take, WHISPER_RATE).expect("encode");
        let (decoded, rate) = decode(bytes).expect("decode");

        assert_eq!(rate, WHISPER_RATE);
        assert_eq!(decoded.len(), take.len());
        assert!(decoded.iter().zip(&take).all(|(a, b)| (a - b).abs() < 1e-3));
    }

    #[test]
    fn loud_output_is_limited_and_quiet_output_left_alone() {
        let mut loud = vec![0.2, -1.7, 0.9];
        let mut quiet = vec![0.2, -0.5];

        limit_peak(&mut loud, 0.95);
        limit_peak(&mut quiet, 0.95);

        assert!((loud[1] + 0.95).abs() < 1e-6);
        assert_eq!(quiet, vec![0.2, -0.5]);
    }

    #[test]
    fn stereo_mixes_down_and_silence_reads_zero() {
        assert_eq!(to_mono(&[1.0, 0.0, 0.5, 0.5], 2), vec![0.5, 0.5]);
        assert_eq!(meter_level(&[0.0; 160]), 0.0);
    }
}
