// SPDX-License-Identifier: AGPL-3.0-or-later

//! One spoken section of an attempt card (AttemptTrack.svelte): a play key
//! and a printed label above the text it reads, and a fold key that turns
//! the text through hidden, part (a window of a few lines the text scrolls
//! in) and full. Part is offered only when the text is clearly taller than
//! that window, so a short text just opens and closes.

use std::rc::Rc;

use rune::{El, Icon, ScrollFade, ScrollSpec, TextCase, col, row, text};

use super::CardView;
use super::memory::{Extent, Section};
use crate::app::State;
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::{fonts, lucide};

/// The partial view is offered only when the text is at least this much
/// taller than it (`PART_WORTH_RATIO`): a window for a line or two helps nobody.
const PART_WORTH_RATIO: f32 = 1.4;

/// The play and fold keys: 28 by 28 (`.track-play`, `.track-fold`).
const TRACK_KEY_SIZE: f32 = 28.0;

/// `size={15}` on the play key's speaker, `size={16}` on the fold chevrons.
const PLAY_ICON_SIZE: f32 = 15.0;
const FOLD_ICON_SIZE: f32 = 16.0;

/// The heading row: `min-h-7`, `gap-x-1.5 gap-y-0.5`.
const HEADING_MIN_HEIGHT: f32 = 28.0;
const HEADING_GAP_X: f32 = 6.0;
const HEADING_GAP_Y: f32 = 2.0;

/// `gap-1` between the actions and the fold key.
const ACTIONS_GAP: f32 = 4.0;

/// `mt-0.5` between the heading and the text.
const BODY_TOP: f32 = 2.0;

/// The partial window's fades where text is out of sight above and below it
/// (`--fade-above: 1.5rem`, `--fade-below: 2.75rem`), shown from the first
/// few points scrolled (`SCROLL_EDGE_PX`).
const FADE_ABOVE: f32 = 24.0;
const FADE_BELOW: f32 = 44.0;
const SCROLL_EDGE: f32 = 4.0;

/// Whether a folding section may show part of its text: only when the text
/// is clearly taller than the window.
pub fn can_show_part(content_height: f32, peek_height: f32) -> bool {
    content_height > peek_height * PART_WORTH_RATIO
}

/// How far a section is open: the learner's choice, else its default; part
/// only while it is offered.
pub fn extent(chosen: Option<Extent>, default: Extent, can_show_part: bool) -> Extent {
    let wanted = chosen.unwrap_or(default);
    if wanted == Extent::Part && !can_show_part {
        Extent::Full
    } else {
        wanted
    }
}

/// What the fold key does next: hidden → part (when offered) → full → hidden.
pub fn next_extent(extent: Extent, can_show_part: bool) -> Extent {
    match extent {
        Extent::Hidden if can_show_part => Extent::Part,
        Extent::Hidden | Extent::Part => Extent::Full,
        Extent::Full => Extent::Hidden,
    }
}

/// The fold key says what it does next; the text itself shows where it is.
#[derive(Clone, Copy)]
pub struct FoldAction {
    pub icon: &'static Icon,
    /// The tooltip.
    pub tooltip: &'static str,
    /// The accessible name, before the section's audio name.
    pub verb: &'static str,
}

/// The fold key for a section at `extent` (`FOLD_ACTIONS` in AttemptTrack.svelte).
pub fn fold_action(extent: Extent, next: Extent) -> FoldAction {
    let opens_fully = extent == Extent::Hidden && next == Extent::Full;
    if opens_fully {
        return FoldAction {
            icon: &lucide::CHEVRON_DOWN,
            tooltip: "Show",
            verb: "Show",
        };
    }
    match next {
        Extent::Part => FoldAction {
            icon: &lucide::CHEVRON_DOWN,
            tooltip: "Show part",
            verb: "Show part of",
        },
        Extent::Full => FoldAction {
            icon: &lucide::CHEVRONS_DOWN,
            tooltip: "Show all",
            verb: "Show all of",
        },
        Extent::Hidden => FoldAction {
            icon: &lucide::CHEVRON_UP,
            tooltip: "Hide",
            verb: "Hide",
        },
    }
}

/// One section to draw.
pub struct Track {
    pub section: Section,
    /// The printed label, e.g. "You said" (drawn in capitals).
    pub label: &'static str,
    /// What the play key plays, for its name, e.g. "what you said".
    pub audio_name: &'static str,
    /// Why there is no audio right now; the key stays pressable and dims.
    pub unavailable_reason: Option<String>,
    /// Plays the section aloud.
    pub play: Rc<dyn Fn(&mut State)>,
    /// The partial window's height: a few lines of the section's text.
    pub peek_height: f32,
    /// How the section starts.
    pub default_extent: Extent,
    /// A status beside the label (the "Correct" pill).
    pub badge: Option<El>,
    /// Controls before the fold key ("Hide changes", "Whole text").
    pub actions: Vec<El>,
    /// The section's text.
    pub body: El,
}

/// The section: its heading, and its text as far as it is open.
pub fn view(card: &CardView, track: Track) -> El {
    let Track {
        section,
        label,
        audio_name,
        unavailable_reason,
        play,
        peek_height,
        default_extent,
        badge,
        actions,
        body,
    } = track;

    let content_height = card.ui.content_height(section);
    let can_show_part = can_show_part(content_height, peek_height);
    let extent = extent(
        card.ui.chosen_extent(section),
        default_extent,
        can_show_part,
    );
    let next = next_extent(extent, can_show_part);

    let play = play_key(card, section, audio_name, unavailable_reason, play);
    let fold = fold_key(card, section, audio_name, extent, next);
    let heading = heading(card, label, play, badge, actions, fold);
    let text = match extent {
        Extent::Hidden => None,
        Extent::Part => Some(part_window(card, section, peek_height, body)),
        Extent::Full => Some(measured(card, section, body).mt(BODY_TOP)),
    };

    col()
        .key(format!("track-{}", section.key()))
        .w_full()
        .min_w(0.0)
        .child(heading)
        .children(text)
}

/// The heading: play key, label and badge, then the actions and fold key at
/// the end. At phone width the actions move under it rather than folding the
/// label ("DID YOU MEAN TO / SAY?").
fn heading(
    card: &CardView,
    label: &str,
    play: El,
    badge: Option<El>,
    actions: Vec<El>,
    fold: El,
) -> El {
    let label = text(label)
        .key("label")
        .font(fonts::EYEBROW)
        .text_case(TextCase::Uppercase)
        .color(card.theme.palette.faint)
        .nowrap();

    // Grows into the rest of the line and keeps its keys at the end of it,
    // on the label's line or, wrapped, on its own (`ml-auto`).
    let end = row()
        .key("actions")
        .grow(1.0)
        .justify_end()
        .center_y()
        .gap(ACTIONS_GAP)
        .children(actions)
        .child(fold);

    row()
        .key("heading")
        .w_full()
        .min_h(HEADING_MIN_HEIGHT)
        .flex_wrap()
        .center_y()
        .gaps(HEADING_GAP_Y, HEADING_GAP_X)
        .child(play)
        .child(label)
        .children(badge)
        .child(end)
}

/// The play key: a speaker in the heading's ink, dimmed while the audio is
/// unavailable (a press still explains why).
fn play_key(
    card: &CardView,
    section: Section,
    audio_name: &str,
    unavailable_reason: Option<String>,
    play: Rc<dyn Fn(&mut State)>,
) -> El {
    let palette = &card.theme.palette;
    let (ink, name, tooltip) = match unavailable_reason {
        Some(reason) => (
            palette.muted_foreground,
            format!("Play {audio_name} (unavailable: {reason})"),
            reason,
        ),
        None => (
            palette.foreground,
            format!("Play {audio_name}"),
            format!("Play {audio_name}"),
        ),
    };

    Key::new(KeyVariant::Text)
        .icon(&lucide::VOLUME_2)
        .icon_size(PLAY_ICON_SIZE)
        .size(TRACK_KEY_SIZE, TRACK_KEY_SIZE)
        .radius(TRACK_KEY_SIZE / 2.0)
        .ink(ink)
        .accessible_name(name)
        .help(tooltip)
        .build::<State>(card.theme, move |state| play(state))
        .key(format!("hear-{}", section.key()))
}

/// The fold key: what it does next, from the extent shown now.
fn fold_key(
    card: &CardView,
    section: Section,
    audio_name: &str,
    extent: Extent,
    next: Extent,
) -> El {
    let action = fold_action(extent, next);
    let attempt_id = card.attempt_id().to_owned();
    Key::new(KeyVariant::Text)
        .icon(action.icon)
        .icon_size(FOLD_ICON_SIZE)
        .size(TRACK_KEY_SIZE, TRACK_KEY_SIZE)
        .radius(TRACK_KEY_SIZE / 2.0)
        .ink(card.theme.palette.foreground)
        .accessible_name(format!("{} {audio_name}", action.verb))
        .help(action.tooltip)
        .build::<State>(card.theme, move |state| {
            state
                .session
                .cards
                .card_mut(&attempt_id)
                .set_extent(section, next);
        })
        .key("fold")
}

/// The section's text, its height recorded as it lays out (`contentHeight`).
fn measured(card: &CardView, section: Section, body: El) -> El {
    let attempt_id = card.attempt_id().to_owned();
    col()
        .key("content")
        .w_full()
        .min_w(0.0)
        .on_layout_tx(move |state: &mut State, [_, _, _, height], tx| {
            let card = state.session.cards.card_mut(&attempt_id);
            if !card.record_content_height(section, height) {
                tx.live_only();
            }
        })
        .child(body)
}

/// Partly open: a window of a few lines the text scrolls in. Its edges fade
/// where more text is out of sight, as a page does under a fold, and stay
/// sharp at the start and end of the text.
fn part_window(card: &CardView, section: Section, peek_height: f32, body: El) -> El {
    let fade = ScrollFade::strength(FADE_ABOVE)
        .linear()
        .full_at(SCROLL_EDGE)
        .with_end(
            ScrollFade::strength(FADE_BELOW)
                .linear()
                .full_at(SCROLL_EDGE),
        );
    col()
        .key("window")
        .w_full()
        .mt(BODY_TOP)
        .h(peek_height)
        .scroll(ScrollSpec::default())
        .scroll_fade(fade)
        .child(measured(card, section, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_opens_in_part_and_cycles_through_full_and_hidden() {
        let offered = can_show_part(300.0, 144.0);
        assert!(offered);
        let start = extent(None, Extent::Part, offered);
        assert_eq!(start, Extent::Part);
        assert_eq!(next_extent(start, offered), Extent::Full);
        assert_eq!(next_extent(Extent::Full, offered), Extent::Hidden);
        assert_eq!(next_extent(Extent::Hidden, offered), Extent::Part);
        assert_eq!(fold_action(Extent::Part, Extent::Full).tooltip, "Show all");
    }

    #[test]
    fn a_short_text_just_opens_and_closes() {
        let offered = can_show_part(150.0, 144.0);
        assert!(!offered);
        assert_eq!(extent(None, Extent::Part, offered), Extent::Full);
        assert_eq!(next_extent(Extent::Hidden, offered), Extent::Full);
        assert_eq!(fold_action(Extent::Hidden, Extent::Full).tooltip, "Show");
    }
}
