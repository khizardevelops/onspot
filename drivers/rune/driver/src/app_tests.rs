// SPDX-License-Identifier: AGPL-3.0-or-later

//! The app driven headlessly through its real runtime: a press or a key goes
//! to the core thread, and the reply lands in the view. Every test boots over
//! an in-memory database, never the learner's file.

use std::time::{Duration, Instant};

use rune::{App, Env, Ime, Key, KeyEvent, Mods, Runtime};

use super::*;

/// How long a test waits for the core thread before failing.
const REPLY_TIMEOUT: Duration = Duration::from_secs(10);

fn runtime() -> Runtime<State> {
    let mut spec = spec();
    spec.init = || State::boot_at(&DatabaseLocation::InMemory);
    let mut runtime = App::new(spec).headless_runtime(WINDOW_SIZE, Env::new(false, 1.0));
    runtime.frame(0.0);
    runtime
}

/// Frames until `done` holds, so the core thread's replies are polled in.
fn frame_until(runtime: &mut Runtime<State>, done: impl Fn(&State) -> bool) {
    let deadline = Instant::now() + REPLY_TIMEOUT;
    while !done(&runtime.state) {
        assert!(
            Instant::now() < deadline,
            "the core did not answer within {REPLY_TIMEOUT:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
        runtime.frame(1.0 / 60.0);
    }
}

/// Presses the element whose text is `words`.
fn press_text(runtime: &mut Runtime<State>, words: &str) {
    let element = runtime
        .elements()
        .into_iter()
        .find(|element| element.text.as_deref() == Some(words))
        .unwrap_or_else(|| panic!("nothing on screen reads {words:?}"));
    let [x, y, width, height] = element.rect;
    let (centre_x, centre_y) = (x + width / 2.0, y + height / 2.0);
    runtime.pointer_down(centre_x, centre_y);
    runtime.pointer_up(centre_x, centre_y);
    runtime.frame(0.0);
}

fn press_key(runtime: &mut Runtime<State>, key: &str) {
    let (x, y) = runtime
        .find(key)
        .unwrap_or_else(|| panic!("no element keyed {key:?}"));
    runtime.pointer_down(x, y);
    runtime.pointer_up(x, y);
    runtime.frame(0.0);
}

#[test]
fn choosing_a_level_is_stored_by_the_core() {
    let mut runtime = runtime();

    press_text(&mut runtime, "C1");
    // Shown at once, before the core answers.
    assert_eq!(runtime.state.settings.level, "C1");

    // Forget the optimistic copy; only the core's answer can bring C1 back.
    runtime.state.settings.level = String::from("B1");
    runtime.state.send(Request::LoadSettings);
    frame_until(&mut runtime, |state| state.settings.level == "C1");
}

#[test]
fn flipping_a_switch_round_trips_through_the_core() {
    let mut runtime = runtime();
    assert!(!runtime.state.settings.show_word_pos);

    press_key(&mut runtime, "show-word-pos");

    assert!(runtime.state.settings.show_word_pos);
    // Ask the core for what it stored: the answer replaces the optimistic copy.
    runtime.state.send(Request::LoadSettings);
    runtime.state.settings.show_word_pos = false;
    frame_until(&mut runtime, |state| state.settings.show_word_pos);
}

#[test]
fn the_offline_badge_arrives_from_the_core_after_boot() {
    let mut runtime = runtime();

    frame_until(&mut runtime, |state| state.offline_badge.is_some());
}

#[test]
fn the_sidebar_and_the_keyboard_open_screens() {
    let mut runtime = runtime();

    press_key(&mut runtime, Screen::History.key());
    assert_eq!(runtime.state.screen, Screen::History);
    frame_until(&mut runtime, |state| {
        matches!(state.history, Loaded::Ready(_))
    });

    let command_three = KeyEvent {
        key: Key::Command('3'),
        mods: Mods::default(),
    };
    runtime.key(command_three);
    runtime.frame(0.0);
    assert_eq!(runtime.state.screen, Screen::Insights);
}

#[test]
fn typing_in_history_search_asks_the_core() {
    let mut runtime = runtime();
    press_key(&mut runtime, Screen::History.key());
    frame_until(&mut runtime, |state| {
        matches!(state.history, Loaded::Ready(_))
    });

    press_key(&mut runtime, "history-search");
    runtime.key(KeyEvent {
        key: Key::Text(String::from("marché")),
        mods: Mods::default(),
    });
    runtime.frame(0.0);

    assert_eq!(runtime.state.history_query.text, "marché");
    // A fresh database has no sessions, so the search answers with none.
    frame_until(&mut runtime, |state| {
        state.history == Loaded::Ready(Vec::new())
    });
}

#[test]
fn an_input_method_composes_into_history_search_before_it_asks_the_core() {
    let mut runtime = runtime();
    press_key(&mut runtime, Screen::History.key());
    frame_until(&mut runtime, |state| {
        matches!(state.history, Loaded::Ready(_))
    });
    press_key(&mut runtime, "history-search");

    // A Japanese input method: marked text first, then the converted words.
    runtime.ime(Ime::Preedit(
        String::from("にほんご"),
        Some((0, 12)),
        Vec::new(),
    ));
    runtime.frame(0.0);
    assert_eq!(
        runtime.state.history_query.text, "",
        "marked text is not yet typed"
    );

    runtime.ime(Ime::Commit(String::from("日本語")));
    runtime.frame(0.0);
    assert_eq!(runtime.state.history_query.text, "日本語");
    frame_until(&mut runtime, |state| {
        state.history == Loaded::Ready(Vec::new())
    });
}

#[test]
fn a_failed_write_shows_a_notice_that_escape_dismisses() {
    let mut runtime = runtime();
    // `update` marks the view dirty, as a handler's change would.
    runtime.update(|state, _| {
        state.apply(Reply::Settings(Err(CoreError::new(
            "storage.failed",
            "test",
        ))))
    });
    runtime.frame(0.0);
    assert!(runtime.find("notice").is_some());

    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    runtime.frame(0.0);

    assert!(runtime.state.notice.is_none());
}

#[test]
fn every_scene_builds() {
    for (name, scene) in scenes::SCENES {
        let mut runtime = runtime();
        runtime.update(|state, _| scene(state));
        runtime.frame(0.0);
        assert!(
            runtime.find("frame").is_some(),
            "scene {name} draws the frame"
        );
    }
}
