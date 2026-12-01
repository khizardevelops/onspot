// SPDX-License-Identifier: AGPL-3.0-or-later

//! The shared player, through rodio (cpal).
//!
//! The output stream lives on one thread of its own (a cpal stream is not
//! `Send` on every platform) and opens the first time a clip plays, so a
//! headless run or a test never touches a sound device. A newer clip stops
//! the one playing, as the port asks.

use std::io::Cursor;
use std::sync::mpsc;
use std::sync::{Mutex, PoisonError};
use std::thread;

use async_trait::async_trait;
use onspot_ports::{AudioPlayback, CoreError, PlaybackRequest};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

/// The code for a clip that could not be played.
const PLAYBACK_FAILED: &str = "speech.playback_failed";

enum Command {
    Play {
        bytes: Vec<u8>,
        started: mpsc::Sender<Result<(), CoreError>>,
    },
    Stop,
}

/// Plays clips on the default output device.
pub struct SpeakerPlayback {
    commands: Mutex<mpsc::Sender<Command>>,
}

impl SpeakerPlayback {
    pub fn new() -> Result<Self, CoreError> {
        let (sender, receiver) = mpsc::channel();
        thread::Builder::new()
            .name(String::from("onspot-speakers"))
            .spawn(move || serve(&receiver))
            .map_err(|error| CoreError::new(PLAYBACK_FAILED, error.to_string()))?;
        Ok(Self {
            commands: Mutex::new(sender),
        })
    }

    fn send(&self, command: Command) -> Result<(), CoreError> {
        self.commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(command)
            .map_err(|_| CoreError::new(PLAYBACK_FAILED, "the speaker thread has stopped"))
    }
}

#[async_trait]
impl AudioPlayback for SpeakerPlayback {
    /// Native output needs no user gesture.
    fn prime(&self) {}

    async fn play(&self, request: PlaybackRequest) -> Result<(), CoreError> {
        let (started, outcome) = mpsc::channel();
        self.send(Command::Play {
            bytes: request.clip.bytes,
            started,
        })?;
        outcome
            .recv()
            .map_err(|_| CoreError::new(PLAYBACK_FAILED, "the speaker thread has stopped"))?
    }

    fn stop(&self) {
        let _ = self.send(Command::Stop);
    }
}

/// The speaker thread: opens the device on the first clip and plays each
/// clip in place of the last.
fn serve(commands: &mpsc::Receiver<Command>) {
    let mut output: Option<(MixerDeviceSink, Player)> = None;
    for command in commands {
        match command {
            Command::Play { bytes, started } => {
                let _ = started.send(play(&mut output, bytes));
            }
            Command::Stop => {
                if let Some((_, player)) = &output {
                    player.clear();
                }
            }
        }
    }
}

fn play(output: &mut Option<(MixerDeviceSink, Player)>, bytes: Vec<u8>) -> Result<(), CoreError> {
    let clip = Decoder::new(Cursor::new(bytes))
        .map_err(|error| CoreError::new(PLAYBACK_FAILED, error.to_string()))?;
    if output.is_none() {
        let sink = DeviceSinkBuilder::open_default_sink()
            .map_err(|error| CoreError::new("speech.playback_unavailable", error.to_string()))?;
        let player = Player::connect_new(sink.mixer());
        *output = Some((sink, player));
    }
    let (_, player) = output.as_ref().expect("opened above");
    player.clear();
    player.append(clip);
    player.play();
    Ok(())
}
