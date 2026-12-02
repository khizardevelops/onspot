// SPDX-License-Identifier: AGPL-3.0-or-later

//! Desktop speech (R1): the practice ports a native driver implements.
//!
//! The Tauri plugin is the only native speech today (ADR-013 makes engines a
//! per-driver concern); this module gives the Rune driver its own, behind the
//! same `onspot-ports` traits:
//!
//! - [`WhisperStt`]: whisper.cpp with the plugin's weights and folder.
//! - [`SupertonicTts`]: Supertonic 3 on native sherpa-onnx, the web's model files.
//! - [`MicrophoneCapture`] and [`SpeakerPlayback`]: rodio (cpal) for the devices.
//!
//! Mobile keeps the plugin and the web keeps its WASM engines; nothing else changes.

pub mod files;
pub mod language_data;
pub mod microphone;
pub mod pcm;
pub mod speakers;
pub mod supertonic;
pub mod whisper;

pub use microphone::MicrophoneCapture;
pub use speakers::SpeakerPlayback;
pub use supertonic::SupertonicTts;
pub use whisper::WhisperStt;
