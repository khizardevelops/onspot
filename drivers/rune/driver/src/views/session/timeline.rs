// SPDX-License-Identifier: AGPL-3.0-or-later

//! The paper timeline beside the attempt stack (PaperTimeline.svelte, placed
//! as AttemptStream.svelte places it): a strip of aged paper taped to the
//! stage's right edge, a mini-map of the session, newest take first.
//! Collapsed, it shows a pencil tick per take and a red ink dot where the
//! stack is. Hovered (or tapped open), it lifts off the screen and slides
//! out with each take's number and what was said; choosing a take brings
//! its card to the top of the stack.
//!
//! Phones have no strip: a button in the bar opens the paper ([`toggle`]),
//! rising from just above the bar.

use std::f32::consts::PI;

use onspot_app::practice::AttemptView;
use rune::{Color, Curve, Easing, El, Live, Shape, TextStyle, canvas_with, col, el, row, text};

use crate::app::State;
use crate::desk::fonts;
use crate::desk::palette::{c, rgba};
use crate::desk::relief::{drop, inset};
use crate::theme::Theme;

/// The stage's middle 60%, `--timeline-margin` (`min(14px, var(--page-gutter))`) from its right edge.
const REGION_TOP_SHARE: f32 = 0.2;
const REGION_SHARE: f32 = 0.6;
const EDGE_MARGIN: f32 = 14.0;
/// Phones: from 20% down to 8px above the bar, the paper at the bottom.
const PHONE_BOTTOM: f32 = 8.0;

/// `--collapsed-width`, and `--expanded-width: min(300px, calc(100cqw - 48px))`
/// (the stage is never narrower than 348px, so 300).
const COLLAPSED_WIDTH: f32 = 36.0;
const EXPANDED_WIDTH: f32 = 300.0;
/// `.timeline-paper`: 1px edge on three sides, `padding: 16px 0` (open
/// `16px 12px 16px 0`), corners `4px 0 0 4px`.
const BORDER: f32 = 1.0;
const PADDING_Y: f32 = 16.0;
const OPEN_PADDING_RIGHT: f32 = 12.0;
const PAPER_CORNERS: [f32; 4] = [4.0, 0.0, 0.0, 4.0];
/// The red margin line, 2px at `--margin-line-at` in the paper's padding box.
const MARGIN_LINE_AT: f32 = 32.0;
const MARGIN_LINE_WIDTH: f32 = 2.0;

/// `.timeline-item`: 32 tall, 4 apart, 10 clear on the right.
const ITEM_HEIGHT: f32 = 32.0;
const ITEM_GAP: f32 = 4.0;
const ITEM_STEP: f32 = ITEM_HEIGHT + ITEM_GAP;
const ITEM_PADDING_RIGHT: f32 = 10.0;
/// `.tick-mark`: 12 x 2 at `--tick-inset`; the current take's 20 x 3 in red ink.
const TICK_INSET: f32 = 12.0;
const TICK_SIZE: [f32; 2] = [12.0, 2.0];
const ACTIVE_TICK_SIZE: [f32; 2] = [20.0, 3.0];
const TICK_RADIUS: f32 = 2.0;
/// `.timeline-number` 10 after the tick, `.timeline-text` 8 after the number.
const NUMBER_GAP: f32 = 10.0;
const TEXT_GAP: f32 = 8.0;
/// Closed, they wait this far left, invisible.
const NUMBER_HIDDEN_SHIFT: f32 = 5.0;
const TEXT_HIDDEN_SHIFT: f32 = 10.0;
/// Courier Prime 13 bold, tabular; Caveat 18 (the app's one hand), on the body's 1.5 line.
const NUMBER: TextStyle = TextStyle::new(13.0, 700.0)
    .family(fonts::TYPEWRITER)
    .lh(19.5)
    .features("'tnum' 1");
const TAKE_TEXT: TextStyle = TextStyle::new(18.0, 400.0)
    .family(fonts::HANDWRITING)
    .lh(27.0);
const ACTIVE_TAKE_TEXT: TextStyle = TextStyle::new(18.0, 700.0)
    .family(fonts::HANDWRITING)
    .lh(27.0);

/// `.ink-playhead`: an 8px dot of red ink, `--playhead-inset` from the left.
const PLAYHEAD_SIZE: f32 = 8.0;
const PLAYHEAD_INSET: f32 = 10.0;

/// The masking tape holding the paper to the screen's edge: 40 x 20, 10px
/// down, pushed 10px past the paper's right edge and turned 2 degrees.
const TAPE_SIZE: [f32; 2] = [40.0, 20.0];
const TAPE_TOP: f32 = 10.0;
const TAPE_OVERHANG: f32 = 10.0;
const TAPE_LEAN_DEGREES: f32 = 2.0;

/// Open, the paper lifts off the screen: `scale(1.03) translateX(-12px)`.
const LIFT_SCALE: f32 = 1.03;
const LIFT_SHIFT: f32 = 12.0;
/// `--slide-duration` on `--settle`; the ink and labels on `--ink-duration` (`ease`).
const SLIDE: Curve = Curve::tween(0.22, Easing::cubic(0.16, 1.0, 0.3, 1.0));
const INK: Curve = Curve::tween(0.16, Easing::cubic(0.25, 0.1, 0.25, 1.0));

/// The torn left edge (`clip-path`), as (share of the width, share of the
/// height) from the bottom-left corner up to the top-left one.
const TORN_EDGE: [(f32, f32); 32] = [
    (0.0, 0.98),
    (0.01, 0.96),
    (0.0, 0.94),
    (0.02, 0.91),
    (0.0, 0.88),
    (0.01, 0.85),
    (0.0, 0.82),
    (0.02, 0.79),
    (0.0, 0.76),
    (0.01, 0.73),
    (0.0, 0.70),
    (0.02, 0.67),
    (0.0, 0.64),
    (0.01, 0.61),
    (0.0, 0.58),
    (0.02, 0.55),
    (0.0, 0.52),
    (0.01, 0.49),
    (0.0, 0.46),
    (0.02, 0.43),
    (0.0, 0.40),
    (0.01, 0.37),
    (0.0, 0.34),
    (0.02, 0.31),
    (0.0, 0.28),
    (0.01, 0.25),
    (0.0, 0.22),
    (0.02, 0.19),
    (0.0, 0.16),
    (0.01, 0.13),
    (0.0, 0.10),
    (0.02, 0.07),
];
/// Where the torn edge's last tooth meets the top-left corner (`0% 4%`, `0% 2%`).
const TORN_TOP: [(f32, f32); 2] = [(0.0, 0.04), (0.0, 0.02)];

/// What the timeline remembers between frames.
#[derive(Default, Debug)]
pub struct TimelineUi {
    /// Slid out by a tap or the phone bar's button (`open`).
    open: bool,
    /// The pointer is over the paper: it slides out without being opened.
    hovered: bool,
}

fn ui(state: &State) -> &TimelineUi {
    &state.session.timeline
}

fn ui_mut(state: &mut State) -> &mut TimelineUi {
    &mut state.session.timeline
}

/// Where the ink dot sits over `count` takes at stack `position`
/// (`rowOf(position)`): between two ticks while the stack is between two
/// cards. The stack sets it every frame of a scroll, so the dot follows it.
pub fn playhead_offset(count: usize, position: f32) -> [f32; 2] {
    let row_of_position = (count as f32 - 1.0 - position).max(0.0);
    [
        0.0,
        row_of_position * ITEM_STEP + ITEM_HEIGHT / 2.0 - PLAYHEAD_SIZE / 2.0,
    ]
}

/// Whether the paper is opened (for the phone bar's button, `aria-expanded`).
pub fn is_open(state: &State) -> bool {
    ui(state).open
}

/// Opens or closes the paper: the phone bar's button (`data-timeline-toggle`).
pub fn toggle(state: &mut State) {
    let ui = ui_mut(state);
    ui.open = !ui.open;
}

/// The stack's place, live as it scrolls: its position in cards (2.5 is
/// halfway from the third card to the fourth) and the ink dot's offset
/// there ([`playhead_offset`]).
pub struct StackPlace<'a> {
    pub position: &'a Live<f32>,
    pub playhead: &'a Live<[f32; 2]>,
}

/// The timeline over the attempt stage's right edge, as a desktop or tablet shows it.
pub fn view(state: &State, theme: &Theme, place: StackPlace) -> El {
    timeline(state, theme, place, Window::Wide)
}

/// The timeline on a phone: no strip, only the paper the bar's button opens.
pub fn view_on_phone(state: &State, theme: &Theme, place: StackPlace) -> El {
    timeline(state, theme, place, Window::Phone)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Window {
    Wide,
    Phone,
}

/// The paper's inks for one appearance.
struct Inks {
    paper: Color,
    edge: Color,
    /// `--paper-stain`, as an rgb triple taking several alphas.
    stain: [u8; 3],
    highlight: Color,
    margin: Color,
    tick: Color,
    number: Color,
    pencil: Color,
    accent: Color,
    tape: Color,
}

impl Inks {
    fn new(theme: &Theme) -> Self {
        if theme.is_dark() {
            Self {
                paper: c("#2b261f"),
                edge: c("#4a3f30"),
                stain: [10, 6, 2],
                highlight: rgba(255, 240, 215, 0.06),
                margin: rgba(224, 103, 90, 0.35),
                tick: c("#6d6656"),
                number: c("#a39882"),
                pencil: c("#d8cfbd"),
                accent: c("#e0675a"),
                tape: rgba(200, 185, 150, 0.28),
            }
        } else {
            Self {
                paper: c("#f4ebd9"),
                edge: c("#d4c5a9"),
                stain: [139, 90, 43],
                highlight: rgba(255, 255, 255, 0.4),
                margin: rgba(192, 57, 43, 0.4),
                tick: c("#a0a090"),
                number: c("#8c8273"),
                pencil: c("#4a4a4a"),
                accent: c("#c0392b"),
                tape: rgba(230, 220, 190, 0.65),
            }
        }
    }

    fn stain(&self, alpha: f32) -> Color {
        let [r, g, b] = self.stain;
        rgba(r, g, b, alpha)
    }
}

/// One take on the timeline (`TimelineEntry`).
struct Entry<'a> {
    /// Its place in the stack, oldest first.
    index: usize,
    /// What the learner said.
    said: &'a str,
}

fn timeline(state: &State, theme: &Theme, place: StackPlace, window: Window) -> El {
    let frame = col().key("timeline");
    let Some(practice) = &state.practice else {
        return frame;
    };
    let ui = ui(state);
    if practice.attempts.is_empty() || (window == Window::Phone && !ui.open) {
        return frame;
    }

    let slid_out = ui.open || ui.hovered;
    let entries = entries(&practice.attempts);
    let sheet = sheet(theme, &entries, &place, slid_out);

    // The stage's middle 60% (on a phone, down to just above the bar), the
    // paper against its right edge, a margin from it.
    let region = match window {
        Window::Wide => col()
            .key("timeline-region")
            .w_full()
            .h_frac(REGION_SHARE)
            .justify_center(),
        Window::Phone => col()
            .key("timeline-region")
            .w_full()
            .grow(1.0)
            .pb(PHONE_BOTTOM)
            .justify_end(),
    };
    let region = region.min_h(0.0).items_end().pr(EDGE_MARGIN).child(sheet);

    let mut frame = frame
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .child(el().key("above-timeline").w_full().h_frac(REGION_TOP_SHARE));
    // Opened by a tap or the bar: a tap anywhere else closes it.
    if ui.open {
        frame = frame.child(
            el().key("timeline-catcher")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .on_press(|state: &mut State| ui_mut(state).open = false),
        );
    }
    frame.child(region)
}

/// The session's takes, oldest first.
fn entries(attempts: &[AttemptView]) -> Vec<Entry<'_>> {
    attempts
        .iter()
        .enumerate()
        .map(|(index, take)| Entry {
            index,
            said: &take.attempt.transcript,
        })
        .collect()
}

/// The hover area, which never moves (if it slid away from the pointer
/// the hover would end, and the paper would slide back under the pointer
/// and hover again), and the lift inside it that does.
fn sheet(theme: &Theme, entries: &[Entry], place: &StackPlace, slid_out: bool) -> El {
    let inks = Inks::new(theme);
    let width = if slid_out {
        EXPANDED_WIDTH
    } else {
        COLLAPSED_WIDTH
    };
    let height = paper_height(entries.len());

    let paper = paper(&inks, entries, place, slid_out, [width, height]);
    let lift = col()
        .key("timeline-lift")
        .w(width)
        .min_h(0.0)
        .frame_motion(SLIDE)
        .scale(if slid_out { LIFT_SCALE } else { 1.0 })
        .scale_motion(SLIDE)
        .offset(if slid_out { -LIFT_SHIFT } else { 0.0 }, 0.0)
        .offset_motion(SLIDE)
        .child(lift_shadow(
            "shadow-resting",
            drop_shadow_filter(-15.0, 15.0, 20.0, rgba(0, 0, 0, 0.18)),
            !slid_out,
        ))
        .child(lift_shadow(
            "shadow-lifted",
            drop_shadow_filter(-25.0, 25.0, 30.0, rgba(0, 0, 0, 0.3)),
            slid_out,
        ))
        .child(paper)
        .child(tape(&inks));

    col()
        .key("timeline-sheet")
        .min_h(0.0)
        .role("navigation")
        .label("Takes in this session")
        .on_hover_change(|state: &mut State, hovered, _| ui_mut(state).hovered = hovered)
        .on_escape(|state: &mut State, _| ui_mut(state).open = false)
        .child(lift)
}

/// The paper's natural height: its takes, padding and edges.
fn paper_height(count: usize) -> f32 {
    let takes = count as f32 * ITEM_STEP - ITEM_GAP;
    takes + 2.0 * PADDING_Y + 2.0 * BORDER
}

/// CSS `filter: drop-shadow(x y blur color)` as a box shadow. The filter's
/// blur length is the Gaussian's standard deviation, where a box shadow's
/// blur is twice it, so the same length casts a softer shadow.
fn drop_shadow_filter(x: f32, y: f32, blur: f32, color: Color) -> rune::Shadow {
    const BOX_SHADOW_BLUR_PER_DEVIATION: f32 = 2.0;
    drop(x, y, blur * BOX_SHADOW_BLUR_PER_DEVIATION, 0.0, color)
}

/// The lift's shadow (`filter: drop-shadow(…)`), resting or lifted: the
/// two cross-fade as the paper slides.
fn lift_shadow(key: &'static str, shadow: rune::Shadow, showing: bool) -> El {
    el().key(key)
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(PAPER_CORNERS)
        .box_shadow(shadow)
        .opacity(if showing { 1.0 } else { 0.0 })
        .opacity_motion(SLIDE)
}

/// The aged paper with the takes on it. It scrolls when a long session
/// outgrows the stage, once it is slid out.
fn paper(inks: &Inks, entries: &[Entry], place: &StackPlace, slid_out: bool, size: [f32; 2]) -> El {
    let rows = items(inks, entries, place, slid_out);
    let mut track = col()
        .key("timeline-track")
        .w_full()
        .min_h(0.0)
        .pt(PADDING_Y)
        .pb(PADDING_Y)
        .pr(if slid_out { OPEN_PADDING_RIGHT } else { 0.0 })
        .child(rows);
    if slid_out {
        track = track.scroll(rune::ScrollSpec::default());
    }

    col()
        .key("timeline-paper")
        .w_full()
        .min_h(0.0)
        .pl(BORDER)
        .py(BORDER)
        .corners(PAPER_CORNERS)
        .clip_corners(PAPER_CORNERS)
        .child(torn_sheet(inks))
        .child(stains(inks, size))
        .child(age(inks, slid_out))
        .child(margin_line(inks))
        .child(track)
}

/// The paper itself, torn down its left edge, and its 1px edge as CSS
/// draws a border under a `clip-path`: only where the tear leaves it.
fn torn_sheet(inks: &Inks) -> El {
    let paper = inks.paper;
    let edge = inks.edge;
    canvas_with(move |size, _scale| {
        let mut sheet = Shape::new().fill(outline(size), paper);
        for band in edge_bands(size) {
            sheet = sheet.fill(band, edge);
        }
        sheet
    })
    .key("torn-sheet")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .frame_motion(SLIDE)
}

/// The paper's outline: straight down the right, torn down the left, its
/// top and bottom edges falling 2% towards the tear.
fn outline([width, height]: [f32; 2]) -> Vec<[f32; 2]> {
    let at = |(x, y): (f32, f32)| [x * width, y * height];
    let mut points = vec![at((1.0, 0.0)), at((1.0, 1.0))];
    points.extend(TORN_EDGE.iter().copied().map(at));
    points.extend(TORN_TOP.iter().copied().map(at));
    points
}

/// The top, left and bottom borders (1px bands along the box's edges) cut
/// to the torn outline. The top and bottom ones show only where the slanted
/// edge is within 1px of the box's; the left one only at the tear's teeth.
fn edge_bands([width, height]: [f32; 2]) -> [Vec<[f32; 2]>; 3] {
    // The outline's top falls from 0 at the right to 2% at the left.
    let fall = TORN_TOP[1].1 * height;
    let from_x = (width * (1.0 - BORDER / fall)).clamp(0.0, width);
    let fall_at = |x: f32| fall * (1.0 - x / width);

    let top = vec![
        [from_x, fall_at(from_x)],
        [width, 0.0],
        [width, BORDER],
        [from_x, BORDER],
    ];
    let bottom = vec![
        [from_x, height - BORDER],
        [width, height - BORDER],
        [width, height],
        [from_x, height - fall_at(from_x)],
    ];

    let mut left = vec![[BORDER, fall], [BORDER, height - fall]];
    left.extend(
        TORN_EDGE
            .iter()
            .chain(&TORN_TOP)
            .map(|&(x, y)| [(x * width).min(BORDER), y * height]),
    );
    [top, left, bottom]
}

/// Two old stains (`radial-gradient(circle at 80% 20%, …)` and `circle at
/// 20% 80%`), each out to its farthest corner as CSS sizes a circle.
fn stains(inks: &Inks, [width, height]: [f32; 2]) -> El {
    let reach = |[x, y]: [f32; 2]| (x.max(1.0 - x) * width).hypot(y.max(1.0 - y) * height);
    let stain = |key: &'static str, at: [f32; 2], alpha: f32, extent: f32| {
        el().key(key)
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radial_gradient(
                at,
                reach(at) * extent,
                [(0.0, inks.stain(alpha)), (1.0, inks.stain(0.0))],
            )
            .frame_motion(SLIDE)
    };
    el().key("stains")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .child(stain("stain-top", [0.8, 0.2], 0.08, 0.4))
        .child(stain("stain-foot", [0.2, 0.8], 0.05, 0.3))
}

/// The paper's age around its edges and its lit left edge
/// (`inset 0 0 50px stain / 0.12, inset 2px 0 0 highlight`; slid out, 60px at 0.15).
fn age(inks: &Inks, slid_out: bool) -> El {
    let (blur, alpha) = if slid_out { (60.0, 0.15) } else { (50.0, 0.12) };
    el().key("paper-age")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .corners(PAPER_CORNERS)
        .box_shadow(inset(0.0, 0.0, blur, 0.0, inks.stain(alpha)))
        .box_shadow(inset(2.0, 0.0, 0.0, 0.0, inks.highlight))
        .frame_motion(SLIDE)
}

/// The red margin line down the paper.
fn margin_line(inks: &Inks) -> El {
    el().key("timeline-margin-line")
        .pin(Some(BORDER + MARGIN_LINE_AT), Some(0.0), None, Some(0.0))
        .w(MARGIN_LINE_WIDTH)
        .fill(inks.margin)
}

/// The takes, newest first, with the ink dot over them where the stack is.
fn items(inks: &Inks, entries: &[Entry], place: &StackPlace, slid_out: bool) -> El {
    let closest = place.position.get().round().max(0.0) as usize;
    let rows = entries
        .iter()
        .rev()
        .map(|entry| item(inks, entry, entry.index == closest, slid_out));

    let playhead = el()
        .key("ink-playhead")
        .pin(Some(PLAYHEAD_INSET), Some(0.0), None, None)
        .w(PLAYHEAD_SIZE)
        .h(PLAYHEAD_SIZE)
        .radius(PLAYHEAD_SIZE / 2.0)
        .fill(inks.accent)
        .box_shadow(drop(0.0, 1.0, 3.0, 0.0, rgba(192, 57, 43, 0.5)))
        .live_offset(place.playhead);

    col()
        .key("timeline-items")
        .w_full()
        .gap(ITEM_GAP)
        .children(rows)
        .child(playhead)
}

/// One take: its tick, and once slid out, its number and what was said.
/// The current take is in red ink.
fn item(inks: &Inks, entry: &Entry, active: bool, slid_out: bool) -> El {
    let take = entry.index + 1;
    let index = entry.index;
    let (tick_size, tick_ink, number_ink, text_ink, text_style) = if active {
        (
            ACTIVE_TICK_SIZE,
            inks.accent,
            inks.accent,
            inks.accent,
            ACTIVE_TAKE_TEXT,
        )
    } else {
        (TICK_SIZE, inks.tick, inks.number, inks.pencil, TAKE_TEXT)
    };
    let shown = if slid_out { 1.0 } else { 0.0 };

    let mut tick = el()
        .key("tick-mark")
        .w(tick_size[0])
        .h(tick_size[1])
        .ml(TICK_INSET)
        .radius(TICK_RADIUS)
        .fill(tick_ink)
        .frame_motion(INK);
    if active {
        tick = tick.box_shadow(drop(0.0, 1.0, 2.0, 0.0, rgba(192, 57, 43, 0.3)));
    }
    let number = text(format!("{take:02}"))
        .key("timeline-number")
        .font(NUMBER)
        .color(number_ink)
        .nowrap()
        .ml(NUMBER_GAP)
        .opacity(shown)
        .opacity_motion(INK)
        .offset(if slid_out { 0.0 } else { -NUMBER_HIDDEN_SHIFT }, 0.0)
        .offset_motion(INK);
    let said = text(first_line(entry.said))
        .key("timeline-text")
        .font(text_style)
        .color(text_ink)
        .truncate()
        .min_w(0.0)
        .grow(1.0)
        .ml(TEXT_GAP)
        .opacity(shown)
        .opacity_motion(INK)
        .offset(if slid_out { 0.0 } else { -TEXT_HIDDEN_SHIFT }, 0.0)
        .offset_motion(INK);

    row()
        .key(format!("take-{take}"))
        .w_full()
        .h(ITEM_HEIGHT)
        .center_y()
        .pr(ITEM_PADDING_RIGHT)
        .hover_fill(inks.stain(0.05))
        .child(tick)
        .child(number)
        .child(said)
        .role("button")
        .label(format!("Take {take}: {}", entry.said))
        .on_press(move |state: &mut State| choose_take(state, index))
}

/// The take's words on one line, as `white-space: nowrap` runs them together.
fn first_line(said: &str) -> String {
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The masking tape at the top right, over the screen's edge.
fn tape(inks: &Inks) -> El {
    el().key("timeline-tape")
        .pin(None, Some(TAPE_TOP), Some(0.0), None)
        .w(TAPE_SIZE[0])
        .h(TAPE_SIZE[1])
        .fill(inks.tape)
        .box_shadow(drop(0.0, 2.0, 4.0, 0.0, rgba(0, 0, 0, 0.1)))
        .rotate(TAPE_LEAN_DEGREES * PI / 180.0)
        .offset(TAPE_OVERHANG, 0.0)
}

/// A take chosen. A tap on the closed strip only opens it; on the open
/// paper it closes it and brings the take's card to the top.
fn choose_take(state: &mut State, index: usize) {
    let ui = ui_mut(state);
    if !(ui.open || ui.hovered) {
        ui.open = true;
        return;
    }
    ui.open = false;
    state.session.stack.jump_to = Some(index);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_paper_fits_its_takes() {
        // Two takes: 16 + 32 + 4 + 32 + 16, inside a 1px edge.
        assert_eq!(paper_height(2), 102.0);
    }

    #[test]
    fn what_was_said_runs_on_one_line() {
        assert_eq!(first_line("Hier,\n je suis  allé"), "Hier, je suis allé");
    }
}
