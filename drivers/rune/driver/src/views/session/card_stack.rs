// SPDX-License-Identifier: AGPL-3.0-or-later

//! The attempt stack (`cardStack.ts` and `AttemptStream.svelte`): takes are
//! index cards dropped one on another from a slot under the bar, newest on
//! top. Scrolling digs through the pile: every card after the first owns one
//! stage-height of scroll; scrolling down lifts the top card up into the slot
//! and uncovers the older card beneath it, which comes back crisp from its
//! buried pose (pushed down, shrunk, darkened and blurred); scrolling up
//! drops the newer cards back on. When scrolling stops, the stack locks onto
//! a card, so it never rests half-dropped.
//!
//! The view lays the pile out once; each frame of a scroll poses the cards
//! through live values (drop, scale, blur, dim, opacity and the shadow
//! crossfade), so a scroll never rebuilds the view.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use onspot_app::AttemptView;
use onspot_bridge::practice::PRACTICE_SET_ACTIVE_ATTEMPT as SET_ACTIVE_ATTEMPT;
use rune::{
    Color, Effect, El, Live, ScrollPos, ScrollSource, ScrollSpec, Spring, SpringPair, Transition,
    Tx, Vec2, col, el,
};
use serde_json::json;

use super::{Viewport, attempt_card, timeline};
use crate::app::State;
use crate::desk::palette::rgba;
use crate::desk::tape;
use crate::model::Request;
use crate::theme::Theme;

// ------------------------------------------------------------ The pile's maths (cardStack.ts)

/// Where the scroll position puts the stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StackPosition {
    /// Continuous position in cards: 2.5 is halfway from the third card to the fourth.
    pub position: f32,
    /// The card being covered, or resting on top when `fraction` is 0.
    pub active_index: usize,
    /// How far the next card has dropped onto the active one, 0 to 1.
    pub fraction: f32,
    /// The card nearest the top: the one the learner is reading.
    pub closest_index: usize,
}

/// How one card is posed for a stack position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardPose {
    /// The drop, as a share of the card's own height (CSS `translateY(%)`).
    pub drop: f32,
    pub scale: f32,
    /// Gaussian blur, standard deviation in points.
    pub blur: f32,
    /// CSS `brightness()`: 1 is unchanged.
    pub brightness: f32,
    pub opacity: f32,
    /// How high the card hovers over the pile, 0 (flat) to 1 (dropping in):
    /// the stage crossfades a flat and a raised shadow by it.
    pub lift: f32,
    /// Out of sight: not painted at all.
    pub hidden: bool,
}

/// The active card stays crisp while the incoming card starts covering it;
/// it only starts sinking once the drop is this far along.
const BURY_DELAY: f32 = 0.35;

/// A buried card, fully sunk into the pile.
struct Buried {
    drop: f32,
    scale: f32,
    blur: f32,
    brightness: f32,
    opacity: f32,
}
const BURIED: Buried = Buried {
    drop: 0.20,
    scale: 0.92,
    blur: 8.0,
    brightness: 0.8,
    opacity: 0.5,
};

/// Where a card waits, behind the bar, before it drops (a share of its height).
const WAITING_DROP: f32 = -1.5;

/// Buried cards share one pose; past this depth they fade out over one more
/// card and stop being painted.
const BURIED_CARDS_SHOWN: f32 = 3.0;

/// Cards are dropped slightly askew, like real ones; the tilt repeats every
/// four cards (degrees).
const CARD_TILTS_DEGREES: [f32; 4] = [-0.3, 0.35, -0.2, 0.4];

/// How high cards hover: a buried card lies flat, the card on top sits a
/// little proud of the pile and settles as it is covered, a dropping card
/// hovers fully.
const FLAT_LIFT: f32 = 0.0;
const ON_TOP_LIFT: f32 = 0.75;
const COVERED_LIFT: f32 = 0.35;
const DROPPING_LIFT: f32 = 1.0;

/// Moving the stack less than this share of a card from where it rested is
/// a nudge; more is a deliberate step on to the next card.
const STEP_INTENT: f32 = 0.1;

/// Within this share of a card the stack counts as resting on it.
const RESTING_TOLERANCE: f32 = 0.01;

/// The stack position for a scroll offset.
pub fn stack_position(scroll_top: f32, scroll_range: f32, count: usize) -> StackPosition {
    let transitions = count.saturating_sub(1) as f32;
    // The top of the scroll is the newest card; scrolling down goes back through older ones.
    let scrolled_down = if scroll_range > 0.0 {
        (scroll_top / scroll_range).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let position = (1.0 - scrolled_down) * transitions;
    let active_index = position.floor().max(0.0) as usize;
    let fraction = (position - active_index as f32).clamp(0.0, 1.0);
    StackPosition {
        position,
        active_index,
        fraction,
        closest_index: position.round().max(0.0) as usize,
    }
}

/// The stack resting with card `index` on top.
pub fn resting_on(index: usize) -> StackPosition {
    StackPosition {
        position: index as f32,
        active_index: index,
        fraction: 0.0,
        closest_index: index,
    }
}

/// The tilt of card `index`, in degrees.
pub fn tilt_degrees(index: usize) -> f32 {
    CARD_TILTS_DEGREES[index % CARD_TILTS_DEGREES.len()]
}

/// Poses card `index` (oldest first) for a stack position.
pub fn card_pose(index: usize, stack: StackPosition) -> CardPose {
    let StackPosition {
        active_index,
        fraction,
        ..
    } = stack;
    let mut pose = CardPose {
        drop: 0.0,
        scale: 1.0,
        blur: 0.0,
        brightness: 1.0,
        opacity: 1.0,
        lift: FLAT_LIFT,
        hidden: false,
    };
    if index < active_index {
        // Buried. The active card counts as depth 0 and sinks the pile as it is covered.
        let depth = (active_index - index) as f32 + fraction;
        pose.drop = BURIED.drop;
        pose.scale = BURIED.scale;
        pose.blur = BURIED.blur;
        pose.brightness = BURIED.brightness;
        pose.opacity = BURIED.opacity * (BURIED_CARDS_SHOWN + 1.0 - depth).clamp(0.0, 1.0);
        pose.hidden = pose.opacity == 0.0;
    } else if index == active_index {
        // Being covered: crisp until the bury delay, then sinking toward the buried pose.
        let bury = if fraction > BURY_DELAY {
            (fraction - BURY_DELAY) / (1.0 - BURY_DELAY)
        } else {
            0.0
        };
        pose.drop = bury * BURIED.drop;
        pose.scale = 1.0 - bury * (1.0 - BURIED.scale);
        pose.blur = bury * BURIED.blur;
        pose.brightness = 1.0 - bury * (1.0 - BURIED.brightness);
        pose.lift = ON_TOP_LIFT - bury * (ON_TOP_LIFT - COVERED_LIFT);
    } else if index == active_index + 1 {
        // Dropping in from behind the bar; always crisp.
        pose.drop = WAITING_DROP * (1.0 - fraction);
        pose.lift = DROPPING_LIFT;
        pose.hidden = fraction == 0.0;
    } else {
        // Waiting behind the bar.
        pose.drop = WAITING_DROP;
        pose.opacity = 0.0;
        pose.hidden = true;
    }
    pose
}

/// The card the stack locks onto when scrolling stops: a deliberate move
/// goes on to the next card in its direction; a nudge falls back.
pub fn locked_card(position: f32, rested_on: usize, count: usize) -> usize {
    let moved = position - rested_on as f32;
    let card = if moved > STEP_INTENT {
        (position - STEP_INTENT).ceil()
    } else if moved < -STEP_INTENT {
        (position + STEP_INTENT).floor()
    } else {
        rested_on as f32
    };
    (card.max(0.0) as usize).min(count.saturating_sub(1))
}

/// True when card `index` rests on top with nothing dropping onto it.
pub fn rests_on(stack: StackPosition, index: usize) -> bool {
    (stack.position - index as f32).abs() < RESTING_TOLERANCE
}

/// The scroll offset that rests card `index` on top of the stack.
pub fn scroll_top_for_card(index: usize, count: usize, scroll_range: f32) -> f32 {
    let transitions = count.saturating_sub(1);
    if transitions == 0 {
        return 0.0;
    }
    (1.0 - index as f32 / transitions as f32) * scroll_range
}

// ------------------------------------------------------------ The stage (AttemptStream.svelte)

/// The scroll viewport's key, for `Tx::scroll_to*`.
pub const STAGE_KEY: &str = "stack-stage";

/// Where cards rest: below the bar's slot (`--card-gap: clamp(24px, 5vh, 44px)`),
/// clear of the stage's foot (`--card-floor`).
const CARD_GAP_MIN: f32 = 24.0;
const CARD_GAP_MAX: f32 = 44.0;
const CARD_GAP_SHARE: f32 = 0.05;
const CARD_FLOOR: f32 = 16.0;
/// `--stack-inset: var(--page-gutter)`.
const STACK_INSET: f32 = 28.0;
/// Room for the collapsed paper timeline: its 14px margin, 36px strip and 16px of air.
const TIMELINE_ROOM: f32 = 14.0 + 36.0 + 16.0;
/// Index cards: nearly square corners (`--attempt-radius`).
pub const CARD_RADIUS: f32 = 6.0;
/// A phone's cards rest this close under the bar.
const PHONE_CARD_GAP: f32 = 16.0;

/// The tape across each card's top edge (`.card-tape`).
const TAPE_WIDTH: f32 = 112.0;
const TAPE_HEIGHT: f32 = 26.0;
const TAPE_RISE: f32 = 11.0;
const TAPE_LEAN_LEFT: f32 = -1.5;
const TAPE_LEAN_RIGHT: f32 = 1.2;

/// What the stack remembers between frames.
#[derive(Default)]
pub struct StackUi {
    /// A card asked for (the timeline, a feedback entry, a click on the
    /// pile): the stack glides it on top (`jumpToCard` in AttemptStream.svelte).
    pub jump_to: Option<usize>,
    /// Where the stack is and where it is going, shared with the scroll
    /// handler, which outlives any one view.
    motion: Rc<RefCell<StackMotion>>,
}

impl fmt::Debug for StackUi {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StackUi")
            .field("jump_to", &self.jump_to)
            .finish_non_exhaustive()
    }
}

/// The stack's motion between views (AttemptStream.svelte's script state).
#[derive(Default)]
struct StackMotion {
    /// The latest scroll report.
    scroll: Option<ScrollPos>,
    /// Counts the learner's scroll reports (wheel, drag, momentum); the
    /// stack settles once it stops changing.
    scroll_moves: u64,
    /// The count `poll` last saw, and when it changed.
    seen_moves: u64,
    seen_at: f64,
    /// The card the stack last locked onto: where a scroll gesture started.
    rested_on: usize,
    /// The stack's own timed scroll, when one is under way.
    glide: Option<Glide>,
    /// Whether a session has been shown yet: the first one opens as any does.
    shown: bool,
    /// The session and its newest take, to notice a new take or session.
    known_session: Option<String>,
    known_newest: Option<String>,
    /// The session's first take, dropping out of the header's slot, and when it started.
    first_arrival: Option<(String, f64)>,
}

/// A timed scroll to a card (`animateTo`): through stack positions, eased.
#[derive(Clone, Copy, Debug)]
struct Glide {
    from: f32,
    to: usize,
    /// Seconds; when it started, set by its first step.
    duration: f64,
    started_at: Option<f64>,
}

/// One card's live pose, bound to its elements.
#[derive(Clone)]
struct PoseBinding {
    offset: Live<[f32; 2]>,
    scale: Live<f32>,
    blur: Live<f32>,
    opacity: Live<f32>,
    dim: Live<f32>,
    flat_shadow: Live<f32>,
    raised_shadow: Live<f32>,
}

impl PoseBinding {
    fn new() -> Self {
        Self {
            offset: Live::new([0.0, 0.0]),
            scale: Live::new(1.0),
            blur: Live::new(0.0),
            opacity: Live::new(1.0),
            dim: Live::new(0.0),
            flat_shadow: Live::new(1.0),
            raised_shadow: Live::new(0.0),
        }
    }

    fn apply(&self, pose: CardPose, card_height: f32) {
        self.offset.set([0.0, pose.drop * card_height]);
        self.scale.set(pose.scale);
        self.blur.set(pose.blur);
        self.opacity
            .set(if pose.hidden { 0.0 } else { pose.opacity });
        // brightness(b) over an opaque card is black laid over it at 1 - b.
        self.dim.set(1.0 - pose.brightness);
        self.flat_shadow.set(1.0 - pose.lift);
        self.raised_shadow.set(pose.lift);
    }
}

/// What the scroll and layout handlers share while the view stands.
struct Pile {
    count: usize,
    poses: Vec<PoseBinding>,
    heights: Vec<f32>,
    /// The latest scroll position, or `None` before the first report.
    scroll: Option<ScrollPos>,
    /// The stack's position in cards, and the timeline's ink dot there.
    position: Live<f32>,
    playhead: Live<[f32; 2]>,
}

impl Pile {
    fn stack(&self) -> StackPosition {
        match self.scroll {
            Some(at) => stack_position(at.offset[1], at.max[1], self.count),
            // The newest card rests at the top of the scroll.
            None => resting_on(self.count.saturating_sub(1)),
        }
    }

    fn pose_all(&self) {
        let stack = self.stack();
        self.position.set(stack.position);
        self.playhead
            .set(timeline::playhead_offset(self.count, stack.position));
        for (index, binding) in self.poses.iter().enumerate() {
            binding.apply(card_pose(index, stack), self.heights[index]);
        }
    }
}

/// The stack of the session's takes.
pub fn view(state: &State, theme: &Theme, viewport: &Viewport) -> El {
    let Some(practice) = &state.practice else {
        return el().key("attempt-stage").grow(1.0);
    };
    let attempts = &practice.attempts;
    if attempts.is_empty() {
        return el().key("attempt-stage").grow(1.0);
    }

    let count = attempts.len();
    let motion = Rc::clone(&state.session.stack.motion);
    let pile = Rc::new(RefCell::new(Pile {
        count,
        poses: (0..count).map(|_| PoseBinding::new()).collect(),
        heights: vec![0.0; count],
        // Posed where the last view left the scroll (the newest on top before any).
        scroll: motion.borrow().scroll,
        position: Live::new(0.0),
        playhead: Live::new([0.0, 0.0]),
    }));
    let active_id = practice.active_attempt_id.as_deref();
    pile.borrow().pose_all();
    let arriving = motion
        .borrow()
        .first_arrival
        .as_ref()
        .map(|(id, _)| id.clone());

    let shadow_ink = if theme.is_dark() {
        [0, 0, 0]
    } else {
        [60, 50, 35]
    };

    let placement = CardPlacement::for_viewport(viewport);
    let cards: Vec<El> = attempts
        .iter()
        .enumerate()
        .map(|(index, take)| {
            let binding = pile.borrow().poses[index].clone();
            let active = active_id == Some(take.attempt.id.as_str());
            let card = Card {
                index,
                take,
                active,
                arriving: arriving.as_deref() == Some(take.attempt.id.as_str()),
                shadow_ink,
            };
            stack_card(state, theme, card, placement, &binding, &pile)
        })
        .collect();

    let scroll_pile = Rc::clone(&pile);
    let deck = el()
        .key("sticky-deck")
        .w_full()
        .h_frac(1.0 / count as f32)
        .sticky_top(0.0)
        .children(cards);
    let track = col()
        .key("stack-track")
        .w_full()
        .h_frac(count as f32)
        .child(deck);
    let stage = col()
        .key(STAGE_KEY)
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .on_scroll_offset(move |at: ScrollPos| {
            let mut pile = scroll_pile.borrow_mut();
            pile.scroll = Some(at);
            pile.pose_all();
            follow_scroll(&mut motion.borrow_mut(), at);
        })
        .child(track);

    // The bar's edge: the slot the cards drop out of.
    let [r, g, b] = shadow_ink;
    let slot = el()
        .key("header-slot")
        .pin(Some(0.0), Some(-1.0), Some(0.0), None)
        .h(1.0)
        .box_shadow(crate::desk::relief::drop(
            0.0,
            10.0,
            30.0,
            0.0,
            rgba(r, g, b, 0.06),
        ))
        .box_shadow(crate::desk::relief::drop(
            0.0,
            1.0,
            0.0,
            0.0,
            rgba(r, g, b, 0.06),
        ));

    let (position, playhead) = {
        let pile = pile.borrow();
        (pile.position.clone(), pile.playhead.clone())
    };
    let place = timeline::StackPlace {
        position: &position,
        playhead: &playhead,
    };
    // A phone has no strip: only the paper its bar's button opens.
    let timeline = if viewport.is_phone() {
        timeline::view_on_phone(state, theme, place)
    } else {
        timeline::view(state, theme, place)
    };
    col()
        .key("attempt-stage")
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .clip_soft(0.0)
        .child(stage)
        .child(slot)
        .child(timeline)
}

/// Where every card rests on the stage.
#[derive(Clone, Copy, Debug)]
struct CardPlacement {
    /// From the stage's top to a resting card's top (`--card-gap`).
    top: f32,
    /// From the stage's sides (`--stack-inset`, `--timeline-room`).
    left: f32,
    right: f32,
    /// The tallest a card may be; a longer take scrolls inside it.
    max_height: f32,
    /// `--attempt-radius`.
    radius: f32,
    /// `--card-tilt`: how much of each card's tilt it shows.
    tilt: f32,
}

impl CardPlacement {
    /// Phones (`max-width: 640px`): the cards span the screen edge to edge
    /// (their own padding keeps the text off it) and rest close under the
    /// bar, square and untilted, so no desk shows down an edge.
    fn for_viewport(viewport: &Viewport) -> Self {
        let phone = viewport.is_phone();
        let top = if phone {
            PHONE_CARD_GAP
        } else {
            card_gap(viewport.window[1])
        };
        let stage_height = viewport.stage_height();
        Self {
            top,
            left: if phone { 0.0 } else { STACK_INSET },
            right: if phone { 0.0 } else { TIMELINE_ROOM },
            max_height: (stage_height - top - CARD_FLOOR).max(0.0),
            radius: if phone { 0.0 } else { CARD_RADIUS },
            tilt: if phone { 0.0 } else { 1.0 },
        }
    }
}

/// One take's place in the pile.
struct Card<'a> {
    index: usize,
    take: &'a AttemptView,
    active: bool,
    /// The session's first take, dropping out of the header's slot.
    arriving: bool,
    /// The shadows' ink, as RGB (`--stack-shadow-ink`).
    shadow_ink: [u8; 3],
}

/// One index card in the pile: its two shadows, its tape and the card,
/// posed by `binding`.
fn stack_card(
    state: &State,
    theme: &Theme,
    card: Card,
    placement: CardPlacement,
    binding: &PoseBinding,
    pile: &Rc<RefCell<Pile>>,
) -> El {
    let Card {
        index,
        take,
        active,
        arriving,
        shadow_ink: [r, g, b],
    } = card;
    // Two fixed shadows crossfaded by how high the card hovers.
    let flat = el()
        .key("card-shadow-flat")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(placement.radius)
        .box_shadow(crate::desk::relief::drop(
            0.0,
            4.0,
            15.0,
            0.0,
            rgba(r, g, b, 0.02),
        ))
        .live_opacity(&binding.flat_shadow);
    let raised = el()
        .key("card-shadow-raised")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(placement.radius)
        .box_shadow(crate::desk::relief::drop(
            0.0,
            15.0,
            35.0,
            0.0,
            rgba(r, g, b, 0.1),
        ))
        .live_opacity(&binding.raised_shadow);

    let lean = if index % 2 == 1 {
        TAPE_LEAN_RIGHT
    } else {
        TAPE_LEAN_LEFT
    };
    let strip = tape::strip(
        "card-tape",
        theme.palette.tape,
        TAPE_WIDTH,
        TAPE_HEIGHT,
        lean,
    );

    // The card; a long take scrolls inside it, clipped to its corners.
    let body = col()
        .key("stack-card-body")
        .w_full()
        // Capped to the card's room, a long take scrolls inside (`min-height: 0`).
        .min_h(0.0)
        .shrink()
        .radius(placement.radius)
        .clip_rounded(placement.radius)
        .scroll(ScrollSpec::default())
        .child(attempt_card::card(state, theme, index + 1, take, active));
    let dim = el()
        .key("card-dim")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(placement.radius)
        .fill(Color::BLACK)
        .live_opacity(&binding.dim);

    let layout_pile = Rc::clone(pile);
    let mut card = col()
        .key(format!("stack-card-{}", take.attempt.id))
        .pin(
            Some(placement.left),
            Some(placement.top),
            Some(placement.right),
            None,
        )
        .max_h(placement.max_height)
        .radius(placement.radius)
        .origin(0.5, 0.0)
        .rotate((tilt_degrees(index) * placement.tilt).to_radians())
        .live_offset(&binding.offset)
        .live_scale(&binding.scale)
        .live_blur(&binding.blur)
        .live_opacity(&binding.opacity)
        .on_layout_any(move |[_, _, _, height]: [f32; 4], tx: &mut Tx| {
            tx.live_only();
            let mut pile = layout_pile.borrow_mut();
            if let Some(slot) = pile.heights.get_mut(index) {
                *slot = height;
            }
            pile.pose_all();
        })
        // A card in the pile comes to the top when clicked (`selectCard`);
        // the keys on a card take their own presses first.
        .on_press(move |state: &mut State| state.session.stack.jump_to = Some(index))
        .child(flat)
        .child(raised)
        .child(body)
        .child(dim)
        .child(tape::across_top_edge(strip, TAPE_RISE));
    if arriving {
        card = card.transition(first_arrival());
    }
    card
}

/// The session's first take drops out of the header's slot onto the empty
/// stage (`.first-arrival`: from 32px up and transparent, 520ms ease-out).
fn first_arrival() -> Transition {
    let drop = Spring::new(FIRST_ARRIVAL.as_secs_f32(), 0.0);
    Transition {
        insertion: Effect {
            opacity: 0.0,
            offset: Vec2::new(0.0, -FIRST_ARRIVAL_RISE),
            ..Effect::IDENTITY
        },
        springs: SpringPair::new(drop, drop),
        ..Transition::identity()
    }
}

// ------------------------------------------------------------ Moving the stack (AttemptStream.svelte)

/// Without a scroll-end event, scrolling has stopped once no report came for this long.
const SETTLE_DELAY: Duration = Duration::from_millis(120);
/// A move to a card: quick for a neighbour, a little longer across many, never past the cap.
const MOVE_BASE_SECONDS: f64 = 0.240;
const MOVE_PER_CARD_SECONDS: f64 = 0.045;
const MOVE_MAX_SECONDS: f64 = 0.650;
/// A new take drops onto the pile at a known pace.
const ARRIVAL_SECONDS: f64 = 1.050;
/// The first take's drop out of the slot.
const FIRST_ARRIVAL: Duration = Duration::from_millis(520);
const FIRST_ARRIVAL_RISE: f32 = 32.0;
/// A glide steps once a frame.
const FRAME: Duration = Duration::from_millis(16);

/// How long a move across `cards` cards (fractional, either direction) takes.
fn move_duration(cards: f32) -> f64 {
    (MOVE_BASE_SECONDS + MOVE_PER_CARD_SECONDS * f64::from(cards.abs())).min(MOVE_MAX_SECONDS)
}

fn ease_in_out_cubic(progress: f64) -> f64 {
    if progress < 0.5 {
        4.0 * progress * progress * progress
    } else {
        1.0 - (-2.0 * progress + 2.0).powi(3) / 2.0
    }
}

/// Notes a scroll report: the learner's own scrolling (not the stack's
/// glide) restarts the settle wait, and input takes over from a glide.
fn follow_scroll(motion: &mut StackMotion, at: ScrollPos) {
    motion.scroll = Some(at);
    match at.source {
        ScrollSource::Direct => {
            motion.glide = None;
            motion.scroll_moves += 1;
        }
        ScrollSource::Momentum | ScrollSource::EdgeReturn => motion.scroll_moves += 1,
        _ => {}
    }
}

/// Moves the stack between frames: shows a new take or session, glides to
/// a card asked for, and locks onto a card once scrolling stops. True when
/// the state changed (a card came to rest on top and was selected).
pub fn poll(state: &mut State, now: f64, tx: &mut Tx) -> bool {
    let Some(practice) = &state.practice else {
        return false;
    };
    let count = practice.attempts.len();
    if count == 0 {
        return false;
    }
    let session = practice.session_id.clone();
    let newest = practice.attempts.last().map(|take| take.attempt.id.clone());
    let motion = Rc::clone(&state.session.stack.motion);
    let mut motion = motion.borrow_mut();

    // A session opened: its newest take on top at once. A new take in this
    // one: dropped onto the pile (the first one out of the header's slot).
    if !motion.shown || motion.known_session != session {
        motion.shown = true;
        motion.known_session = session;
        motion.known_newest = newest;
        motion.glide = None;
        motion.first_arrival = None;
        motion.rested_on = count - 1;
        tx.scroll_to_instant(STAGE_KEY, 0.0, 0.0);
    } else if motion.known_newest != newest {
        motion.known_newest = newest.clone();
        if count == 1 {
            motion.first_arrival = newest.map(|id| (id, now));
            motion.rested_on = 0;
        } else {
            let range = scroll_range(&motion, count);
            tx.scroll_to_instant(STAGE_KEY, 0.0, scroll_top_for_card(count - 2, count, range));
            motion.glide = Some(Glide {
                from: (count - 2) as f32,
                to: count - 1,
                duration: ARRIVAL_SECONDS,
                started_at: None,
            });
        }
    }
    if let Some((_, started_at)) = motion.first_arrival
        && now - started_at > FIRST_ARRIVAL.as_secs_f64()
    {
        motion.first_arrival = None;
    }

    if let Some(index) = state
        .session
        .stack
        .jump_to
        .take()
        .filter(|&index| index < count)
    {
        let from = current_position(&motion, count);
        motion.glide = Some(Glide {
            from,
            to: index,
            duration: move_duration(index as f32 - from),
            started_at: None,
        });
    }

    let landed = if motion.glide.is_some() {
        step_glide(&mut motion, count, now, tx)
    } else {
        settle(&mut motion, count, now, tx)
    };
    drop(motion);
    match landed {
        Some(index) => select_take(state, index),
        None => false,
    }
}

/// The scroll range for `count` cards: every card after the first owns one
/// stage-height (known before the grown track is laid out).
fn scroll_range(motion: &StackMotion, count: usize) -> f32 {
    motion
        .scroll
        .map_or(0.0, |at| at.viewport[1] * count.saturating_sub(1) as f32)
}

fn current_position(motion: &StackMotion, count: usize) -> f32 {
    match motion.scroll {
        Some(at) => stack_position(at.offset[1], scroll_range(motion, count), count).position,
        None => count.saturating_sub(1) as f32,
    }
}

/// One frame of a glide; the card it landed on, when it has.
fn step_glide(motion: &mut StackMotion, count: usize, now: f64, tx: &mut Tx) -> Option<usize> {
    let glide = motion.glide.as_mut()?;
    let started_at = *glide.started_at.get_or_insert(now);
    let progress = ((now - started_at) / glide.duration).clamp(0.0, 1.0);
    let to = glide.to.min(count - 1);
    let position = glide.from + (to as f32 - glide.from) * ease_in_out_cubic(progress) as f32;
    let range = scroll_range(motion, count);
    tx.scroll_to_instant(
        STAGE_KEY,
        0.0,
        scroll_top_for_position(position, count, range),
    );
    if progress < 1.0 {
        tx.wake_after(FRAME);
        return None;
    }
    motion.glide = None;
    motion.rested_on = to;
    Some(to)
}

/// Scrolling stopped: finish the drop the learner started (or undo a
/// nudge); the card on top, once it rests there.
fn settle(motion: &mut StackMotion, count: usize, now: f64, tx: &mut Tx) -> Option<usize> {
    if motion.scroll_moves != motion.seen_moves {
        motion.seen_moves = motion.scroll_moves;
        motion.seen_at = now;
        tx.wake_after(SETTLE_DELAY);
        return None;
    }
    if now - motion.seen_at < SETTLE_DELAY.as_secs_f64() || motion.scroll.is_none() {
        return None;
    }
    let position = current_position(motion, count);
    let card = locked_card(position, motion.rested_on, count);
    if (position - card as f32).abs() < RESTING_TOLERANCE {
        let changed = motion.rested_on != card;
        motion.rested_on = card;
        return changed.then_some(card);
    }
    motion.glide = Some(Glide {
        from: position,
        to: card,
        duration: move_duration(card as f32 - position),
        started_at: None,
    });
    step_glide(motion, count, now, tx)
}

/// The scroll offset at a fractional stack `position`.
fn scroll_top_for_position(position: f32, count: usize, scroll_range: f32) -> f32 {
    let transitions = count.saturating_sub(1);
    if transitions == 0 {
        return 0.0;
    }
    (1.0 - position / transitions as f32) * scroll_range
}

/// Selects the take on top, so the Feedback notebook describes the card being read.
fn select_take(state: &mut State, index: usize) -> bool {
    let Some(practice) = state.practice.as_mut() else {
        return false;
    };
    let Some(id) = practice
        .attempts
        .get(index)
        .map(|take| take.attempt.id.clone())
    else {
        return false;
    };
    if practice.active_attempt_id.as_deref() == Some(id.as_str()) {
        return false;
    }
    practice.active_attempt_id = Some(id.clone());
    state.send(Request::Practice {
        command: SET_ACTIVE_ATTEMPT,
        payload: json!({ "attemptId": id }),
    });
    true
}

/// `--card-gap: clamp(24px, 5vh, 44px)`, for a window `height` tall.
pub fn card_gap(window_height: f32) -> f32 {
    (window_height * CARD_GAP_SHARE).clamp(CARD_GAP_MIN, CARD_GAP_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_of_the_scroll_rests_on_the_newest_card() {
        let stack = stack_position(0.0, 1000.0, 3);
        assert_eq!(stack, resting_on(2));
        assert_eq!(stack_position(1000.0, 1000.0, 3), resting_on(0));
        assert_eq!(scroll_top_for_card(1, 3, 1000.0), 500.0);
    }

    #[test]
    fn buried_cards_sink_blur_and_fade_past_the_shown_depth() {
        let stack = resting_on(4);
        let near = card_pose(3, stack);
        assert_eq!((near.drop, near.scale, near.blur), (0.2, 0.92, 8.0));
        assert_eq!(near.opacity, 0.5);
        assert!(
            card_pose(0, stack).hidden,
            "four cards down is out of sight"
        );
        let top = card_pose(4, stack);
        assert_eq!((top.blur, top.lift), (0.0, ON_TOP_LIFT));
    }

    #[test]
    fn the_covered_card_stays_crisp_until_the_bury_delay() {
        let halfway = stack_position(250.0, 1000.0, 3);
        assert_eq!(halfway.active_index, 1);
        assert!((halfway.fraction - 0.5).abs() < 1e-6);
        let covered = card_pose(
            1,
            StackPosition {
                fraction: 0.3,
                ..halfway
            },
        );
        assert_eq!(covered.blur, 0.0);
        let dropping = card_pose(2, halfway);
        assert!((dropping.drop - WAITING_DROP * 0.5).abs() < 1e-6);
        assert!(!dropping.hidden);
    }

    #[test]
    fn a_nudge_falls_back_and_a_step_goes_on() {
        assert_eq!(locked_card(2.05, 2, 4), 2);
        assert_eq!(locked_card(2.2, 2, 4), 3);
        assert_eq!(locked_card(1.85, 2, 4), 1);
        assert_eq!(locked_card(9.0, 2, 4), 3);
    }

    #[test]
    fn the_card_gap_follows_the_stage_within_its_clamp() {
        assert_eq!(card_gap(300.0), CARD_GAP_MIN);
        assert_eq!(card_gap(700.0), 35.0);
        assert_eq!(card_gap(2000.0), CARD_GAP_MAX);
    }
}

#[cfg(test)]
#[path = "card_stack_tests.rs"]
mod window_tests;
