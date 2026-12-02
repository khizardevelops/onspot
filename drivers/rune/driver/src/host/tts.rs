// SPDX-License-Identifier: AGPL-3.0-or-later

//! `tts.synthesize`: on this device (Supertonic) or through the learner's
//! cloud provider, as the settings choose.
//!
//! The core's `SpeechPiece` names only the text, the local voice and the mode;
//! the provider, model and cloud voice stay in the driver's settings, as they
//! do in the Svelte host. Cloud clips are requested as MP3 (or WAV from a
//! server without it), which the shared player decodes.

use std::collections::BTreeMap;
use std::time::Duration;

use futures::executor::block_on;
use onspot_app::{AppSettings, CallReport};
use onspot_ports::{AudioClip, CancelToken, CoreError, EngineMode, SpeechPiece, TtsEngine};

use super::keys::{KeySlot, KeyStore, key_id};
use super::{Host, host_of};

/// ElevenLabs' public API.
const ELEVENLABS_BASE_URL: &str = "https://api.elevenlabs.io/v1";

/// ElevenLabs' multilingual model, used when Settings names none.
const ELEVENLABS_DEFAULT_MODEL: &str = "eleven_multilingual_v2";

/// MP3 at 44.1 kHz: the compact format the shared player decodes.
const ELEVENLABS_OUTPUT_FORMAT: &str = "mp3_44100_128";

/// The OpenAI-compatible speech endpoint's default base.
const OPENAI_BASE_URL: &str = "https://api.openai.com/v1";

/// The key slot each cloud provider stores its key under.
const ELEVENLABS_SLOT: &str = "elevenlabs";
const OPENAI_SLOT: &str = "openai-tts";

/// How long a cloud synthesis may take.
const CLOUD_TIMEOUT: Duration = Duration::from_secs(60);

pub(super) fn synthesize(
    local: &dyn TtsEngine,
    piece: &SpeechPiece,
    settings: &AppSettings,
    keys: &KeyStore,
    host: &Host,
) -> Result<AudioClip, CoreError> {
    match piece.mode {
        EngineMode::Local => block_on(local.synthesize(piece, &CancelToken::new())),
        EngineMode::Cloud => match settings.tts_cloud_provider.as_str() {
            "openai" => openai(piece, settings, keys, host),
            _ => elevenlabs(piece, settings, keys, host),
        },
    }
}

/// How the Svelte driver counts characters: JavaScript's `String.length`.
fn characters(text: &str) -> u64 {
    text.encode_utf16().count() as u64
}

/// The ledger's key id, with the Svelte `NO_KEY` bucket for a keyless server.
fn cloud_key_id(key: &str) -> String {
    if key.trim().is_empty() {
        String::from("no-key")
    } else {
        key_id(key.trim())
    }
}

fn elevenlabs(
    piece: &SpeechPiece,
    settings: &AppSettings,
    keys: &KeyStore,
    host: &Host,
) -> Result<AudioClip, CoreError> {
    let key = require_key(
        keys,
        ELEVENLABS_SLOT,
        "add an ElevenLabs API key in Settings",
    )?;
    let model = non_empty(&settings.eleven_labs_model, ELEVENLABS_DEFAULT_MODEL);
    let voice = non_empty(&settings.eleven_labs_voice_id, "Xb7hH8MSUJpSbSDYk0k2");
    let url = format!(
        "{ELEVENLABS_BASE_URL}/text-to-speech/{}?output_format={ELEVENLABS_OUTPUT_FORMAT}",
        encode(voice)
    );
    let body = serde_json::json!({ "text": piece.text, "model_id": model });
    let headers = BTreeMap::from([
        (String::from("xi-api-key"), key.clone()),
        (
            String::from("Content-Type"),
            String::from("application/json"),
        ),
        (String::from("Accept"), String::from("audio/*")),
    ]);
    let (status, response_headers, bytes) = post(&url, &headers, &body.to_string())?;
    if status == 402 && paid_plan(&bytes) {
        return Err(CoreError::new(
            "speech.paid_plan_voice",
            "This ElevenLabs voice is from the Voice Library, which the free plan cannot use \
             through the API. Choose another voice in Settings → Text-to-speech, or upgrade \
             your ElevenLabs plan.",
        ));
    }
    let clip = read_audio(status, bytes, "ElevenLabs")?;
    host.record_cloud(CallReport {
        host: host_of(&url),
        model: model.to_owned(),
        key_id: cloud_key_id(&key),
        characters: characters(&piece.text),
        headers: response_headers,
        ..CallReport::default()
    });
    Ok(clip)
}

fn openai(
    piece: &SpeechPiece,
    settings: &AppSettings,
    keys: &KeyStore,
    host: &Host,
) -> Result<AudioClip, CoreError> {
    let base = non_empty(&settings.tts_api_base_url, OPENAI_BASE_URL).trim_end_matches('/');
    let url = format!("{base}/audio/speech");
    let model = non_empty(&settings.tts_api_model, "gpt-4o-mini-tts");
    let voice = non_empty(&settings.tts_api_voice, "alloy");

    let key = if host_of(base).split(':').next() == Some("api.openai.com") {
        Some(require_key(
            keys,
            OPENAI_SLOT,
            "add an OpenAI API key in Settings",
        )?)
    } else {
        read_key(keys, OPENAI_SLOT)?.filter(|key| !key.trim().is_empty())
    };

    for format in ["mp3", "wav"] {
        let mut headers = BTreeMap::from([(
            String::from("Content-Type"),
            String::from("application/json"),
        )]);
        if let Some(key) = &key {
            headers.insert(
                String::from("Authorization"),
                format!("Bearer {}", key.trim()),
            );
        }
        let body = serde_json::json!({
            "model": model,
            "voice": voice,
            "input": piece.text,
            "response_format": format,
        });
        let (status, response_headers, bytes) = post(&url, &headers, &body.to_string())?;
        // Some self-hosted servers only speak WAV; ask them once more.
        if format == "mp3" && matches!(status, 400 | 415 | 422) {
            continue;
        }
        let clip = read_audio(status, bytes, "the speech API")?;
        host.record_cloud(CallReport {
            host: host_of(&url),
            model: model.to_owned(),
            key_id: cloud_key_id(key.as_deref().unwrap_or_default()),
            characters: characters(&piece.text),
            headers: response_headers,
            ..CallReport::default()
        });
        return Ok(clip);
    }
    unreachable!("the loop returns on its last format")
}

/// The status, headers and body of one cloud response.
type CloudResponse = (u16, BTreeMap<String, String>, Vec<u8>);

/// Sends a JSON request and reads the body as bytes (audio, or an error).
fn post(
    url: &str,
    headers: &BTreeMap<String, String>,
    body: &str,
) -> Result<CloudResponse, CoreError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(CLOUD_TIMEOUT))
        .build()
        .into();
    let mut call = agent.post(url);
    for (name, value) in headers {
        call = call.header(name, value);
    }
    let response = call
        .send(body)
        .map_err(|error| CoreError::new("speech.cloud_failed", error.to_string()))?;
    let status = response.status().as_u16();
    let response_headers: BTreeMap<String, String> = response
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned()))
        })
        .collect();
    let bytes = response
        .into_body()
        .read_to_vec()
        .map_err(|error| CoreError::new("speech.cloud_failed", error.to_string()))?;
    Ok((status, response_headers, bytes))
}

fn read_audio(status: u16, bytes: Vec<u8>, provider: &str) -> Result<AudioClip, CoreError> {
    if !(200..300).contains(&status) {
        let detail = String::from_utf8_lossy(&bytes);
        return Err(CoreError::new(
            "speech.cloud_failed",
            format!("{provider} answered {status}: {detail}"),
        ));
    }
    if bytes.is_empty() {
        return Err(CoreError::new(
            "speech.cloud_failed",
            format!("{provider} sent no audio"),
        ));
    }
    let mime = if bytes.starts_with(b"RIFF") {
        "audio/wav"
    } else {
        "audio/mpeg"
    };
    Ok(AudioClip {
        mime: String::from(mime),
        bytes,
    })
}

fn require_key(keys: &KeyStore, slot: &str, advice: &str) -> Result<String, CoreError> {
    read_key(keys, slot)?
        .filter(|key| !key.trim().is_empty())
        .ok_or_else(|| CoreError::new("speech.cloud_unconfigured", advice))
}

fn read_key(keys: &KeyStore, slot: &str) -> Result<Option<String>, CoreError> {
    let slot = KeySlot::new(slot).expect("a plain slot id");
    keys.read(&slot)
        .map_err(|error| CoreError::new("http.keys_unavailable", error))
}

/// ElevenLabs' `paid_plan_required` refusal (HTTP 402): a Voice Library voice
/// on the free plan, which the learner can recover from by choosing another.
fn paid_plan(body: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value["detail"]["code"].as_str().map(str::to_owned))
        .is_some_and(|code| code == "paid_plan_required")
}

fn non_empty<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.trim().is_empty() {
        fallback
    } else {
        value.trim()
    }
}

/// Percent-encodes a voice id for the path (ids are alphanumeric today, but a
/// custom voice id is not promised to be).
fn encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cloud_voice_without_a_key_asks_for_one() {
        let error = require_key(
            &KeyStore::memory(),
            ELEVENLABS_SLOT,
            "add an ElevenLabs API key in Settings",
        )
        .unwrap_err();

        assert_eq!(error.code, "speech.cloud_unconfigured");
    }

    #[test]
    fn the_voice_id_is_percent_encoded_and_the_host_parsed() {
        assert_eq!(encode("a b/c"), "a%20b%2Fc");
        assert_eq!(host_of("https://api.openai.com/v1"), "api.openai.com");
        assert_eq!(host_of("http://localhost:1234/v1"), "localhost:1234");
        assert_eq!(cloud_key_id(""), "no-key");
    }
}
