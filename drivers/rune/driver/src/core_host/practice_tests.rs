// SPDX-License-Identifier: AGPL-3.0-or-later

//! A whole take through the real core and the driver's host, with fake
//! devices: the core's practice loop asks the host for the microphone and the
//! recognizer over `HostRequest`, and the host answers on its own threads
//! while the core thread waits. No microphone opens and nothing goes online.

use std::sync::Arc;
use std::time::{Duration, Instant};

use onspot_app::{PracticePhase, PracticeSnapshot};
use onspot_bridge::practice::{
    PRACTICE_NEW_SESSION, PRACTICE_NEXT_PROMPT, PRACTICE_START_RECORDING, PRACTICE_STOP_AND_ANALYZE,
};
use serde_json::Value;

use crate::core_host::{CoreClient, DatabaseLocation, Reply, Request, boot_with};
use crate::host::fakes::{CORRECTED, FakeLlm, SPOKEN, fake_engines};

/// Sends `request` and waits for the practice snapshot it answers with.
fn practice(client: &CoreClient, request: Request) -> PracticeSnapshot {
    client.send(request);
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        for reply in client.drain() {
            match reply {
                Reply::Practice(Ok(snapshot)) => return *snapshot,
                Reply::Practice(Err(error)) => panic!("practice failed: {error}"),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the practice command did not answer within 20 s");
}

fn command(name: &'static str) -> Request {
    Request::Practice {
        command: name,
        payload: Value::Null,
    }
}

#[test]
fn a_take_is_recorded_transcribed_judged_and_saved_through_the_host() {
    let llm = Arc::new(FakeLlm::default());
    let engines = fake_engines(llm.clone(), Some("gsk_test_key"));
    let (client, snapshot) = boot_with(&DatabaseLocation::InMemory, engines).expect("boot");

    let configured = practice(
        &client,
        Request::ConfigurePractice(Box::new(snapshot.settings)),
    );
    assert_eq!(configured.phase, PracticePhase::Idle);

    let prompted = practice(&client, command(PRACTICE_NEXT_PROMPT));
    assert!(
        !prompted.prompt.text.is_empty(),
        "a catalogue prompt is chosen without an LLM"
    );

    let recording = practice(&client, command(PRACTICE_START_RECORDING));
    assert_eq!(recording.phase, PracticePhase::Recording);

    let analysed = practice(&client, command(PRACTICE_STOP_AND_ANALYZE));
    assert_eq!(analysed.error, None);
    let take = analysed.attempts.last().expect("the take is saved");
    assert_eq!(take.attempt.transcript, SPOKEN);
    assert_eq!(take.attempt.corrected_text.as_deref(), Some(CORRECTED));

    // The key rode in the request's header, added by the host; the core never had it.
    let sent = llm.sent.lock().unwrap();
    let judged = sent
        .iter()
        .find(|request| request.body.contains(SPOKEN))
        .expect("the take was judged");
    assert_eq!(
        judged.headers.get("Authorization").map(String::as_str),
        Some("Bearer gsk_test_key")
    );
    assert!(!judged.body.contains("gsk_test_key"));
}

#[test]
fn without_an_llm_key_the_loop_says_it_is_not_configured() {
    let llm = Arc::new(FakeLlm::default());
    let (client, _) =
        boot_with(&DatabaseLocation::InMemory, fake_engines(llm, None)).expect("boot");

    let configured = practice(&client, Request::ConfigurePractice(Box::default()));

    assert_eq!(configured.phase, PracticePhase::Idle);
}

#[test]
fn starting_again_reopens_the_latest_session_in_the_same_languages() {
    let llm = Arc::new(FakeLlm::default());
    let (client, snapshot) = boot_with(
        &DatabaseLocation::InMemory,
        fake_engines(llm, Some("gsk_test")),
    )
    .expect("boot");
    let settings = snapshot.settings;
    practice(&client, Request::StartPractice(Box::new(settings.clone())));
    practice(&client, command(PRACTICE_START_RECORDING));
    let saved = practice(&client, command(PRACTICE_STOP_AND_ANALYZE));
    let session = saved.session_id.clone().expect("the take opened a session");

    practice(&client, command(PRACTICE_NEW_SESSION));
    let resumed = practice(&client, Request::StartPractice(Box::new(settings)));

    assert_eq!(resumed.session_id.as_deref(), Some(session.as_str()));
    assert_eq!(resumed.attempts.len(), 1);
    assert!(!resumed.prompt.id.is_empty());
}
