// SPDX-License-Identifier: AGPL-3.0-or-later

//! R1's read-back harness: a French Supertonic voice on the native engine.
//!
//!   cargo run --release -p onspot-rune-driver --example speak -- out.wav [voice-id]
//!
//! Writes the clip instead of playing it (test runs never make sound), then
//! checks it decodes, lasts about as long as the sentence needs and is not
//! silent. The shared model downloads once into the Tauri app's models folder.

use std::time::Instant;

use onspot_ports::CancelToken;
use onspot_rune_driver::speech::{SupertonicTts, files, pcm, supertonic};

/// A sentence a learner would hear read back.
const SENTENCE: &str = "Le week-end dernier, je suis allé à la montagne avec mes amis.";

/// The default French Supertonic voice for this check.
const DEFAULT_VOICE: &str = "supertonic-fr-f1";

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args
        .next()
        .unwrap_or_else(|| String::from("supertonic-fr.wav"));
    let voice_id = args.next().unwrap_or_else(|| String::from(DEFAULT_VOICE));

    let folder = files::models_dir().join("supertonic");
    let reused = folder.is_dir();
    let voice = supertonic::resolve_voice("fr", &voice_id).expect("French has Supertonic voices");
    let engine = SupertonicTts::default();

    let started = Instant::now();
    let (samples, rate) = engine
        .speak(SENTENCE, &voice, 1.0, &CancelToken::new())
        .expect("speak");
    let seconds = started.elapsed().as_secs_f64();
    let bytes = pcm::encode_wav(&samples, rate).expect("encode");
    std::fs::write(&out, &bytes).expect("write the clip");

    let (decoded, decoded_rate) = pcm::decode(bytes).expect("the clip decodes");
    let duration = decoded.len() as f64 / f64::from(decoded_rate);
    let level = pcm::meter_level(&decoded);
    println!(
        "{voice_id}: {duration:.2} s at {decoded_rate} Hz, level {level:.2}, made in {seconds:.2} s \
         (model {}), wrote {out}",
        if reused { "reused" } else { "downloaded" }
    );

    // About 3.5 s for this sentence at the catalog's speed; a broken model is silent or truncated.
    assert!(
        (2.0..8.0).contains(&duration),
        "unexpected duration {duration:.2} s"
    );
    assert!(
        level > 0.3,
        "the clip is too quiet to be speech ({level:.2})"
    );
}
