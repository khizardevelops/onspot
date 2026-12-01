// SPDX-License-Identifier: AGPL-3.0-or-later

//! R1's speech-to-text harness: the French `eval/` clips through the native
//! Whisper engine, scored as the web's `stt-bench` scores them.
//!
//!   cargo run --release -p onspot-rune-driver --example transcribe -- ../../eval
//!
//! Each clip folder holds one `.mp3` and its `transcript.txt`. The model is the
//! shared `ggml-small-q5_1.bin` in the Tauri app's models folder, downloaded
//! once if missing. Aggregate WER is total errors / total words, never a mean
//! of per-clip rates (`docs/benchmarks/stt.md`).

use std::path::{Path, PathBuf};
use std::time::Instant;

use onspot_ports::CancelToken;
use onspot_rune_driver::speech::{WhisperStt, files, pcm, whisper};
use unicode_normalization::UnicodeNormalization;

/// The published native result this run is held to (plugin, 2026-10-04).
const REFERENCE_AGGREGATE_WER: f64 = 5.8;

/// How far above the reference a run may land and still pass (two words of 345).
const TOLERANCE_POINTS: f64 = 0.6;

fn main() {
    let root = std::env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("eval"), PathBuf::from);
    let (model, code) = whisper::model_for("fr").expect("French has a local model");
    let reused = model.path.is_file();
    files::ensure(&model, &CancelToken::new(), |received, total| {
        eprint!(
            "\rdownloading {:.0}/{:.0} MB",
            received as f64 / 1e6,
            total as f64 / 1e6
        );
    })
    .expect("the model downloads");
    println!(
        "model: {} ({})",
        model.path.display(),
        if reused { "reused" } else { "downloaded" }
    );

    let engine = WhisperStt::default();
    let (mut errors, mut words) = (0usize, 0usize);
    for clip in clip_folders(&root) {
        let (audio, reference) = clip_files(&clip);
        let (samples, rate) =
            pcm::decode(std::fs::read(&audio).expect("read clip")).expect("decode clip");
        let pcm16k = pcm::resample(&samples, rate, pcm::WHISPER_RATE).expect("resample");
        let duration = pcm16k.len() as f64 / f64::from(pcm::WHISPER_RATE);

        let started = Instant::now();
        let text = engine
            .transcribe_pcm(&model.path, &pcm16k, &code)
            .expect("transcribe");
        let seconds = started.elapsed().as_secs_f64();

        let reference_words =
            normalise(&std::fs::read_to_string(&reference).expect("read transcript"));
        let heard_words = normalise(&text);
        let distance = edit_distance(&reference_words, &heard_words);
        errors += distance;
        words += reference_words.len();
        println!(
            "{}: WER {:.1}% ({distance}/{}), rtf {:.2}",
            clip.file_name().unwrap_or_default().to_string_lossy(),
            percent(distance, reference_words.len()),
            reference_words.len(),
            seconds / duration
        );
    }

    let aggregate = percent(errors, words);
    println!(
        "aggregate WER {aggregate:.1}% ({errors}/{words}); reference {REFERENCE_AGGREGATE_WER}%"
    );
    if aggregate > REFERENCE_AGGREGATE_WER + TOLERANCE_POINTS {
        eprintln!("FAIL: more than {TOLERANCE_POINTS} points above the native reference");
        std::process::exit(1);
    }
}

fn clip_folders(root: &Path) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = std::fs::read_dir(root)
        .expect("read the eval folder")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.join("transcript.txt").is_file())
        .collect();
    folders.sort();
    folders
}

fn clip_files(folder: &Path) -> (PathBuf, PathBuf) {
    let audio = std::fs::read_dir(folder)
        .expect("read a clip folder")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| path.extension().is_some_and(|extension| extension == "mp3"))
        .expect("each clip folder has an mp3");
    (audio, folder.join("transcript.txt"))
}

/// `normalizeFrenchText` from `drivers/mobile/app/lib/utils/metrics.ts`, word for word.
fn normalise(text: &str) -> Vec<String> {
    let folded: String = text
        .chars()
        .map(|c| {
            if matches!(c, '\u{2018}' | '\u{2019}' | '\u{02BC}' | '\u{00B4}' | '`') {
                '\''
            } else {
                c
            }
        })
        .collect::<String>()
        .to_lowercase()
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '\'' || c.is_whitespace() {
                c
            } else {
                ' '
            }
        })
        .collect();
    folded.split_whitespace().map(str::to_owned).collect()
}

fn edit_distance(reference: &[String], heard: &[String]) -> usize {
    let mut previous: Vec<usize> = (0..=heard.len()).collect();
    for (row, reference_word) in reference.iter().enumerate() {
        let mut current = vec![row + 1; heard.len() + 1];
        for (column, heard_word) in heard.iter().enumerate() {
            current[column + 1] = if reference_word == heard_word {
                previous[column]
            } else {
                1 + previous[column]
                    .min(previous[column + 1])
                    .min(current[column])
            };
        }
        previous = current;
    }
    previous[heard.len()]
}

fn percent(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 / whole as f64 * 100.0
    }
}
