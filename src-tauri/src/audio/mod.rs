//! Audio: microphone and system capture, resampling, levels and WAV.

pub mod aec;
pub mod capture;
pub mod check;
pub mod import;
pub mod level;
pub mod resample;
pub mod wav;

use serde::{Deserialize, Serialize};

/// Sample rate used by the VAD and Parakeet.
pub const TARGET_SAMPLE_RATE: u32 = 16_000;

/// Audio source. The microphone is "Me" ("Yo") and system audio is "Others" ("Otros").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Mic,
    System,
}

impl Channel {
    pub const ALL: [Channel; 2] = [Channel::Mic, Channel::System];

    /// Short identifier, used in file names and segment ids.
    pub fn as_str(&self) -> &'static str {
        match self {
            Channel::Mic => "mic",
            Channel::System => "system",
        }
    }

    /// Label shown in the transcript.
    pub fn speaker_label(&self) -> &'static str {
        match self {
            Channel::Mic => "Yo",
            Channel::System => "Otros",
        }
    }
}
