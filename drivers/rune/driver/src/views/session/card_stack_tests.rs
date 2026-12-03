// SPDX-License-Identifier: AGPL-3.0-or-later

//! The stack driven like a window: the sample session's two takes, scrolled
//! with the wheel, lock onto a card and select it, and a jump glides there.

use rune::{App, Env, Runtime};

use crate::app::{State, WINDOW_SIZE, spec};
use crate::core_host::DatabaseLocation;
use crate::scenes::SCENES;

/// A point on the desk left of the cards (they start 28 points in).
const DESK_MARGIN: f32 = 10.0;

/// A wheel's delta is negative scrolling down.
const WHEEL_DOWN: f32 = -1.0;

/// The practice-session scene in a headless window.
fn sample_session() -> Runtime<State> {
    let mut spec = spec();
    spec.init = || {
        let mut state = State::boot_at(&DatabaseLocation::InMemory);
        let (_, scene) = SCENES
            .iter()
            .find(|(name, _)| *name == "practice-session")
            .expect("the practice-session scene");
        scene(&mut state);
        state
    };
    let mut runtime = App::new(spec).headless_runtime(WINDOW_SIZE, Env::new(false, 1.0));
    runtime.frame(0.0);
    runtime
}

/// Runs `seconds` of frames, so timers and glides play out.
fn play(runtime: &mut Runtime<State>, seconds: f32) {
    let frames = (seconds * 60.0).ceil() as usize;
    for _ in 0..frames {
        runtime.frame(1.0 / 60.0);
    }
}

/// The stack's scroll offset, as last reported.
fn scroll_offset(runtime: &Runtime<State>) -> f32 {
    let motion = runtime.state.session.stack.motion.borrow();
    motion.scroll.map_or(0.0, |at| at.offset[1])
}

fn active_take(runtime: &Runtime<State>) -> Option<String> {
    runtime
        .state
        .practice
        .as_ref()
        .and_then(|practice| practice.active_attempt_id.clone())
}

#[test]
fn a_scroll_past_the_step_intent_locks_onto_the_older_card_and_selects_it() {
    let mut runtime = sample_session();
    let newest = active_take(&runtime).expect("the sample's newest take is selected");

    // A third of a card down: past the 10% that says "go on", short of
    // halfway. On the desk beside the card: over a long take, the wheel
    // scrolls its text first.
    let (_, y) = runtime.find(super::STAGE_KEY).expect("the stack's stage");
    let stage_height = WINDOW_SIZE.1 - 65.0;
    runtime.wheel(DESK_MARGIN, y, WHEEL_DOWN * stage_height * 0.33);
    play(&mut runtime, 1.5);

    let older = active_take(&runtime).expect("a take stays selected");
    assert_ne!(older, newest, "the stack moved on to the older take");
}

#[test]
fn a_nudge_falls_back_onto_the_card_it_started_from() {
    let mut runtime = sample_session();
    let newest = active_take(&runtime);

    let (_, y) = runtime.find(super::STAGE_KEY).expect("the stack's stage");
    runtime.wheel(DESK_MARGIN, y, WHEEL_DOWN * 20.0);
    play(&mut runtime, 0.05);
    assert!(scroll_offset(&runtime) > 0.0, "the nudge moved the stack");
    play(&mut runtime, 1.5);

    assert_eq!(scroll_offset(&runtime), 0.0, "and it fell back");

    assert_eq!(active_take(&runtime), newest);
}

#[test]
fn a_jump_glides_to_the_card_asked_for() {
    let mut runtime = sample_session();
    let first = runtime.state.practice.as_ref().unwrap().attempts[0]
        .attempt
        .id
        .clone();

    runtime.update(|state, _| state.session.stack.jump_to = Some(0));
    play(&mut runtime, 1.0);

    assert_eq!(active_take(&runtime), Some(first));
}
