// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the bar shows while a take is under way (PracticeScreen.svelte's
//! `recordingLevel` and `workInProgress` snippets): the live level and the
//! clock while recording, then what is happening and how far along while
//! the take is transcribed and checked.

use onspot_app::PracticePhase;
use rune::{El, LoopSpec, TextStyle, col, el, icon, row, text};

use super::Session;
use crate::app::State;
use crate::desk::{fonts, lucide};
use crate::model::MAX_RECORDING_SECONDS;
use crate::theme::Theme;
use crate::views::format;

/// The level and the clock (`.bar-recording`: 10px apart, 9rem wide beside
/// the prompt, growing; as wide as it gets on phones).
const RECORDING_GAP: f32 = 10.0;
const RECORDING_WIDTH: f32 = 144.0;

/// The waveform: as tall as the bar's keys, clipping a loud level (`.waveform`).
const WAVEFORM_HEIGHT: f32 = 32.0;

/// Its pencil-grey strokes (`.waveform span`: 3px wide, 1.75rem tall at
/// rest, 3px apart).
const BAR_COUNT: usize = 36;
const BAR_WIDTH: f32 = 3.0;
const BAR_HEIGHT: f32 = 28.0;
const BAR_GAP: f32 = 3.0;

/// How tall the whole waveform stands for the microphone's level; quiet
/// still shows a shape.
const QUIET_WAVE_SCALE: f32 = 0.35;
const LEVEL_WAVE_GAIN: f32 = 1.8;

/// The clock (`.bar-timer`: 13px mono, tabular figures).
const TIMER: TextStyle = TextStyle::new(13.0, 400.0)
    .family(rune::Family::Mono)
    .features("'tnum' 1");

/// The work in progress (`.bar-busy`: 8px apart, 12rem wide beside the
/// prompt, growing).
const BUSY_GAP: f32 = 8.0;
const BUSY_WIDTH: f32 = 192.0;

/// The spinner (`Loader2` at `size-4`, `animate-spin`: a turn a second).
const SPINNER_SIZE: f32 = 16.0;
const SPINNER_PERIOD: f64 = 1.0;

/// What is happening (`text-[12px] font-medium`), and the room above the
/// progress track (`mt-1`).
const STATUS: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);
const STATUS_GAP: f32 = 8.0;
const TRACK_MARGIN_TOP: f32 = 4.0;

/// The progress track (`<Progress height="4px">`: a slim recessed channel
/// with round ends, filled in the page's ink).
const TRACK_HEIGHT: f32 = 4.0;
const ROUND: f32 = 999.0;

/// How far the track is filled when the core gives no figure: early on
/// while transcribing, nearly there while checking.
const TRANSCRIBING_PERCENT: f32 = 8.0;
const EVALUATING_PERCENT: f32 = 92.0;

/// What the work says when the core says nothing.
const WORKING: &str = "Working…";

/// The live level and the clock, while recording.
pub(super) fn recording_level(state: &State, theme: &Theme, session: &Session) -> El {
    let mut recording = row()
        .key("bar-recording")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .center_y()
        .gap(RECORDING_GAP)
        .child(waveform(state, theme))
        .child(timer(theme, session));
    if !session.phone {
        recording = recording.w(RECORDING_WIDTH);
    }
    recording
}

/// The waveform: a fixed shape, tallest in the middle, the whole of it
/// standing taller for a louder level.
fn waveform(state: &State, theme: &Theme) -> El {
    let scale = QUIET_WAVE_SCALE + state.level.clamp(0.0, 1.0) * LEVEL_WAVE_GAIN;
    let bars = (0..BAR_COUNT).map(|index| {
        el().key(format!("bar-{index}"))
            .w(BAR_WIDTH)
            .h(BAR_HEIGHT * wave_profile(index) * scale)
            .radius(ROUND)
            .fill(theme.palette.muted_foreground)
    });

    row()
        .key("waveform")
        .grow(1.0)
        .min_w(0.0)
        .h(WAVEFORM_HEIGHT)
        .center()
        .gap(BAR_GAP)
        .clip_soft(0.0)
        .a11y_hidden()
        .children(bars)
}

/// One bar's share of the full height (`WAVE_PROFILE`): an envelope peaking
/// in the middle, with a texture that never changes on its own.
fn wave_profile(index: usize) -> f32 {
    let middle = (BAR_COUNT - 1) as f32 / 2.0;
    let index = index as f32;
    let envelope = 1.0 - (index - middle).abs() / middle;
    let texture = 0.58 + (index * 1.73).sin().abs() * 0.42;
    0.2 + envelope * texture
}

/// "0:12 / 1:00": the time so far in the page's ink, the limit muted (and
/// left out on phones).
fn timer(theme: &Theme, session: &Session) -> El {
    let palette = &theme.palette;
    let mut clock = row().key("bar-timer").child(
        text(format::clock(session.practice.elapsed_seconds))
            .key("elapsed")
            .font(TIMER)
            .color(palette.foreground)
            .nowrap(),
    );
    if !session.phone {
        let limit = format::clock(f64::from(MAX_RECORDING_SECONDS));
        clock = clock.child(
            text(format!(" / {limit}"))
                .key("limit")
                .font(TIMER)
                .color(palette.muted_foreground)
                .nowrap(),
        );
    }
    clock
}

/// Transcribing or checking: what is happening and how far along (phones
/// keep the percentage for the track alone).
pub(super) fn work_in_progress(theme: &Theme, session: &Session) -> El {
    let palette = &theme.palette;
    let practice = session.practice;

    let mut status_row = row()
        .key("status-row")
        .w_full()
        .center_y()
        .justify_between()
        .gap(STATUS_GAP)
        .child(
            text(status_text(session))
                .key("status")
                .font(STATUS)
                .color(palette.foreground)
                .shrink()
                .min_w(0.0)
                .truncate(),
        );
    if let Some(progress) = practice.progress.as_ref().filter(|_| !session.phone) {
        status_row = status_row.child(
            text(format!("{:.0}%", progress.progress))
                .key("percent")
                .font(fonts::META)
                .color(palette.muted_foreground)
                .nowrap(),
        );
    }

    let mut busy = row()
        .key("bar-busy")
        .role("status")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .center_y()
        .gap(BUSY_GAP)
        .child(
            icon(&lucide::LOADER_2, SPINNER_SIZE)
                .key("spinner")
                .color(palette.muted_foreground)
                .looping(LoopSpec::rotation(SPINNER_PERIOD)),
        )
        .child(
            col()
                .key("work")
                .grow(1.0)
                .min_w(0.0)
                .child(status_row)
                .child(track(theme, percent_done(session))),
        );
    if !session.phone {
        busy = busy.w(BUSY_WIDTH);
    }
    busy
}

/// What the core says it is doing, or "Working…".
fn status_text(session: &Session) -> String {
    let practice = session.practice;
    let progress_status = practice
        .progress
        .as_ref()
        .map(|progress| progress.status.as_str());
    [Some(practice.status_text.as_str()), progress_status]
        .into_iter()
        .flatten()
        .find(|status| !status.is_empty())
        .unwrap_or(WORKING)
        .to_owned()
}

/// How far along the take is, 0 to 100.
fn percent_done(session: &Session) -> f32 {
    let practice = session.practice;
    match &practice.progress {
        Some(progress) => progress.progress,
        None if practice.phase == PracticePhase::Evaluating => EVALUATING_PERCENT,
        None => TRANSCRIBING_PERCENT,
    }
}

/// The progress track (`ui/Progress.svelte`): a recessed channel in the
/// well's colour, filled `percent` of the way in the page's ink.
fn track(theme: &Theme, percent: f32) -> El {
    let palette = &theme.palette;
    let mut channel = el()
        .key("track")
        .role("progressbar")
        .label("Progress of this take")
        .w_full()
        .h(TRACK_HEIGHT)
        .mt(TRACK_MARGIN_TOP)
        .radius(ROUND)
        .fill(palette.well)
        .clip_rounded(ROUND)
        .child(
            el().key("range")
                .w_frac(percent.clamp(0.0, 100.0) / 100.0)
                .h_full()
                .radius(ROUND)
                .fill(palette.foreground),
        );
    for shadow in &theme.relief.inset_1 {
        channel = channel.box_shadow(*shadow);
    }
    channel
}
