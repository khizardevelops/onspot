// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pieces every screen is built from: a page on the desk, sheets of card
//! stock, setting rows, badges and empty states.

use rune::{Align, Color, El, ScrollSpec, Span, TextStyle, col, el, row, text};

use crate::theme::{Theme, radius, space};

/// The widest a page's column grows, in points (the Svelte driver's 760 px).
const PAGE_MAX_WIDTH: f32 = 760.0;

/// A setting row's least height, in points.
const ROW_MIN_HEIGHT: f32 = 48.0;

/// The page title's type.
fn title_style() -> TextStyle {
    TextStyle::new(26.0, 600.0).lh(32.0)
}

/// A section heading's type.
fn heading_style() -> TextStyle {
    TextStyle::new(15.0, 600.0).lh(20.0)
}

/// A screen: its title over a scrolling column, centred to a readable width.
pub fn page(theme: &Theme, key: &str, title: &str, body: impl IntoIterator<Item = El>) -> El {
    let column = col()
        .key("column")
        .w_full()
        .max_w(PAGE_MAX_WIDTH)
        .self_center()
        .gap(space::SECTION)
        .child(
            text(title)
                .key("title")
                .font(title_style())
                .color(theme.desk.ink)
                .role("heading"),
        )
        .children(body);

    col()
        .key(key)
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .scroll(ScrollSpec::default())
        .px(space::GUTTER)
        .pt(space::GUTTER)
        .pb(space::SECTION * 2.0)
        .child(column)
}

/// A titled sheet of rows, with an optional line of introduction.
pub fn section(theme: &Theme, key: &str, title: &str, intro: Option<&str>, rows: Vec<El>) -> El {
    let count = rows.len();
    let mut sheet_body = col().key("rows");
    for (index, row) in rows.into_iter().enumerate() {
        sheet_body = sheet_body.child(row);
        if index + 1 < count {
            sheet_body = sheet_body.child(rule(theme, index));
        }
    }

    col()
        .key(key)
        .gap(10.0)
        .child(
            text(title)
                .key("heading")
                .font(heading_style())
                .color(theme.desk.ink)
                .role("heading"),
        )
        .children(intro.map(|intro| caption(theme, "intro", intro)))
        .child(sheet(theme, "sheet").child(sheet_body))
}

/// A sheet of card stock resting on the desk.
pub fn sheet(theme: &Theme, key: &str) -> El {
    theme
        .desk
        .sheet_relief
        .iter()
        .fold(col(), |sheet, shadow| sheet.box_shadow(*shadow))
        .key(key)
        .w_full()
        .px(space::SHEET_PADDING)
        .py(4.0)
        .fill(theme.desk.sheet)
        .radius(radius::SHEET)
        .border(1.0, theme.desk.sheet_line)
}

/// A setting: its label (and hint) on the left, its control on the right.
pub fn setting_row(theme: &Theme, key: &str, label: &str, hint: Option<&str>, control: El) -> El {
    let words = col()
        .key("words")
        .grow(1.0)
        .min_w(0.0)
        .gap(space::HINT)
        .child(
            text(label)
                .key("label")
                .font(theme.kit.ty.ui_medium)
                .color(theme.desk.ink),
        )
        .children(hint.map(|hint| caption(theme, "hint", hint)));

    row()
        .key(key)
        .w_full()
        .min_h(ROW_MIN_HEIGHT)
        .py(10.0)
        .gap(16.0)
        .center_y()
        .child(words)
        .child(control)
}

/// Small secondary text that wraps to its column: a hint, a date, an introduction.
///
/// Rune text is one line unless it wraps, and wraps at its own width, so every
/// wrapping part fills its column; a short figure beside a control uses [`value`].
pub fn caption(theme: &Theme, key: &str, words: &str) -> El {
    text(words)
        .key(key)
        .w_full()
        .wrap()
        .font(theme.kit.ty.caption())
        .color(theme.desk.muted)
}

/// Body copy that wraps to its column.
pub fn body(theme: &Theme, key: &str, words: &str) -> El {
    text(words)
        .key(key)
        .w_full()
        .wrap()
        .font(theme.kit.ty.body)
        .color(theme.desk.ink)
}

/// A short figure that sits beside a label at its own width: a version, a URL.
pub fn value(theme: &Theme, key: &str, words: &str) -> El {
    text(words)
        .key(key)
        .font(theme.kit.ty.caption())
        .color(theme.desk.muted)
        .selectable(true)
}

/// How much smaller the struck-through words are than the fix (`0.88em`).
const SAID_SCALE: f32 = 0.88;

/// A correction as the red pen writes it: what was said struck through,
/// small and quiet, then the fix in bold on a green wash (the attempt card's
/// look in `Transcript.svelte`). A deletion is only struck words; an
/// insertion only the fix.
pub fn red_pen(theme: &Theme, key: &str, said: &str, fix: &str, style: TextStyle) -> El {
    let (said, fix) = (said.trim(), fix.trim());
    let gap = if said.is_empty() || fix.is_empty() {
        ""
    } else {
        " "
    };
    let words = format!("{said}{gap}{fix}");
    let fix_start = said.len() + gap.len();
    let desk = &theme.desk;

    let said_ink = desk.error.mix(desk.muted, 0.2);
    let said_span = Span::new(0, said.len())
        .size(style.size * SAID_SCALE)
        .color(said_ink);
    let fix_span = Span {
        bg: Some(desk.good_soft),
        underline: Some(desk.good),
        ..Span::new(fix_start, words.len())
            .weight(600.0)
            .color(desk.ink)
    };

    text(words.as_str())
        .key(key)
        .w_full()
        .wrap()
        .max_lines(2)
        .font(style)
        .spans(vec![said_span, fix_span])
        .strike(0, said.len(), Some(desk.error))
}

/// An explanation as its markup asks: what was said wrongly struck through on
/// a red wash, the right form in bold on a green one, key words in bold on
/// teal (`ExplanationText.svelte`). A legacy `<ask>` question is left out.
pub fn explanation(theme: &Theme, key: &str, markup: &str) -> El {
    use onspot_adapter_llm_openai::explanation::{Highlight, separate_follow_up};

    let (parts, _asked) = separate_follow_up(markup);
    let desk = &theme.desk;
    let mut words = String::new();
    let mut spans = Vec::new();
    let mut strikes = Vec::new();
    for part in parts
        .iter()
        .filter(|part| part.highlight != Some(Highlight::Ask))
    {
        let start = words.len();
        words.push_str(&part.text);
        let end = words.len();
        match part.highlight {
            Some(Highlight::Wrong) => {
                spans.push(Span {
                    bg: Some(desk.error_soft),
                    ..Span::new(start, end).color(desk.ink)
                });
                strikes.push((start, end, Some(desk.error)));
            }
            Some(Highlight::Right) => {
                spans.push(Span {
                    bg: Some(desk.good_soft),
                    ..Span::new(start, end).weight(600.0).color(desk.ink)
                });
            }
            Some(Highlight::Key) => {
                spans.push(Span {
                    bg: Some(desk.brand_soft),
                    ..Span::new(start, end).weight(600.0).color(desk.ink)
                });
            }
            Some(Highlight::Ask) | None => {}
        }
    }
    text(words.trim().to_owned())
        .key(key)
        .w_full()
        .wrap()
        .font(theme.kit.ty.body)
        .color(desk.ink)
        .spans(spans)
        .strikes(strikes)
}

/// The tone of a badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Good,
    Warn,
    Neutral,
}

/// A small status pill: "Offline complete", a session's mode.
pub fn badge(theme: &Theme, key: &str, words: &str, tone: Tone) -> El {
    let (ink, wash) = tone_colours(theme, tone);
    row()
        .key(key)
        .px(8.0)
        .py(2.0)
        .radius(radius::TAG)
        .fill(wash)
        .role("status")
        .child(
            text(words)
                .key("words")
                .font(theme.kit.ty.small_medium)
                .color(ink),
        )
}

fn tone_colours(theme: &Theme, tone: Tone) -> (Color, Color) {
    let desk = &theme.desk;
    match tone {
        Tone::Good => (desk.good, desk.good_soft),
        Tone::Warn => (desk.warn, desk.warn_soft),
        Tone::Neutral => (desk.muted, desk.brand_soft),
    }
}

/// What a list shows when it has nothing in it.
pub fn empty_state(theme: &Theme, key: &str, title: &str, detail: &str) -> El {
    sheet(theme, key)
        .py(28.0)
        .gap(6.0)
        .items_center()
        .child(
            text(title)
                .key("title")
                .font(heading_style())
                .color(theme.desk.ink),
        )
        .child(caption(theme, "detail", detail).align(Align::Center))
}

/// A hairline between the rows of a sheet.
fn rule(theme: &Theme, index: usize) -> El {
    el().key(format!("rule-{index}"))
        .w_full()
        .h(1.0)
        .fill(theme.desk.sheet_line)
        .a11y_hidden()
}
