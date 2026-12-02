// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Practice screen (R4): a prompt, the recorder, and every take of the
//! session with its feedback. All of it is the core's practice snapshot; the
//! screen only renders it and sends `practice.*` commands.

use onspot_app::{AttemptView, PracticePhase, PracticeSnapshot};
use rune::{El, col, el, row, text};
use rune_kit::{Button, ButtonVariant};

use super::parts::{body, caption, page, red_pen, section, sheet};
use super::{failure, format, usage};
use crate::app::{LanguageDataStatus, Screen, State};
use crate::theme::{Theme, radius, space};

/// The level meter's width, in points.
const METER_WIDTH: f32 = 220.0;

pub fn view(state: &State, theme: &Theme) -> El {
    let Some(practice) = &state.practice else {
        return page(
            theme,
            "practice",
            "Practice",
            [caption(
                theme,
                "loading",
                "Getting the practice loop ready…",
            )],
        );
    };

    let mut body_parts = vec![prompt(theme, practice)];
    if !state.llm_ready() {
        body_parts.push(needs_key(theme));
    }
    if let Some(notice) = usage::practice_notice(state, theme) {
        body_parts.push(notice);
    }
    if let Some(data) = language_data(state, theme) {
        body_parts.push(data);
    }
    body_parts.push(recorder(state, theme, practice));
    if let Some(error) = &practice.error {
        let error = crate::core_host::CoreError::new(&error.code, error.message.clone());
        body_parts.push(failure::inline(theme, "practice-error", &error));
    }
    if !practice.attempts.is_empty() {
        let takes = practice
            .attempts
            .iter()
            .enumerate()
            .rev()
            .map(|(index, take)| take_card(theme, index, take))
            .collect();
        body_parts.push(section(theme, "takes", "Takes", None, takes));
    }
    page(theme, "practice", "Practice", body_parts)
}

fn prompt(theme: &Theme, practice: &PracticeSnapshot) -> El {
    let new_prompt = Button::new("New prompt")
        .variant(ButtonVariant::Ghost)
        .on_press(|state: &mut State| state.practice_command(crate::app::NEXT_PROMPT))
        .build(&theme.kit)
        .key("new-prompt");
    let heading = row()
        .key("heading")
        .w_full()
        .center_y()
        .gap(12.0)
        .child(
            text(practice.prompt.title.as_str())
                .key("title")
                .grow(1.0)
                .min_w(0.0)
                .wrap()
                .font(theme.kit.ty.body_medium)
                .color(theme.desk.ink),
        )
        .child(new_prompt);

    sheet(theme, "prompt")
        .py(space::SHEET_PADDING)
        .gap(6.0)
        .child(heading)
        .child(body(theme, "text", &practice.prompt.text))
        .children(practice.prompt.english_fallback.then(|| {
            caption(
                theme,
                "fallback",
                "Shown in English: there is no prompt in your language yet.",
            )
        }))
}

/// What Practice says while the model files this setup needs are missing or
/// downloading; `None` when everything needed is on the device.
fn language_data(state: &State, theme: &Theme) -> Option<El> {
    let data = &state.language_data;
    let words = match data.status {
        LanguageDataStatus::Checking => "Checking the speech data on this device…",
        LanguageDataStatus::Missing => {
            "This setup runs on the device, but its speech data is not here yet. Download it in Settings or below."
        }
        LanguageDataStatus::Downloading => {
            let cancel = Button::new("Cancel")
                .variant(ButtonVariant::Ghost)
                .on_press(|state: &mut State| state.cancel_language_download())
                .build(&theme.kit)
                .key("cancel-language-data");
            return Some(
                sheet(theme, "language-data")
                    .py(space::SHEET_PADDING)
                    .gap(8.0)
                    .child(body(theme, "why", &data.label))
                    .child(progress(theme, data.progress))
                    .child(
                        row()
                            .key("actions")
                            .gap(8.0)
                            .center_y()
                            .child(caption(theme, "percent", &format!("{:.0}%", data.progress)))
                            .child(cancel),
                    ),
            );
        }
        LanguageDataStatus::Cancelled => {
            "The download was cancelled. Download it before you record."
        }
        LanguageDataStatus::Failed => {
            "The speech data could not be downloaded. Try again in Settings."
        }
        LanguageDataStatus::Ready => return None,
    };

    let mut actions = row().key("actions").gap(8.0).center_y();
    if matches!(
        data.status,
        LanguageDataStatus::Missing | LanguageDataStatus::Cancelled | LanguageDataStatus::Failed
    ) && (data.required.stt || data.required.voice)
    {
        actions = actions.child(
            Button::new("Download")
                .on_press(|state: &mut State| state.download_language_data())
                .build(&theme.kit)
                .key("download-language-data"),
        );
    }
    actions = actions.child(
        Button::new("Open Settings")
            .variant(ButtonVariant::Ghost)
            .on_press(|state: &mut State| state.show(Screen::Settings))
            .build(&theme.kit)
            .key("open-settings"),
    );

    Some(
        sheet(theme, "language-data")
            .py(space::SHEET_PADDING)
            .gap(8.0)
            .fill(theme.desk.warn_soft)
            .child(body(theme, "why", words))
            .child(actions),
    )
}

/// A 0–100 bar of the core's combined download figure.
fn progress(theme: &Theme, percent: f32) -> El {
    let filled = percent.clamp(0.0, 100.0);
    el().key("bar")
        .w(PROGRESS_WIDTH)
        .h(6.0)
        .radius(radius::TAG)
        .fill(theme.desk.well)
        .child(
            el().key("fill")
                .w(PROGRESS_WIDTH * filled / 100.0)
                .h_full()
                .radius(radius::TAG)
                .fill(theme.desk.brand),
        )
}

const PROGRESS_WIDTH: f32 = 240.0;

fn needs_key(theme: &Theme) -> El {
    let open_settings = Button::new("Add a key in Settings")
        .on_press(|state: &mut State| state.show(Screen::Settings))
        .build(&theme.kit)
        .key("open-settings");
    sheet(theme, "needs-key")
        .py(space::SHEET_PADDING)
        .gap(8.0)
        .fill(theme.desk.warn_soft)
        .child(body(
            theme,
            "why",
            "Feedback comes from a language model. Add your Groq or DeepSeek key, or point onspot at your own server, \
             before you record.",
        ))
        .child(row().key("actions").child(open_settings))
}

fn recorder(state: &State, theme: &Theme, practice: &PracticeSnapshot) -> El {
    let controls = match practice.phase {
        PracticePhase::Recording => {
            let stop = Button::new("Stop and check")
                .on_press(|state: &mut State| state.practice_command(crate::app::STOP_AND_ANALYZE))
                .build(&theme.kit)
                .key("stop");
            let cancel = Button::new("Cancel")
                .variant(ButtonVariant::Ghost)
                .on_press(|state: &mut State| state.practice_command(crate::app::CANCEL_RECORDING))
                .build(&theme.kit)
                .key("cancel");
            let clock = format!(
                "{} / {}",
                format::clock(practice.elapsed_seconds),
                format::clock(f64::from(crate::core_host::practice::MAX_RECORDING_SECONDS))
            );
            row()
                .key("controls")
                .gap(12.0)
                .center_y()
                .child(stop)
                .child(cancel)
                .child(
                    text(clock)
                        .key("clock")
                        .font(theme.kit.ty.ui_medium)
                        .color(theme.desk.ink),
                )
                .child(meter(theme, state.level))
        }
        PracticePhase::Transcribing | PracticePhase::Evaluating => {
            let status = practice
                .progress
                .as_ref()
                .map(|progress| progress.status.clone())
                .filter(|status| !status.is_empty())
                .unwrap_or_else(|| practice.status_text.clone());
            let status = if status.is_empty() {
                phase_words(practice.phase).to_owned()
            } else {
                status
            };
            row()
                .key("controls")
                .child(caption(theme, "status", &status))
        }
        PracticePhase::Idle | PracticePhase::Error => {
            let ready = state.llm_ready() && state.speech_data_ready();
            let mut record = Button::new("Record");
            if ready {
                record = record.on_press(|state: &mut State| {
                    state.practice_command(crate::app::START_RECORDING)
                });
            }
            row()
                .key("controls")
                .gap(12.0)
                .center_y()
                .child(record.disabled(!ready).build(&theme.kit).key("record"))
                .child(caption(
                    theme,
                    "hint",
                    "Up to a minute. Space starts and stops.",
                ))
        }
    };
    sheet(theme, "recorder")
        .py(space::SHEET_PADDING)
        .child(controls)
}

/// The live microphone level as a filled bar.
fn meter(theme: &Theme, level: f32) -> El {
    let filled = el()
        .key("level")
        .w(METER_WIDTH * level.clamp(0.0, 1.0))
        .h_full()
        .radius(radius::TAG)
        .fill(theme.desk.brand);
    el().key("meter")
        .w(METER_WIDTH)
        .h(8.0)
        .radius(radius::TAG)
        .fill(theme.desk.well)
        .label("Microphone level")
        .child(filled)
}

fn phase_words(phase: PracticePhase) -> &'static str {
    match phase {
        PracticePhase::Transcribing => "Listening back to your take…",
        PracticePhase::Evaluating => "Checking what you said…",
        _ => "",
    }
}

fn take_card(theme: &Theme, index: usize, take: &AttemptView) -> El {
    let attempt = &take.attempt;
    let heading = caption(
        theme,
        "heading",
        &format!(
            "Take {} · {}",
            index + 1,
            format::duration(attempt.duration_sec)
        ),
    );

    let mut card = col()
        .key(format!("take-{}", attempt.id))
        .w_full()
        .py(12.0)
        .gap(8.0)
        .child(heading)
        .child(labelled(theme, "said", "You said", &attempt.transcript));

    for (position, correction) in take.corrections.iter().enumerate() {
        let item = &correction.correction;
        card = card.child(
            col()
                .key(format!("correction-{position}"))
                .w_full()
                .gap(2.0)
                .child(red_pen(
                    theme,
                    "pen",
                    &item.original,
                    &item.replacement,
                    theme.kit.ty.body,
                ))
                .children(
                    (!item.explanation.is_empty())
                        .then(|| caption(theme, "why", &item.explanation)),
                ),
        );
    }

    if let Some(corrected) = attempt
        .corrected_text
        .as_deref()
        .filter(|text| !text.is_empty())
    {
        let attempt_id = attempt.id.clone();
        let hear = Button::new("Hear it")
            .variant(ButtonVariant::Ghost)
            .on_press(move |state: &mut State| state.speak_track(&attempt_id, "corrected"))
            .build(&theme.kit)
            .key("hear-corrected");
        let mut actions = row().key("actions").gap(8.0).child(hear);
        if attempt.audio_key.is_some() {
            let replay_id = attempt.id.clone();
            actions = actions.child(
                Button::new("Hear your take")
                    .variant(ButtonVariant::Ghost)
                    .on_press(move |state: &mut State| state.play_recording(&replay_id))
                    .build(&theme.kit)
                    .key("hear-recording"),
            );
        }
        card = card
            .child(labelled(theme, "corrected", "Better", corrected))
            .child(actions);
    }
    if let Some(explanation) = attempt
        .explanation
        .as_deref()
        .filter(|text| !text.is_empty())
    {
        card = card.child(super::parts::explanation(theme, "explanation", explanation));
    }
    if let Some(follow_up) = &attempt.follow_up {
        card = card.child(labelled(
            theme,
            "follow-up",
            "Next question",
            &follow_up.question,
        ));
    }
    card
}

fn labelled(theme: &Theme, key: &str, label: &str, words: &str) -> El {
    col()
        .key(key)
        .w_full()
        .gap(2.0)
        .child(caption(theme, "label", label))
        .child(body(theme, "words", words))
}
