// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Settings screen: the language studied, how each step of the loop runs,
//! and practice reminders. Every change goes through the core (`settings.patch`)
//! into the same `onspot.db` the Svelte app reads.
//!
//! API keys, the voice picker, the language-data download and the usage
//! monitor are here (R4); backups and restore are in [`super::data`].

use rune::{El, TextEdit, Tx, row};
use rune_kit::{Button, ButtonVariant, SegmentedControl, Select, Switch, TextInput};
use serde_json::Value;

use super::parts::{Tone, badge, caption, page, section, setting_row};
use super::{data, format, interface_scale, sync, usage};
use crate::app::{LanguageDataStatus, State};
use crate::languages::OnDevice;
use crate::model::OfflineBadge;
use crate::theme::Theme;

/// The CEFR levels the core's prompts and corrections are written for.
const LEVELS: [&str; 4] = ["A2", "B1", "B2", "C1"];

/// The practice modes: stored value, label, and what it means.
const MODES: [(&str, &str, &str); 3] = [
    ("exam", "Exam", "Formal, correct speech, as an exam expects"),
    (
        "casual",
        "Casual",
        "Everyday speech; formality noted, not insisted on",
    ),
    (
        "freeflow",
        "Free Flow",
        "Talk about anything, with no set prompt",
    ),
];

/// How often reminders come: stored value and label.
const REMINDER_FREQUENCIES: [(&str, &str); 2] = [
    ("frequent", "About once a day"),
    ("infrequent", "About every three days"),
];

/// Where a step runs: the stored values, in segment order.
const ON_DEVICE: &str = "local";
const IN_THE_CLOUD: &str = "cloud";

/// The pickers' keys (one is open at a time: `State::open_picker`).
const STUDY_PICKER: &str = "pick-study-language";
const INSTRUCTION_PICKER: &str = "pick-instruction-language";
const MODE_PICKER: &str = "pick-mode";
const VOICE_PICKER: &str = "pick-voice";
const REMINDER_PICKER: &str = "pick-reminder-frequency";

pub fn view(state: &State, theme: &Theme, overlays: &mut Vec<El>) -> El {
    page(
        theme,
        "settings",
        "Settings",
        [
            language_section(state, theme, overlays),
            processing_section(state, theme, overlays),
            language_data_section(state, theme),
            keys_section(state, theme),
            usage::settings_section(state, theme),
            interface_scale::section_view(state, theme),
            reminders_section(state, theme, overlays),
            data::section_view(state, theme),
            sync::section_view(state, theme, overlays),
        ],
    )
}

fn language_section(state: &State, theme: &Theme, overlays: &mut Vec<El>) -> El {
    let settings = &state.settings;
    let languages = &state.languages;

    let study_options: Vec<(&str, &str)> = languages
        .study
        .iter()
        .map(|choice| (choice.group.label(), choice.label.as_str()))
        .collect();
    let study = picker(
        Select::grouped(STUDY_PICKER, &study_options),
        state,
        STUDY_PICKER,
    )
    .label("Language you are studying")
    .current(languages.study_label(&settings.target_language))
    .menu_width(320.0)
    .on_choose(|state: &mut State, label: &str, _: &mut Tx| {
        if let Some(id) = state.languages.study_id(label).map(str::to_owned) {
            state.change_setting("targetLanguage", Value::from(id));
        }
        state.open_picker = None;
    })
    .build(&theme.kit, overlays);

    let instruction_options: Vec<&str> = languages
        .instruction_for(&settings.target_language)
        .map(|choice| choice.label.as_str())
        .collect();
    let instruction = picker(
        Select::new(INSTRUCTION_PICKER, &instruction_options),
        state,
        INSTRUCTION_PICKER,
    )
    .label("Language of instruction")
    .current(languages.instruction_label(&settings.instruction_language))
    .on_choose(|state: &mut State, label: &str, _: &mut Tx| {
        if let Some(id) = state.languages.instruction_id(label).map(str::to_owned) {
            state.change_setting("instructionLanguage", Value::from(id));
        }
        state.open_picker = None;
    })
    .build(&theme.kit, overlays);

    let level = SegmentedControl::new(
        &LEVELS,
        LEVELS.iter().position(|level| *level == settings.level),
    )
    .label("Your level")
    .on_pick(|state: &mut State, index: usize, _: &mut Tx| {
        state.change_setting("level", Value::from(LEVELS[index]));
    })
    .build(&theme.kit)
    .key("level");

    let mode_labels: Vec<&str> = MODES.iter().map(|(_, label, _)| *label).collect();
    let mode_details: Vec<Option<&str>> =
        MODES.iter().map(|(_, _, detail)| Some(*detail)).collect();
    let current_mode = MODES
        .iter()
        .find(|(value, _, _)| *value == settings.mode)
        .map(|(_, label, _)| *label);
    let mode = picker(Select::new(MODE_PICKER, &mode_labels), state, MODE_PICKER)
        .label("Default mode")
        .details(&mode_details)
        .current(current_mode)
        .on_choose(|state: &mut State, label: &str, _: &mut Tx| {
            if let Some((value, _, _)) =
                MODES.iter().find(|(_, mode_label, _)| *mode_label == label)
            {
                state.change_setting("mode", Value::from(*value));
            }
            state.open_picker = None;
        })
        .build(&theme.kit, overlays);

    let part_of_speech = Switch::new(settings.show_word_pos)
        .label("Show part of speech in word meanings")
        .hide_label()
        .on_toggle(|state: &mut State| {
            let show = !state.settings.show_word_pos;
            state.change_setting("showWordPos", Value::from(show));
        })
        .build(&theme.kit)
        .key("show-word-pos");

    section(
        theme,
        "language",
        "Language",
        None,
        vec![
            setting_row(theme, "row-studying", "Studying", None, study),
            setting_row(
                theme,
                "row-instruction",
                "Explanations in",
                Some("Also translations and word meanings"),
                instruction,
            ),
            setting_row(theme, "row-level", "Level", None, level),
            setting_row(theme, "row-mode", "Default mode", None, mode),
            setting_row(
                theme,
                "row-word-pos",
                "Show part of speech",
                Some("Noun, verb, adjective… beside a word's meaning"),
                part_of_speech,
            ),
        ],
    )
}

fn processing_section(state: &State, theme: &Theme, overlays: &mut Vec<El>) -> El {
    let settings = &state.settings;
    let on_device = state
        .languages
        .study(&settings.target_language)
        .map(|choice| choice.on_device)
        .unwrap_or(OnDevice {
            speech_to_text: false,
            read_back: false,
            correction: false,
        });

    let speech_engine = if !on_device.speech_to_text {
        "cloud only for this language: Groq Whisper"
    } else if settings.stt_mode == ON_DEVICE {
        "Whisper small on this device"
    } else {
        "Groq Whisper in the cloud"
    };
    let provider_name = onspot_app::providers::provider(&settings.llm_provider)
        .name
        .clone();
    let correction_engine = if !on_device.correction {
        String::from("cloud only for this language")
    } else if settings.correction_mode == ON_DEVICE {
        String::from("your own OpenAI-compatible server")
    } else {
        format!("{provider_name} in the cloud")
    };
    // The voice that actually reads here: Supertonic only (Piper has no native
    // engine yet, so a Piper choice reads with the language's Supertonic voice).
    let chosen_voice = state.native_voice_id().and_then(|id| {
        onspot_app::language::voices_for(&settings.target_language)
            .iter()
            .find(|voice| voice.id == id)
    });
    let read_back_engine = if !on_device.read_back {
        String::from("cloud only for this language")
    } else if settings.tts_mode == ON_DEVICE {
        format!(
            "{} on this device",
            chosen_voice.map_or("a voice", |voice| voice.name.as_str())
        )
    } else if settings.tts_cloud_provider == "elevenlabs" {
        String::from("ElevenLabs in the cloud")
    } else {
        String::from("an OpenAI-compatible speech API")
    };

    let rows = vec![
        setting_row(
            theme,
            "row-speech-to-text",
            "Speech-to-text",
            Some(&format!("Turns your recording into text · {speech_engine}")),
            where_it_runs(
                theme,
                "stt-mode",
                &settings.stt_mode,
                on_device.speech_to_text,
                "sttMode",
            ),
        ),
        setting_row(
            theme,
            "row-llm",
            "LLM",
            Some(&format!(
                "Corrects and explains what you said · {correction_engine}"
            )),
            where_it_runs(
                theme,
                "correction-mode",
                &settings.correction_mode,
                on_device.correction,
                "correctionMode",
            ),
        ),
        setting_row(
            theme,
            "row-read-back",
            "Read-back",
            Some(&format!(
                "Reads the corrected sentence back to you · {read_back_engine}"
            )),
            where_it_runs(
                theme,
                "tts-mode",
                &settings.tts_mode,
                on_device.read_back,
                "ttsMode",
            ),
        ),
    ];

    let mut rows = rows;
    if on_device.read_back && settings.tts_mode == ON_DEVICE {
        rows.push(voice_row(state, theme, overlays));
    }
    if settings.tts_mode == IN_THE_CLOUD {
        rows.extend(cloud_rows(state, theme));
    }

    let mut processing = section(
        theme,
        "processing",
        "Processing",
        Some(
            "Each step runs on this device or in the cloud, on its own. Keys stay on this device and never sync.",
        ),
        rows,
    );
    if let Some(offline) = state.offline_badge {
        processing = processing.child(offline_badge(theme, offline));
    }
    processing
}

/// A two-way choice of where a step runs; on-device is unavailable when the
/// language has no local model for the step.
fn where_it_runs(
    theme: &Theme,
    key: &str,
    current: &str,
    local_allowed: bool,
    field: &'static str,
) -> El {
    let selected = if current == ON_DEVICE { 0 } else { 1 };
    let mut control = SegmentedControl::new(&["On this device", "Cloud"], Some(selected))
        .label("Where this step runs")
        .on_pick(move |state: &mut State, index: usize, _: &mut Tx| {
            let value = if index == 0 { ON_DEVICE } else { IN_THE_CLOUD };
            state.change_setting(field, Value::from(value));
        });
    if !local_allowed {
        control = control.segment_state(0, rune_kit::State::Disabled);
    }
    control.build(&theme.kit).key(key)
}

fn offline_badge(theme: &Theme, offline: OfflineBadge) -> El {
    let (words, tone) = match offline {
        OfflineBadge::Complete => ("Offline complete", Tone::Good),
        OfflineBadge::MissingSpeechModel => ("Missing: local STT model", Tone::Warn),
        OfflineBadge::MissingReadBack => ("Missing: local read-back", Tone::Warn),
    };
    badge(theme, "offline-badge", words, tone)
}

/// The cloud read-back's provider, model and voice. The keys themselves are
/// in the API keys section below; a local OpenAI-compatible server needs none.
fn cloud_rows(state: &State, theme: &Theme) -> Vec<El> {
    let settings = &state.settings;
    let selected = usize::from(settings.tts_cloud_provider == "openai");
    let provider = SegmentedControl::new(&["ElevenLabs", "OpenAI / local server"], Some(selected))
        .label("Cloud text-to-speech provider")
        .on_pick(|state: &mut State, index: usize, _: &mut Tx| {
            let value = if index == 0 { "elevenlabs" } else { "openai" };
            state.change_setting("ttsCloudProvider", Value::from(value));
        })
        .build(&theme.kit)
        .key("tts-provider");

    let mut rows = vec![setting_row(
        theme,
        "row-tts-provider",
        "Provider",
        Some("Where the cloud read-back voice comes from"),
        provider,
    )];

    if settings.tts_cloud_provider == "openai" {
        rows.push(setting_text_row(
            state,
            theme,
            "ttsApiBaseUrl",
            "tts-api-base-url",
            "Base URL",
            "A /v1 server that accepts OpenAI's /audio/speech request",
            "https://api.openai.com/v1",
        ));
        rows.push(setting_text_row(
            state,
            theme,
            "ttsApiModel",
            "tts-api-model",
            "Model",
            "The speech model that server serves",
            "gpt-4o-mini-tts",
        ));
        rows.push(setting_text_row(
            state,
            theme,
            "ttsApiVoice",
            "tts-api-voice",
            "Voice",
            "The voice id your speech server expects · OpenAI needs a key, a local server usually does not",
            "alloy",
        ));
    } else {
        rows.push(setting_text_row(
            state,
            theme,
            "elevenLabsModel",
            "elevenlabs-model",
            "Model",
            "The ElevenLabs model that speaks every language",
            "eleven_multilingual_v2",
        ));
        rows.push(setting_text_row(
            state,
            theme,
            "elevenLabsVoiceId",
            "elevenlabs-voice",
            "Voice",
            "A voice id from your ElevenLabs account · add your key under API keys",
            "Xb7hH8MSUJpSbSDYk0k2",
        ));
    }
    rows
}

/// One Settings text field: typed into a draft, stored when it loses focus or
/// Enter is pressed (the Svelte `SettingTextField`).
pub(super) fn setting_text_row(
    state: &State,
    theme: &Theme,
    field: &'static str,
    key: &'static str,
    label: &str,
    hint: &str,
    placeholder: &str,
) -> El {
    let empty = TextEdit::default();
    let draft = state.setting_drafts.get(field).unwrap_or(&empty);
    let input = TextInput::new(draft)
        .label(label)
        .placeholder(placeholder)
        .width(Some(320.0))
        .on_edit(move |state: &mut State| state.edit_setting_text(field))
        .on_change(move |state: &mut State, _: &mut Tx| state.commit_setting_text(field))
        .on_submit(move |state: &mut State, _: &mut Tx| state.commit_setting_text(field))
        .build(&theme.kit)
        .key(key);
    setting_row(theme, &format!("row-{key}"), label, Some(hint), input)
}

/// The voice the on-device read-back speaks with (the Svelte ReadbackSettings
/// picker, as a plain select; a Piper choice reads with the Supertonic voice).
fn voice_row(state: &State, theme: &Theme, overlays: &mut Vec<El>) -> El {
    let settings = &state.settings;
    let voices: Vec<&onspot_app::language::Voice> =
        onspot_app::language::voices_for(&settings.target_language)
            .iter()
            .filter(|voice| voice.engine == "supertonic")
            .collect();
    let labels: Vec<&str> = voices.iter().map(|voice| voice.name.as_str()).collect();
    let current = state
        .native_voice_id()
        .and_then(|id| voices.iter().find(|voice| voice.id == id))
        .map(|voice| voice.name.as_str());

    let picker = picker(Select::new(VOICE_PICKER, &labels), state, VOICE_PICKER)
        .label("Read-back voice")
        .current(current)
        .menu_width(320.0)
        .on_choose(|state: &mut State, label: &str, _: &mut Tx| {
            let chosen = onspot_app::language::voices_for(&state.settings.target_language)
                .iter()
                .find(|voice| voice.name == label)
                .map(|voice| voice.id.clone());
            if let Some(id) = chosen {
                // The chosen voice's files decide what the download needs;
                // changing it re-plans them.
                state.change_setting("ttsVoice", Value::from(id));
            }
            state.open_picker = None;
        })
        .build(&theme.kit, overlays);

    setting_row(
        theme,
        "row-voice",
        "Voice",
        Some("Reads the corrected sentence back to you"),
        picker,
    )
}

/// The local speech data this setup needs, how much is missing, and its
/// download (`language.download`, R4 slice 2). Hidden when nothing is needed.
fn language_data_section(state: &State, theme: &Theme) -> El {
    let data = &state.language_data;
    let needs_local = data.required.stt || data.required.voice;

    let summary = match data.status {
        LanguageDataStatus::Checking => String::from("Checking installed language data…"),
        LanguageDataStatus::Ready => data.label.clone(),
        LanguageDataStatus::Missing => String::from("Download it once to practise offline"),
        LanguageDataStatus::Downloading => data.label.clone(),
        LanguageDataStatus::Cancelled => String::from("Download cancelled"),
        LanguageDataStatus::Failed => data
            .error
            .clone()
            .unwrap_or_else(|| String::from("The download failed")),
    };

    let mut controls = row().key("controls").gap(8.0).center_y();
    match data.status {
        LanguageDataStatus::Missing
        | LanguageDataStatus::Failed
        | LanguageDataStatus::Cancelled => {
            let words = if data.pending.storage > 0 {
                format!(
                    "Download · {}",
                    format::bytes(u64::from(data.pending.storage))
                )
            } else {
                String::from("Download")
            };
            controls = controls.child(
                Button::new(words)
                    .on_press(|state: &mut State| state.download_language_data())
                    .build(&theme.kit)
                    .key("download-language-data"),
            );
        }
        LanguageDataStatus::Downloading => {
            controls = controls
                .child(caption(
                    theme,
                    "progress",
                    &format!("{:.0}%", data.progress),
                ))
                .child(
                    Button::new("Cancel")
                        .variant(ButtonVariant::Ghost)
                        .on_press(|state: &mut State| state.cancel_language_download())
                        .build(&theme.kit)
                        .key("cancel-language-data"),
                );
        }
        LanguageDataStatus::Checking | LanguageDataStatus::Ready => {}
    }

    if !needs_local {
        controls = row().key("controls").child(caption(
            theme,
            "cloud",
            "Cloud engines need no local data",
        ));
    }

    section(
        theme,
        "language-data",
        "On this device",
        None,
        vec![setting_row(
            theme,
            "row-language-data",
            "Speech models and voices",
            Some(summary.as_str()),
            controls,
        )],
    )
}

fn reminders_section(state: &State, theme: &Theme, overlays: &mut Vec<El>) -> El {
    let settings = &state.settings;

    let remind = Switch::new(settings.practice_reminders)
        .label("Remind me to practise")
        .hide_label()
        .on_toggle(|state: &mut State| {
            let remind = !state.settings.practice_reminders;
            state.change_setting("practiceReminders", Value::from(remind));
        })
        .build(&theme.kit)
        .key("practice-reminders");

    let labels: Vec<&str> = REMINDER_FREQUENCIES
        .iter()
        .map(|(_, label)| *label)
        .collect();
    let current = REMINDER_FREQUENCIES
        .iter()
        .find(|(value, _)| *value == settings.reminder_frequency)
        .map(|(_, label)| *label);
    let frequency = picker(
        Select::new(REMINDER_PICKER, &labels),
        state,
        REMINDER_PICKER,
    )
    .label("How often")
    .current(current)
    .on_choose(|state: &mut State, label: &str, _: &mut Tx| {
        if let Some((value, _)) = REMINDER_FREQUENCIES
            .iter()
            .find(|(_, known)| *known == label)
        {
            state.change_setting("reminderFrequency", Value::from(*value));
        }
        state.open_picker = None;
    })
    .build(&theme.kit, overlays);

    section(
        theme,
        "reminders",
        "Reminders",
        None,
        vec![
            setting_row(
                theme,
                "row-reminders",
                "Remind me to practise",
                Some("A nudge in onspot after a while without practice"),
                remind,
            ),
            setting_row(
                theme,
                "row-reminder-frequency",
                "How often",
                None,
                frequency,
            ),
        ],
    )
}

/// A select that opens and closes through `State::open_picker`, so only one
/// list is open at a time.
pub(super) fn picker(select: Select, state: &State, key: &'static str) -> Select {
    select
        .open(state.open_picker == Some(key))
        .on_toggle(move |state: &mut State| {
            state.open_picker = if state.open_picker == Some(key) {
                None
            } else {
                Some(key)
            };
        })
        .on_close(|state: &mut State| state.open_picker = None)
}

/// The cloud keys onspot can use, in the order the section lists them: slot,
/// label, and what the key is for.
const KEY_ROWS: [(&str, &str, &str); 2] = [
    (
        "groq",
        "Groq API key",
        "Groq's LLM, and speech-to-text in the cloud",
    ),
    ("deepseek", "DeepSeek API key", "DeepSeek's LLM"),
];

/// Where typed keys and logins are kept: the system's credential store on a
/// computer, the page's own storage in a browser.
pub(super) const CREDENTIALS_HOME: &str = if cfg!(target_arch = "wasm32") {
    "Kept in this browser"
} else {
    "Kept in this computer's keychain"
};

/// API keys: typed here, kept in the system's credential store, never in the
/// database and never sent to the core (the host adds them to requests).
fn keys_section(state: &State, theme: &Theme) -> El {
    let hint = format!("{CREDENTIALS_HOME}. Keys never sync and never enter your practice data.");
    let rows = KEY_ROWS
        .iter()
        .map(|&(slot, label, hint)| key_row(state, theme, slot, label, hint))
        .collect();
    section(theme, "keys", "API keys", Some(hint.as_str()), rows)
}

fn key_row(state: &State, theme: &Theme, slot: &'static str, label: &str, hint: &str) -> El {
    let saved = state.key_status.get(slot).copied().unwrap_or(false);
    let empty = TextEdit::default();
    let draft = state.key_drafts.get(slot).unwrap_or(&empty);
    let typing = !draft.text.trim().is_empty();

    let field = TextInput::new(draft)
        .secure()
        .label(label)
        .placeholder(if saved {
            "Saved · paste a new key to replace it"
        } else {
            "Paste your key"
        })
        .width(Some(260.0))
        .on_edit(move |state: &mut State| state.key_drafts.entry(slot).or_default())
        .on_submit(move |state: &mut State, _: &mut Tx| state.save_key(slot))
        .build(&theme.kit)
        .key(format!("key-{slot}"));

    let mut controls = row().key("controls").gap(8.0).center_y().child(field);
    if typing {
        controls = controls.child(
            Button::new("Save")
                .on_press(move |state: &mut State| state.save_key(slot))
                .build(&theme.kit)
                .key("save"),
        );
    } else if saved {
        controls = controls.child(
            Button::new("Remove")
                .variant(ButtonVariant::Ghost)
                .on_press(move |state: &mut State| state.save_key(slot))
                .build(&theme.kit)
                .key("remove"),
        );
    }
    setting_row(
        theme,
        &format!("row-key-{slot}"),
        label,
        Some(hint),
        controls,
    )
}
