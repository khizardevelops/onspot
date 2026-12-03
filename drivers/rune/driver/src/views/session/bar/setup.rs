// SPDX-License-Identifier: AGPL-3.0-or-later

//! What is left to set up before a take (`stores/processing.ts`): the
//! bar's main action leads there, named for where it goes, and the notice
//! under the bar says what is missing.
//!
//! It holds the same gate as recording itself (`State::llm_ready` and
//! `State::speech_data_ready`), so the two never disagree.

use onspot_app::language;

use super::language_name;
use crate::app::{LanguageDataStatus, State};

/// Which step a missing requirement belongs to (`ProcessingTarget`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupStep {
    SpeechToText,
    Llm,
    TextToSpeech,
}

/// One thing still to set up.
#[derive(Clone, Debug)]
pub struct Requirement {
    pub step: SetupStep,
    /// The step's name, as a list of them reads it ("Speech-to-text").
    pub title: &'static str,
    /// What to do about it, in a sentence.
    pub detail: String,
}

/// Everything the current choices still need, in pipeline order.
pub fn missing(state: &State) -> Vec<Requirement> {
    let data = &state.language_data;
    let mut missing = Vec::new();

    if data.required.stt && !data.installed.stt {
        missing.push(Requirement {
            step: SetupStep::SpeechToText,
            title: "Speech-to-text",
            detail: String::from("Download Whisper small in the Speech-to-text section."),
        });
    }
    if !state.llm_ready() {
        missing.push(Requirement {
            step: SetupStep::Llm,
            title: "LLM",
            detail: llm_detail(state).to_owned(),
        });
    }
    if data.required.voice && !data.installed.voice {
        missing.push(Requirement {
            step: SetupStep::TextToSpeech,
            title: "Text-to-speech",
            detail: format!(
                "Download {} in the Text-to-speech section.",
                voice_name(state).unwrap_or("a voice")
            ),
        });
    }
    missing
}

/// Whether the device's language data is still being checked.
pub fn checking(state: &State) -> bool {
    state.language_data.status == LanguageDataStatus::Checking
}

/// The name of the language whose data is being checked.
pub fn checked_language(state: &State) -> &'static str {
    language_name(&state.language_data.language_id).unwrap_or("language")
}

/// Where the bar's main action leads before a take can start: the LLM is
/// set up on the guided page ("Set up onspot"; Rune shows it in Settings),
/// speech-to-text and read-aloud in their Settings sections.
pub fn destination_label(missing: &[Requirement]) -> &'static str {
    match missing.first() {
        Some(first) if first.step == SetupStep::Llm => "Set up onspot",
        _ => "Open Settings",
    }
}

/// "Speech-to-text, LLM and Text-to-speech": the steps left, as a sentence lists them.
pub fn spoken_list(missing: &[Requirement]) -> String {
    let titles: Vec<&str> = missing
        .iter()
        .map(|requirement| requirement.title)
        .collect();
    match titles.as_slice() {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What the LLM still needs, by where it runs.
fn llm_detail(state: &State) -> &'static str {
    let settings = &state.settings;
    if settings.correction_mode == "local" {
        return "Set the local server URL and model.";
    }
    match settings.llm_provider.as_str() {
        "groq" => "Add a Groq key for the LLM.",
        "deepseek" => "Add a DeepSeek key for the LLM.",
        _ => "Set the custom endpoint URL and model.",
    }
}

/// The read-back voice's name: the chosen one, else the language's first.
fn voice_name(state: &State) -> Option<&'static str> {
    let voices = language::voices_for(&state.settings.target_language);
    voices
        .iter()
        .find(|voice| voice.id == state.settings.tts_voice)
        .or_else(|| voices.first())
        .map(|voice| voice.name.as_str())
}
