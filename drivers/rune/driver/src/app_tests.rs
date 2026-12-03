// SPDX-License-Identifier: AGPL-3.0-or-later

//! The app driven headlessly through its real runtime: a press or a key goes
//! to the core thread, and the reply lands in the view. Every test boots over
//! an in-memory database, never the learner's file.

use std::sync::Arc;
use std::time::{Duration, Instant};

use rune::{App, Env, Ime, Key, KeyEvent, Mods, Runtime};

use super::*;
use crate::host::fakes::{
    CORRECTED, FakeLlm, FakeWebdav, fake_engines, fake_engines_missing_data,
    fake_engines_with_webdav,
};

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

/// Scrolls the element keyed `key` into the window, then presses it.
fn press_revealed(runtime: &mut Runtime<State>, key: &str) {
    let owned = key.to_owned();
    runtime.update(move |_, tx| tx.scroll_into_view(owned));
    let height = WINDOW_SIZE.1;
    for _ in 0..240 {
        runtime.frame(1.0 / 60.0);
        let (_, y) = runtime
            .find(key)
            .unwrap_or_else(|| panic!("no element keyed {key:?}"));
        if (0.0..height).contains(&y) {
            return press_key(runtime, key);
        }
    }
    panic!("{key:?} never scrolled into the window");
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
    press_key(&mut runtime, Screen::Settings.key());

    press_text(&mut runtime, "C1");
    // Shown at once, before the core answers.
    assert_eq!(runtime.state.settings.level, "C1");

    // Forget the optimistic copy; only the core's answer can bring C1 back.
    runtime.state.settings.level = String::from("B1");
    runtime.state.send(Request::LoadSettings);
    frame_until(&mut runtime, |state| state.settings.level == "C1");
}

#[test]
fn a_cloud_setting_text_field_is_stored_by_the_core() {
    let mut runtime = runtime();
    runtime
        .state
        .change_setting("ttsMode", serde_json::Value::from("cloud"));
    frame_until(&mut runtime, |state| state.settings.tts_mode == "cloud");

    let draft = runtime.state.edit_setting_text("ttsApiBaseUrl");
    draft.text = String::from("http://localhost:8880/v1");
    runtime.state.commit_setting_text("ttsApiBaseUrl");

    // Forget the optimistic copy; only the core's answer can bring it back.
    runtime.state.settings.tts_api_base_url = String::new();
    runtime.state.send(Request::LoadSettings);
    frame_until(&mut runtime, |state| {
        state.settings.tts_api_base_url == "http://localhost:8880/v1"
    });
}

#[test]
fn flipping_a_switch_round_trips_through_the_core() {
    let mut runtime = runtime();
    press_key(&mut runtime, Screen::Settings.key());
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

    let command_four = KeyEvent {
        key: Key::Command('4'),
        mods: Mods::default(),
    };
    runtime.key(command_four);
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

/// The app over fake devices and a fake LLM with a Groq key stored.
fn practice_runtime() -> Runtime<State> {
    let mut spec = spec();
    spec.init = || {
        let engines = fake_engines(Arc::new(FakeLlm::default()), Some("gsk_test"));
        let (client, snapshot) =
            core_host::boot_with(&DatabaseLocation::InMemory, engines).expect("boot");
        State::booted(client, snapshot)
    };
    let mut runtime = App::new(spec).headless_runtime(WINDOW_SIZE, Env::new(false, 1.0));
    runtime.frame(0.0);
    runtime
}

/// The app over fake devices whose local language data is missing.
fn missing_data_runtime() -> Runtime<State> {
    let mut spec = spec();
    spec.init = || {
        let engines = fake_engines_missing_data(Arc::new(FakeLlm::default()), Some("gsk_test"));
        let (client, snapshot) =
            core_host::boot_with(&DatabaseLocation::InMemory, engines).expect("boot");
        State::booted(client, snapshot)
    };
    let mut runtime = App::new(spec).headless_runtime(WINDOW_SIZE, Env::new(false, 1.0));
    runtime.frame(0.0);
    runtime
}

fn press_space(runtime: &mut Runtime<State>) {
    runtime.key(KeyEvent {
        key: Key::Text(String::from(" ")),
        mods: Mods::default(),
    });
    runtime.frame(0.0);
}

#[test]
fn space_records_a_take_and_its_feedback_appears() {
    let mut runtime = practice_runtime();
    assert_eq!(runtime.state.screen, Screen::Practice);
    frame_until(&mut runtime, |state| {
        state.llm_ready()
            && state
                .practice
                .as_ref()
                .is_some_and(|practice| !practice.prompt.id.is_empty())
    });

    press_space(&mut runtime);
    frame_until(&mut runtime, State::recording);
    press_space(&mut runtime);
    frame_until(&mut runtime, |state| {
        state.practice.as_ref().is_some_and(|practice| {
            practice.phase == PracticePhase::Idle && practice.attempts.len() == 1
        })
    });

    let take = &runtime.state.practice.as_ref().unwrap().attempts[0];
    assert_eq!(take.attempt.corrected_text.as_deref(), Some(CORRECTED));
    let take_id = take.attempt.id.clone();
    runtime.frame(0.0);
    assert!(
        runtime.find("hear-corrected").is_some(),
        "the take card offers read-back"
    );

    // Read-back goes to the (silent) speakers without a notice.
    press_key(&mut runtime, "hear-corrected");
    for _ in 0..20 {
        runtime.frame(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(runtime.state.notice.is_none(), "{:?}", runtime.state.notice);

    // The take's own recording is stored and replays through the same
    // player, from the card's "…" menu.
    press_key(
        &mut runtime,
        &format!("take-{take_id}-attempt-actions-menu"),
    );
    assert!(
        runtime.find("replay").is_some(),
        "the take card offers its recording"
    );
    press_key(&mut runtime, "replay");
    for _ in 0..20 {
        runtime.frame(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(runtime.state.notice.is_none(), "{:?}", runtime.state.notice);
}

#[test]
fn without_a_key_recording_is_held_back_and_settings_are_offered() {
    let mut runtime = runtime();
    frame_until(&mut runtime, |state| state.practice.is_some());

    press_space(&mut runtime);
    runtime.frame(0.0);

    assert!(!runtime.state.recording());
    assert!(runtime.find("open-settings").is_some());
}

#[test]
fn choosing_the_current_value_writes_nothing() {
    let mut runtime = runtime();
    press_key(&mut runtime, Screen::Settings.key());
    let level = runtime.state.settings.level.clone();

    press_text(&mut runtime, &level);
    for _ in 0..10 {
        runtime.frame(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(5));
    }

    // A write would have come back as a settings reply and a SettingsChanged event.
    assert_eq!(runtime.state.settings.level, level);
    assert!(runtime.state.notice.is_none());
}

#[test]
fn missing_language_data_holds_the_record_button_until_it_is_downloaded() {
    let mut runtime = missing_data_runtime();
    frame_until(&mut runtime, |state| {
        state.practice.is_some()
            && matches!(state.language_data.status, LanguageDataStatus::Missing)
    });

    // Recording is held while the required data is missing.
    assert!(!runtime.state.speech_data_ready());
    press_space(&mut runtime);
    runtime.frame(0.0);
    assert!(!runtime.state.recording());

    // The Practice screen offers the download, and the planner priced it.
    assert!(runtime.find("download-language-data").is_some());
    assert!(runtime.state.language_data.pending.storage > 0);

    // Downloading (the fake fetcher completes at once) makes the data ready.
    press_key(&mut runtime, "download-language-data");
    frame_until(&mut runtime, |state| {
        matches!(state.language_data.status, LanguageDataStatus::Ready)
    });
    assert!(runtime.state.speech_data_ready());
    assert_eq!(runtime.state.language_data.progress, 100.0);
}

#[test]
fn switching_speech_to_the_cloud_lifts_the_data_hold() {
    let mut runtime = missing_data_runtime();
    frame_until(&mut runtime, |state| {
        state.practice.is_some()
            && matches!(state.language_data.status, LanguageDataStatus::Missing)
    });
    assert!(!runtime.state.speech_data_ready());

    // Nothing runs on the device any more, so nothing needs downloading: the
    // change itself re-plans the data, as the Svelte store's selection does.
    runtime.update(|state, _| {
        state.change_setting("sttMode", serde_json::Value::from("cloud"));
        state.change_setting("ttsMode", serde_json::Value::from("cloud"));
    });
    frame_until(&mut runtime, |state| {
        matches!(state.language_data.status, LanguageDataStatus::Ready)
    });
    assert!(runtime.state.speech_data_ready());
}

#[test]
fn stored_settings_arriving_after_boot_re_plan_the_data() {
    // The web shell boots on the defaults; the stored settings come later as a
    // reply, and everything derived from them must follow.
    let mut runtime = missing_data_runtime();
    frame_until(&mut runtime, |state| {
        matches!(state.language_data.status, LanguageDataStatus::Missing)
    });

    let stored = onspot_app::AppSettings {
        stt_mode: String::from("cloud"),
        tts_mode: String::from("cloud"),
        ..runtime.state.settings.clone()
    };
    runtime.update(|state, _| {
        state.apply(crate::model::Reply::Settings(Ok(Box::new(stored.clone()))));
    });
    frame_until(&mut runtime, |state| {
        matches!(state.language_data.status, LanguageDataStatus::Ready)
    });
    assert!(runtime.state.speech_data_ready());
}

#[test]
fn changing_the_read_back_voice_writes_it_and_rechecks_the_data() {
    let mut runtime = practice_runtime();
    frame_until(&mut runtime, |state| {
        matches!(state.language_data.status, LanguageDataStatus::Ready)
    });

    // The on-device voices this build can speak with (Supertonic only).
    let voices: Vec<onspot_app::language::Voice> =
        onspot_app::language::voices_for(&runtime.state.settings.target_language)
            .iter()
            .filter(|voice| voice.engine == "supertonic")
            .cloned()
            .collect();
    assert!(voices.len() > 1, "the language offers more than one voice");
    let chosen = voices[1].id.clone();

    // The Settings picker's `on_choose` does exactly this; the change re-plans
    // the required files (the chosen voice's assets differ).
    runtime.update(|state, _| {
        state.change_setting("ttsVoice", serde_json::Value::from(chosen.clone()));
    });
    frame_until(&mut runtime, |state| {
        state.settings.tts_voice == chosen
            && matches!(state.language_data.status, LanguageDataStatus::Ready)
    });
}

#[test]
fn renaming_and_deleting_a_session_round_trips_through_the_core() {
    let mut runtime = practice_runtime();
    frame_until(&mut runtime, |state| {
        state.llm_ready()
            && state
                .practice
                .as_ref()
                .is_some_and(|practice| !practice.prompt.id.is_empty())
    });
    press_space(&mut runtime);
    frame_until(&mut runtime, State::recording);
    press_space(&mut runtime);
    frame_until(&mut runtime, |state| {
        state.practice.as_ref().is_some_and(|practice| {
            practice.phase == PracticePhase::Idle && practice.attempts.len() == 1
        })
    });

    press_key(&mut runtime, Screen::History.key());
    frame_until(
        &mut runtime,
        |state| matches!(&state.history, Loaded::Ready(entries) if !entries.is_empty()),
    );
    let (id, old_title) = {
        let Loaded::Ready(entries) = &runtime.state.history else {
            unreachable!("waited for history");
        };
        (entries[0].id.clone(), entries[0].title.clone())
    };

    runtime.update(|state, _| {
        state.begin_rename(&id, &old_title);
        state.edit_history_rename().text = String::from("Renamed session");
        state.commit_rename();
    });
    frame_until(
        &mut runtime,
        |state| matches!(&state.history, Loaded::Ready(entries) if entries.iter().any(|entry| entry.title == "Renamed session")),
    );

    runtime.update(|state, _| {
        state.begin_delete(&id);
        state.confirm_delete();
    });
    frame_until(
        &mut runtime,
        |state| matches!(&state.history, Loaded::Ready(entries) if entries.is_empty()),
    );
}

#[test]
fn the_usage_monitor_prices_every_step() {
    let mut runtime = runtime();
    runtime.state.send(Request::LoadUsage {
        settings: Box::new(runtime.state.settings.clone()),
    });

    frame_until(&mut runtime, |state| {
        matches!(state.usage, Loaded::Ready(_))
    });

    let Loaded::Ready(snapshot) = &runtime.state.usage else {
        unreachable!("waited for a snapshot");
    };
    let capabilities: Vec<&str> = snapshot
        .services
        .iter()
        .map(|service| service.capability.as_str())
        .collect();
    assert!(capabilities.contains(&"Speech-to-text"));
    assert!(capabilities.contains(&"LLM"));
    assert!(capabilities.contains(&"Text-to-speech"));
}

/// A core link that only records what the view asks for.
#[derive(Clone, Default)]
struct RecordingLink {
    sent: Arc<std::sync::Mutex<Vec<crate::model::Request>>>,
}

impl crate::model::CoreLink for RecordingLink {
    fn send(&self, request: crate::model::Request) {
        self.sent.lock().unwrap().push(request);
    }

    fn drain(&self) -> Vec<crate::model::Reply> {
        Vec::new()
    }

    fn set_waker(&self, _: rune::Waker) {}
}

#[test]
fn a_settings_read_that_keeps_failing_is_asked_again_only_once() {
    let link = RecordingLink::default();
    let mut state = State {
        core: Some(Box::new(link.clone())),
        ..State::default()
    };
    let failed = || {
        crate::model::Reply::Settings(Err(crate::model::CoreError::new(
            "bridge.unavailable",
            "no settings adapter",
        )))
    };
    let reloads = |link: &RecordingLink| {
        link.sent
            .lock()
            .unwrap()
            .iter()
            .filter(|request| matches!(request, crate::model::Request::LoadSettings))
            .count()
    };

    // A failed write shows what is stored: one reload…
    state.apply(failed());
    assert_eq!(reloads(&link), 1);
    // …and if that read fails as well, the view stops asking.
    state.apply(failed());
    state.apply(failed());
    assert_eq!(reloads(&link), 1);
    assert!(state.notice.is_some());
}

#[test]
fn a_settings_change_made_elsewhere_is_read_back_and_our_own_is_not() {
    let link = RecordingLink::default();
    let mut state = State {
        core: Some(Box::new(link.clone())),
        ..State::default()
    };
    let loads = |link: &RecordingLink| {
        link.sent
            .lock()
            .unwrap()
            .iter()
            .filter(|request| matches!(request, crate::model::Request::LoadSettings))
            .count()
    };
    let changed = || crate::model::Reply::Event(onspot_bridge::UiEvent::SettingsChanged { seq: 1 });

    // Our own write: the core reports it, but its reply carries the settings.
    state.change_setting("level", serde_json::Value::from("C1"));
    state.apply(changed());
    assert_eq!(loads(&link), 0);
    let stored = state.settings.clone();
    state.apply(crate::model::Reply::Settings(Ok(Box::new(stored))));

    // A change from elsewhere (a restore, a sync download) is read back.
    state.apply(changed());
    assert_eq!(loads(&link), 1);
}

/// Records one take, so the database holds a session to back up.
fn record_one_take(runtime: &mut Runtime<State>) {
    frame_until(runtime, |state| {
        state.llm_ready()
            && state
                .practice
                .as_ref()
                .is_some_and(|practice| !practice.prompt.id.is_empty())
    });
    press_space(runtime);
    frame_until(runtime, State::recording);
    press_space(runtime);
    frame_until(runtime, |state| {
        state.practice.as_ref().is_some_and(|practice| {
            practice.phase == PracticePhase::Idle && practice.attempts.len() == 1
        })
    });
}

#[test]
fn a_backup_exported_in_settings_restores_on_another_device() {
    use crate::data::{Outcome, RestoreStep};
    use rune::FileDialogKind;

    let folder = std::env::temp_dir().join(format!("onspot-rune-backup-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let backup = folder.join("backup.sqlite");

    // One device: a take and a changed setting, then Export.
    let mut first = practice_runtime();
    record_one_take(&mut first);
    first.update(|state, _| state.change_setting("level", serde_json::Value::from("C1")));
    press_key(&mut first, Screen::Settings.key());
    press_revealed(&mut first, "export-database");
    let (kind, options) = first.file_dialog().expect("a Save dialog");
    assert_eq!(kind, FileDialogKind::Save);
    assert!(
        options
            .file_name
            .as_deref()
            .is_some_and(|name| name.starts_with("onspot-backup-") && name.ends_with(".sqlite")),
        "the dialog suggests the core's backup name: {:?}",
        options.file_name
    );
    first.resolve_file_dialog(Some(backup.clone())).unwrap();
    frame_until(&mut first, |state| state.data.backup.outcome.is_some());
    assert!(
        matches!(&first.state.data.backup.outcome, Some(Outcome::Done(words)) if words.starts_with("Saved ")),
        "{:?}",
        first.state.data.backup.outcome
    );
    let written = std::fs::read(&backup).expect("the backup file");
    assert!(written.starts_with(b"SQLite format 3\0"));

    // Another device: Restore asks first, then replaces everything.
    let mut second = runtime();
    press_key(&mut second, Screen::Settings.key());
    press_revealed(&mut second, "restore-database");
    assert_eq!(
        second.file_dialog().map(|(kind, _)| kind),
        Some(FileDialogKind::Open)
    );
    second.resolve_file_dialog(Some(backup)).unwrap();
    frame_until(
        &mut second,
        |state| matches!(&state.data.restore.step, RestoreStep::Staged { file_name } if file_name == "backup.sqlite"),
    );
    assert_eq!(
        second.state.settings.level, "B1",
        "nothing changes before confirming"
    );

    press_revealed(&mut second, "restore-confirm");
    frame_until(&mut second, |state| state.data.restore.outcome.is_some());
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(
        second.state.data.restore.outcome,
        Some(Outcome::Done(String::from("Restored 1 session and 1 take")))
    );

    // Everything on screen is read again from the restored data.
    frame_until(&mut second, |state| state.settings.level == "C1");
    frame_until(&mut second, |state| {
        state
            .practice
            .as_ref()
            .is_some_and(|practice| practice.attempts.len() == 1)
    });
    frame_until(
        &mut second,
        |state| matches!(&state.history, Loaded::Ready(entries) if entries.len() == 1),
    );
}

#[test]
fn a_cancelled_dialog_or_a_wrong_file_leaves_the_data_alone() {
    use crate::data::{BackupStep, Outcome, RestoreStep};

    let folder =
        std::env::temp_dir().join(format!("onspot-rune-not-backup-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let not_a_backup = folder.join("notes.sqlite");
    std::fs::write(&not_a_backup, b"plain text, not SQLite").unwrap();

    let mut runtime = runtime();
    press_key(&mut runtime, Screen::Settings.key());

    press_revealed(&mut runtime, "export-database");
    runtime.resolve_file_dialog(None).unwrap();
    runtime.frame(0.0);
    assert_eq!(runtime.state.data.backup.step, BackupStep::Idle);
    assert_eq!(runtime.state.data.backup.outcome, None);

    press_revealed(&mut runtime, "restore-database");
    runtime.resolve_file_dialog(Some(not_a_backup)).unwrap();
    frame_until(&mut runtime, |state| state.data.restore.outcome.is_some());
    let _ = std::fs::remove_dir_all(&folder);

    assert_eq!(runtime.state.data.restore.step, RestoreStep::Idle);
    let Some(Outcome::Failed(error)) = &runtime.state.data.restore.outcome else {
        panic!(
            "expected a failure: {:?}",
            runtime.state.data.restore.outcome
        );
    };
    assert_eq!(error.code, "restore.not_sqlite");
}

std::thread_local! {
    /// The WebDAV folder the next [`webdav_runtime`] boots against (`init`
    /// is a plain `fn`, so it cannot capture one).
    static NEXT_WEBDAV_FOLDER: std::cell::RefCell<Option<Arc<FakeWebdav>>> =
        const { std::cell::RefCell::new(None) };
}

/// A device over fake hardware whose HTTP reaches `folder`, with the
/// folder's login stored. Devices booted on one folder sync with each other.
fn webdav_runtime(folder: &Arc<FakeWebdav>) -> Runtime<State> {
    NEXT_WEBDAV_FOLDER.with(|next| *next.borrow_mut() = Some(folder.clone()));
    let mut spec = spec();
    spec.init = || {
        let folder = NEXT_WEBDAV_FOLDER
            .with(|next| next.borrow_mut().take())
            .expect("a folder for this device");
        let (client, snapshot) = core_host::boot_with(
            &DatabaseLocation::InMemory,
            fake_engines_with_webdav(folder),
        )
        .expect("boot");
        State::booted(client, snapshot)
    };
    let mut runtime = App::new(spec).headless_runtime(WINDOW_SIZE, Env::new(false, 1.0));
    runtime.frame(0.0);
    runtime
}

/// Points Settings → Cloud sync at the WebDAV folder and tests the login.
fn connect_webdav(runtime: &mut Runtime<State>) {
    use crate::data::sync::WEBDAV;

    press_key(runtime, Screen::Settings.key());
    runtime.update(|state, _| {
        state.change_setting("webdavUrl", Value::from("https://dav.example.com/files"));
        state.change_setting("webdavPath", Value::from("/onspot/onspot.sqlite"));
        state.choose_sync_provider(WEBDAV);
    });
    frame_until(runtime, |state| {
        state.settings.sync_provider == WEBDAV && state.settings_writes_in_flight == 0
    });
    // A filled-in folder and login count as connected (as in the Svelte
    // app); Test connection proves them.
    frame_until(runtime, |state| state.data.sync.account.is_some());

    press_revealed(runtime, "test-connection");
    frame_until(runtime, |state| !state.data.sync.busy());
    assert_eq!(
        runtime.state.data.sync.account.as_deref(),
        Some("dav.example.com"),
        "{:?}",
        runtime
            .state
            .data
            .sync
            .feedback_at(crate::data::sync::FeedbackPlace::Account)
    );
    assert!(runtime.state.data.sync.can_sync());
}

/// What the Sync now row said last.
fn sync_feedback(state: &State) -> Option<crate::data::Outcome> {
    state
        .data
        .sync
        .feedback_at(crate::data::sync::FeedbackPlace::Sync)
        .cloned()
}

#[test]
fn a_device_uploads_to_webdav_and_another_takes_the_cloud_copy_only_when_asked() {
    use crate::data::Outcome;

    let folder = Arc::new(FakeWebdav::new(Arc::new(FakeLlm::default())));

    // One device: a take and a changed setting, then the first Sync now
    // uploads (the folder is empty, so nothing is at risk).
    let mut first = webdav_runtime(&folder);
    record_one_take(&mut first);
    first.update(|state, _| state.change_setting("level", Value::from("C1")));
    connect_webdav(&mut first);
    press_revealed(&mut first, "sync-now");
    frame_until(&mut first, |state| sync_feedback(state).is_some());
    assert_eq!(
        sync_feedback(&first.state),
        Some(Outcome::Done(String::from("Backup uploaded to the cloud")))
    );
    frame_until(&mut first, |state| state.data.sync.last_synced_at.is_some());
    let uploaded = folder.backup().expect("the folder holds a backup");
    assert!(uploaded.starts_with(b"SQLite format 3\0"));

    // Another device with its own data: the cloud copy is never taken
    // without asking. Cancel leaves both copies alone.
    let mut second = webdav_runtime(&folder);
    connect_webdav(&mut second);
    press_revealed(&mut second, "sync-now");
    frame_until(&mut second, |state| state.data.sync.conflict.is_some());
    assert_eq!(second.state.settings.level, "B1");
    press_revealed(&mut second, "keep-both");
    assert_eq!(second.state.data.sync.conflict, None);
    assert_eq!(folder.backup(), Some(uploaded.clone()));

    // Asked again, the learner takes the cloud copy: everything is read again.
    press_revealed(&mut second, "sync-now");
    frame_until(&mut second, |state| state.data.sync.conflict.is_some());
    press_revealed(&mut second, "use-cloud-copy");
    frame_until(&mut second, |state| sync_feedback(state).is_some());
    assert_eq!(
        sync_feedback(&second.state),
        Some(Outcome::Done(String::from("Cloud backup restored")))
    );
    frame_until(&mut second, |state| state.settings.level == "C1");
    frame_until(
        &mut second,
        |state| matches!(&state.history, Loaded::Ready(entries) if entries.len() == 1),
    );
    assert_eq!(folder.backup(), Some(uploaded), "a download writes nothing");
}

#[test]
fn a_refused_webdav_login_asks_for_a_new_one_before_syncing() {
    use crate::data::Outcome;
    use crate::data::sync::{WEBDAV, WEBDAV_PASSWORD_SLOT};

    let folder = Arc::new(FakeWebdav::new(Arc::new(FakeLlm::default())));
    let mut runtime = webdav_runtime(&folder);
    press_key(&mut runtime, Screen::Settings.key());
    runtime.update(|state, _| {
        state.change_setting("webdavUrl", Value::from("https://dav.example.com/files"));
        state.choose_sync_provider(WEBDAV);
        state
            .key_drafts
            .entry(WEBDAV_PASSWORD_SLOT)
            .or_default()
            .text = String::from("not-the-password");
        state.save_key(WEBDAV_PASSWORD_SLOT);
    });
    frame_until(&mut runtime, |state| {
        state.settings.sync_provider == WEBDAV && state.settings_writes_in_flight == 0
    });

    press_revealed(&mut runtime, "test-connection");
    frame_until(&mut runtime, |state| !state.data.sync.busy());
    let feedback = runtime
        .state
        .data
        .sync
        .feedback_at(crate::data::sync::FeedbackPlace::Account)
        .cloned();
    assert!(
        matches!(&feedback, Some(Outcome::Failed(error)) if error.code == "sync.unauthorized"),
        "{feedback:?}"
    );
    assert_eq!(
        runtime.state.data.sync.sync_blocker(),
        Some("Test the connection first")
    );
    assert_eq!(folder.backup(), None);
}

#[test]
fn the_interface_scale_follows_the_keys_and_settings_and_zooms_the_view() {
    let mut runtime = runtime();
    let command = |typed: char| KeyEvent {
        key: Key::Command(typed),
        mods: Mods::default(),
    };

    // Ctrl/Cmd + = and - step by 5%; the view lays out at that zoom.
    runtime.key(command('='));
    runtime.key(command('='));
    runtime.key(command('-'));
    runtime.frame(0.0);
    assert!((runtime.state.device.ui_zoom() - 1.05).abs() < 1e-6);
    assert!((runtime.zoom() - 1.05).abs() < 1e-6);

    // A drag only previews; its end applies.
    runtime.update(|state, _| state.preview_ui_zoom(1.3));
    runtime.frame(0.0);
    assert!((runtime.zoom() - 1.05).abs() < 1e-6, "not while dragging");
    runtime.update(|state, _| state.set_ui_zoom(1.3));
    runtime.frame(0.0);
    assert_eq!(runtime.state.ui_zoom_preview, None);
    assert!((runtime.zoom() - 1.3).abs() < 1e-6);

    // Settings shows Reset while the scale is not 100%; it brings it back.
    // At 130% the window is 738 points wide, so the bar folds its navigation
    // into one menu.
    press_key(&mut runtime, "navigation-menu-trigger");
    press_key(&mut runtime, &format!("menu-{}", Screen::Settings.key()));
    assert_eq!(runtime.state.screen, Screen::Settings);
    press_revealed(&mut runtime, "ui-zoom-reset");
    assert!(runtime.state.device.ui_zoom_is_default());
    assert!(
        runtime.find("ui-zoom-reset").is_none(),
        "Reset goes at 100%"
    );

    // Ctrl/Cmd + 0 resets from anywhere too.
    runtime.key(command('='));
    runtime.key(command('0'));
    runtime.frame(0.0);
    assert!(runtime.state.device.ui_zoom_is_default());
}
