// SPDX-License-Identifier: AGPL-3.0-or-later

//! `stt.transcribe`: a take on this device (Whisper) or through Groq with the
//! learner's key, as the Svelte host chooses by the request's mode.

use std::collections::BTreeMap;
use std::time::Duration;

use futures::executor::block_on;
use onspot_app::CallReport;
use onspot_app::language;
use onspot_ports::{
    AudioFrame, CancelToken, CoreError, EngineMode, SttEngine, SttOptions, SttProgressSink,
    Transcript,
};

use super::Host;
use super::keys::{KeySlot, KeyStore, key_id};

/// Groq's OpenAI-compatible transcription endpoint.
const GROQ_TRANSCRIPTION_URL: &str = "https://api.groq.com/openai/v1/audio/transcriptions";

/// The Groq Whisper model cloud speech-to-text uses (`GROQ_WHISPER_MODEL`).
const GROQ_WHISPER_MODEL: &str = "whisper-large-v3-turbo";

/// The key slot Groq speech-to-text shares with the Groq LLM.
const GROQ_SLOT: &str = "groq";

/// How long a cloud transcription may take.
const CLOUD_TIMEOUT: Duration = Duration::from_secs(120);

/// The multipart boundary; never occurs in a WAV header or in our fields.
const BOUNDARY: &str = "onspot-rune-7d1f0c2a9e4b";

pub(super) fn run(
    local: &dyn SttEngine,
    frame: &AudioFrame,
    options: &SttOptions,
    progress: &dyn SttProgressSink,
    keys: &KeyStore,
    host: &Host,
) -> Result<Transcript, CoreError> {
    match options.mode {
        EngineMode::Local => {
            block_on(local.transcribe(frame, options, progress, &CancelToken::new()))
        }
        EngineMode::Cloud => groq(frame, options, keys, host),
    }
}

/// The learner's Groq key, or the error that asks for one.
fn groq_key(keys: &KeyStore) -> Result<String, CoreError> {
    let slot = KeySlot::new(GROQ_SLOT).expect("a plain slot id");
    keys.read(&slot)
        .map_err(|error| CoreError::new("http.keys_unavailable", error))?
        .filter(|key| !key.trim().is_empty())
        .ok_or_else(|| {
            CoreError::new(
                "speech.cloud_unconfigured",
                "add a Groq API key in Settings",
            )
        })
}

fn groq(
    frame: &AudioFrame,
    options: &SttOptions,
    keys: &KeyStore,
    host: &Host,
) -> Result<Transcript, CoreError> {
    let key = groq_key(keys)?;
    let stt = language::language(&options.language_id).and_then(|language| language.stt.as_ref());
    let code = stt.map_or("en", |stt| stt.code.as_str());
    let model = stt
        .and_then(|stt| stt.cloud_model.as_deref())
        .unwrap_or(GROQ_WHISPER_MODEL);

    let body = multipart(
        &frame.blob.bytes,
        &upload_name(&frame.blob.mime),
        &[
            ("model", model),
            ("language", code),
            ("response_format", "json"),
        ],
    );
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(CLOUD_TIMEOUT))
        .build()
        .into();
    let response = agent
        .post(GROQ_TRANSCRIPTION_URL)
        .header("Authorization", &format!("Bearer {}", key.trim()))
        .header(
            "Content-Type",
            &format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .send(&body[..])
        .map_err(|error| CoreError::new("speech.cloud_failed", error.to_string()))?;
    let status = response.status().as_u16();
    let headers: BTreeMap<String, String> = response
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned()))
        })
        .collect();
    let text = response
        .into_body()
        .read_to_string()
        .map_err(|error| CoreError::new("speech.cloud_failed", error.to_string()))?;
    if !(200..300).contains(&status) {
        return Err(CoreError::new(
            "speech.cloud_failed",
            format!("Groq answered {status}: {text}"),
        ));
    }
    let answer: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| CoreError::new("speech.cloud_failed", error.to_string()))?;
    host.record_cloud(CallReport {
        host: super::host_of(GROQ_TRANSCRIPTION_URL),
        model: model.to_owned(),
        key_id: key_id(key.trim()),
        audio_seconds: frame.duration_sec,
        headers,
        ..CallReport::default()
    });
    Ok(Transcript {
        text: answer["text"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_owned(),
    })
}

/// The file name Groq reads the container format from.
fn upload_name(mime: &str) -> String {
    let extension = match mime {
        "audio/webm" => "webm",
        "audio/ogg" => "ogg",
        "audio/mpeg" => "mp3",
        "audio/mp4" => "m4a",
        _ => "wav",
    };
    format!("audio.{extension}")
}

/// A `multipart/form-data` body: the take as `file`, then text fields.
fn multipart(file: &[u8], file_name: &str, fields: &[(&str, &str)]) -> Vec<u8> {
    let mut body = Vec::with_capacity(file.len() + 512);
    body.extend_from_slice(
        format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\n\
             Content-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(file);
    body.extend_from_slice(b"\r\n");
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_carries_the_take_and_every_field() {
        let body = String::from_utf8_lossy(&multipart(
            b"RIFFdata",
            "audio.wav",
            &[("model", "m"), ("language", "fr")],
        ))
        .into_owned();

        assert!(body.contains("filename=\"audio.wav\""));
        assert!(body.contains("RIFFdata"));
        assert!(body.contains("name=\"language\"\r\n\r\nfr\r\n"));
        assert!(body.ends_with(&format!("--{BOUNDARY}--\r\n")));
    }

    #[test]
    fn a_cloud_take_without_a_key_asks_for_one() {
        let error = groq_key(&KeyStore::memory()).unwrap_err();

        assert_eq!(error.code, "speech.cloud_unconfigured");
    }
}
