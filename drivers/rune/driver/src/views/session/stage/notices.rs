// SPDX-License-Identifier: AGPL-3.0-or-later

//! The slim strip of notices under the bar (`.bar-notices` in
//! PracticeScreen.svelte), there only when there is something to say: a
//! failed take, a failed write, what is left to set up, or a usage limit
//! drawing near. Only a problem is tinted (ochre for a limit, brick for a
//! failure); a to-do is plain card stock.
//!
//! Rune adds two things Svelte keeps elsewhere: a write that failed (Svelte
//! toasts it), and the language data's download (Svelte's download card in
//! the layout's dock), offered and followed in the setup notice.

use onspot_bridge::practice::PRACTICE_CLEAR_ERROR;
use rune::{Color, El, Link, LinkPaint, LoopSpec, Span, TextStyle, Tx, col, el, icon, row, text};

use crate::app::{LanguageDataStatus, Screen, State};
use crate::copy::error_copy;
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::palette::mix;
use crate::desk::{fonts, lucide};
use crate::theme::{Theme, radius};
use crate::views::header::BarSpace;
use crate::views::session::bar::setup;

/// The strip (`.bar-notices`: 8px apart, 8px under the bar and the page's
/// gutter at the sides; on phones, above the bar at the bottom, 6px over it).
const STRIP_GAP: f32 = 8.0;
const STRIP_PADDING_TOP: f32 = 8.0;
const PHONE_STRIP_PADDING_BOTTOM: f32 = 6.0;

/// A notice (`.bar-notice`: 8px by 12px, its parts 8px apart, 13px on 1.45 lines).
const NOTICE_PADDING: [f32; 2] = [8.0, 12.0];
const NOTICE_GAP: f32 = 8.0;
const NOTICE_TEXT: TextStyle = TextStyle::new(13.0, 400.0).lh(18.85);

/// A problem's tint: its tone at 30% for the edge, 9% into the card.
const EDGE_SHARE: f32 = 0.3;
const WASH_SHARE: f32 = 0.09;

/// The notice's icon (`size-4`, 2px down to sit on the first line).
const NOTICE_ICON_SIZE: f32 = 16.0;
const NOTICE_ICON_DROP: f32 = 2.0;

/// A failed take's message scrolls past six lines (`max-h-24`); Rune cuts it there.
const ERROR_LINES: usize = 5;

/// The bar's square icon keys (`.icon-button`: 32 x 32).
const ICON_KEY: f32 = 32.0;

/// A key inside a notice (`.reminder-start`: 28px tall, 10px side padding, 12px type).
const NOTICE_KEY_FONT: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);
const NOTICE_KEY_PADDING: [f32; 2] = [5.0, 10.0];

/// The download's spinner and track (LanguageDownloadBar.svelte).
const SPINNER_SIZE: f32 = 16.0;
const SPINNER_PERIOD: f64 = 1.0;
const TRACK_HEIGHT: f32 = 4.0;
const TRACK_GAP: f32 = 4.0;
const ROUND: f32 = 999.0;

/// The words of a link to Settings (`.ink-link`).
const OPEN_SETTINGS: &str = "Open Settings";
const SEE_USAGE: &str = "See usage";

/// A notice's tone (`data-tone`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// A failure: the red pen.
    Error,
    /// A limit drawing near: ochre.
    Warn,
    /// A to-do: plain card stock.
    Note,
}

/// The strip, when there is something to say.
pub(super) fn strip(state: &State, theme: &Theme, space: BarSpace) -> Option<El> {
    let notices = notices(state, theme);
    if notices.is_empty() {
        return None;
    }

    let strip = col()
        .key("bar-notices")
        .w_full()
        .gap(STRIP_GAP)
        .px(space.gutter())
        .children(notices);
    Some(if space.phone {
        strip.pb(PHONE_STRIP_PADDING_BOTTOM)
    } else {
        strip.pt(STRIP_PADDING_TOP)
    })
}

/// Every notice due, in order: what failed, then what is left to set up or
/// the usage limit. Nothing but a failure while a take is under way.
fn notices(state: &State, theme: &Theme) -> Vec<El> {
    let Some(practice) = state.practice.as_ref() else {
        return Vec::new();
    };
    let under_way = !matches!(
        practice.phase,
        onspot_app::PracticePhase::Idle | onspot_app::PracticePhase::Error
    );
    let ready = state.llm_ready() && state.speech_data_ready();

    let mut notices = Vec::new();
    if let Some(error) = &practice.error {
        notices.push(take_failed(theme, &error.code, &error.message));
    }
    if let Some(error) = &state.notice {
        notices.push(write_failed(theme, &error.code));
    }
    if under_way {
        return notices;
    }
    if !ready {
        notices.push(setup_left(state, theme));
    } else if let Some(usage) = usage_limit(state, theme) {
        notices.push(usage);
    }
    notices
}

/// A take that failed: the message, a link to Settings, and a key that
/// clears it.
fn take_failed(theme: &Theme, code: &str, message: &str) -> El {
    let message = if message.is_empty() {
        error_copy(code).title
    } else {
        message
    };
    let words = col()
        .key("words")
        .grow(1.0)
        .min_w(0.0)
        .child(
            paragraph(theme, "message", message)
                .max_lines(ERROR_LINES)
                .selectable(true),
        )
        .child(ink_link(theme, "open-settings-link", "", "", OPEN_SETTINGS));

    frame(theme, "practice-error", Tone::Error)
        .role("alert")
        .child(tone_icon(theme, Tone::Error))
        .child(words)
        .child(dismiss_key(
            theme,
            "dismiss-error",
            "Dismiss error",
            |state: &mut State| state.practice_command(PRACTICE_CLEAR_ERROR),
        ))
}

/// A write that failed (a setting, a key, a session): what went wrong, in
/// the copy table's words, until it is dismissed (Escape dismisses it too).
fn write_failed(theme: &Theme, code: &str) -> El {
    let copy = error_copy(code);
    frame(theme, "notice", Tone::Error)
        .role("alert")
        .child(tone_icon(theme, Tone::Error))
        .child(
            paragraph(theme, "words", &format!("{} {}", copy.title, copy.detail))
                .grow(1.0)
                .min_w(0.0),
        )
        .child(dismiss_key(
            theme,
            "dismiss",
            "Dismiss",
            |state: &mut State| state.notice = None,
        ))
}

/// What is left to set up before a take. The bar's main action is the way
/// there, so the line carries no link of its own; the language data, which
/// can be fetched from here, offers its download and shows its progress.
fn setup_left(state: &State, theme: &Theme) -> El {
    let missing = setup::missing(state);
    let words = if setup::checking(state) {
        format!("Checking {} data…", setup::checked_language(state))
    } else {
        match missing.as_slice() {
            [] => String::from("Finish setup before you start speaking."),
            [only] => only.detail.clone(),
            _ => format!("Set up {} first.", setup::spoken_list(&missing)),
        }
    };

    let data = &state.language_data;
    let note = frame(theme, "setup-notice", Tone::Note)
        .role("status")
        .center_y();
    match data.status {
        LanguageDataStatus::Downloading => {
            note.child(download_progress(state, theme))
                .child(dismiss_key(
                    theme,
                    "cancel-language-data",
                    "Cancel language data download",
                    |state: &mut State| state.cancel_language_download(),
                ))
        }
        LanguageDataStatus::Missing
        | LanguageDataStatus::Cancelled
        | LanguageDataStatus::Failed
            if data.required.stt || data.required.voice =>
        {
            note.child(paragraph(theme, "words", &words).grow(1.0).min_w(0.0))
                .child(download_key(theme))
        }
        _ => note.child(paragraph(theme, "words", &words).grow(1.0).min_w(0.0)),
    }
}

/// Fetches the language data the current choices need.
fn download_key(theme: &Theme) -> El {
    let [vertical, horizontal] = NOTICE_KEY_PADDING;
    Key::new(KeyVariant::Key)
        .label("Download")
        .font(NOTICE_KEY_FONT)
        .padding(vertical, horizontal)
        .build(theme, |state: &mut State| state.download_language_data())
        .key("download-language-data")
}

/// The download under way: what, how far, and its track.
fn download_progress(state: &State, theme: &Theme) -> El {
    let palette = &theme.palette;
    let data = &state.language_data;
    let what = format!("Downloading {} data", setup::checked_language(state));
    let percent = data.progress.clamp(0.0, 100.0);

    let heading = row()
        .key("heading")
        .w_full()
        .center_y()
        .gap(NOTICE_GAP)
        .child(
            icon(&lucide::LOADER_2, SPINNER_SIZE)
                .key("spinner")
                .color(palette.muted_foreground)
                .looping(LoopSpec::rotation(SPINNER_PERIOD)),
        )
        .child(
            paragraph(theme, "what", &what)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        )
        .child(
            text(format!("{percent:.0}%"))
                .key("percent")
                .font(fonts::META)
                .color(palette.muted_foreground)
                .nowrap(),
        );

    let mut track = el()
        .key("track")
        .role("progressbar")
        .label("Language data download progress")
        .w_full()
        .h(TRACK_HEIGHT)
        .radius(ROUND)
        .fill(palette.well)
        .clip_rounded(ROUND)
        .child(
            el().key("range")
                .w_frac(percent / 100.0)
                .h_full()
                .radius(ROUND)
                .fill(palette.foreground),
        );
    for shadow in &theme.relief.inset_1 {
        track = track.box_shadow(*shadow);
    }

    col()
        .key("download")
        .grow(1.0)
        .min_w(0.0)
        .gap(TRACK_GAP)
        .child(heading)
        .child(track)
        .children((!data.label.is_empty()).then(|| {
            text(data.label.as_str())
                .key("status")
                .font(fonts::TEXT_XS)
                .color(palette.muted_foreground)
                .truncate()
        }))
}

/// The most serious usage problem, so a take does not fail on a spent limit.
fn usage_limit(state: &State, theme: &Theme) -> Option<El> {
    let warnings = state.usage_warnings();
    let warning = warnings.first()?;
    let tone = if warning.level == "error" {
        Tone::Error
    } else {
        Tone::Warn
    };
    let others = warnings.len() - 1;
    let aside = if others > 0 {
        format!(" (+{others} more)")
    } else {
        String::new()
    };

    let words = ink_link(theme, "words", &warning.message, &aside, SEE_USAGE)
        .grow(1.0)
        .min_w(0.0);
    Some(
        frame(theme, "usage-notice", tone)
            .role("status")
            .child(tone_icon(theme, tone))
            .child(words),
    )
}

/// A notice's card (`.bar-notice`): tinted for a problem, plain for a to-do.
fn frame(theme: &Theme, key: &str, tone: Tone) -> El {
    let palette = &theme.palette;
    let (edge, wash) = match tone_ink(theme, tone) {
        Some(ink) => (
            mix(Color::TRANSPARENT, ink, EDGE_SHARE),
            mix(palette.card, ink, WASH_SHARE),
        ),
        None => (palette.sheet_line, palette.card),
    };
    let [padding_y, padding_x] = NOTICE_PADDING;

    row()
        .key(key)
        .w_full()
        .items_start()
        .gap(NOTICE_GAP)
        .py(padding_y)
        .px(padding_x)
        .radius(radius::SHEET)
        .fill(wash)
        .border(1.0, edge)
}

/// The tone's ink; a to-do has none of its own.
fn tone_ink(theme: &Theme, tone: Tone) -> Option<Color> {
    let palette = &theme.palette;
    match tone {
        Tone::Error => Some(palette.error),
        Tone::Warn => Some(palette.warn),
        Tone::Note => None,
    }
}

/// The warning triangle in the notice's tone (muted on a to-do).
fn tone_icon(theme: &Theme, tone: Tone) -> El {
    let ink = tone_ink(theme, tone).unwrap_or(theme.palette.muted_foreground);
    icon(&lucide::ALERT_TRIANGLE, NOTICE_ICON_SIZE)
        .key("notice-icon")
        .color(ink)
        .mt(NOTICE_ICON_DROP)
        .a11y_hidden()
}

/// A notice's words.
fn paragraph(theme: &Theme, key: &str, words: &str) -> El {
    text(words)
        .key(key)
        .font(NOTICE_TEXT)
        .color(theme.palette.foreground)
        .wrap()
}

/// `lead`, a muted `aside` (" (+2 more)"), then a link to Settings reading
/// `label` (`.ink-link`: the page's ink, a muted underline that takes the
/// ink under the pointer).
fn ink_link(theme: &Theme, key: &str, lead: &str, aside: &str, label: &str) -> El {
    let palette = &theme.palette;
    let before_link = format!("{lead}{aside}");
    let words = if before_link.is_empty() {
        label.to_owned()
    } else {
        format!("{before_link} {label}")
    };
    let link_start = words.len() - label.len();

    let mut spans = vec![Span::new(link_start, words.len()).underline(palette.muted_foreground)];
    if !aside.is_empty() {
        spans.push(Span::new(lead.len(), before_link.len()).color(palette.muted_foreground));
    }

    paragraph(theme, key, &words)
        .decorations(spans)
        .link(
            Link::new(link_start..words.len(), "settings")
                .hover(LinkPaint::new().underline(palette.foreground)),
        )
        .on_link(|state: &mut State, _: &str, _: &mut Tx| state.show(Screen::Settings))
}

/// The × at a notice's end (`.icon-button`).
fn dismiss_key(theme: &Theme, key: &str, name: &str, dismiss: impl Fn(&mut State) + 'static) -> El {
    Key::new(KeyVariant::Text)
        .icon(&lucide::X)
        .size(ICON_KEY, ICON_KEY)
        .padding(0.0, 0.0)
        .touch_target()
        .ink(theme.palette.muted_foreground)
        .accessible_name(name)
        .help(name)
        .build(theme, dismiss)
        .key(key)
}
