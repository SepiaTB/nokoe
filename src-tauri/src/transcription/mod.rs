//! Transcription: speech engine, phrase segmentation and echo detection.

pub mod echo;
pub mod corrections;
pub mod offline;
pub mod phantom;
pub mod segmenter;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod whisper;
pub mod worker;

use std::path::Path;

use anyhow::{anyhow, Result};
use transcribe_rs::onnx::parakeet::ParakeetModel;
use transcribe_rs::onnx::Quantization;
use transcribe_rs::{SpeechModel, TranscribeOptions};

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub use whisper::WhisperSpeechEngine;

/// Swappable transcription engine (decision D8).
///
/// Takes mono 16 kHz `f32` audio and returns the text.
pub trait SpeechEngine: Send {
    fn name(&self) -> &'static str;
    fn transcribe(&mut self, samples: &[f32]) -> Result<String>;
}

/// Parakeet TDT 0.6B v3 (int8, ONNX) through `transcribe-rs`.
pub struct ParakeetEngine {
    model: ParakeetModel,
}

impl ParakeetEngine {
    /// Loads the model from a directory containing `encoder-model.int8.onnx`,
    /// `decoder_joint-model.int8.onnx`, `nemo128.onnx` and `vocab.txt`.
    pub fn load(model_dir: &Path) -> Result<Self> {
        let model = ParakeetModel::load(model_dir, &Quantization::Int8)
            .map_err(|e| anyhow!(tr!("errors.parakeetLoad", error = e)))?;
        Ok(Self { model })
    }
}

impl SpeechEngine for ParakeetEngine {
    fn name(&self) -> &'static str {
        "Parakeet TDT v3"
    }

    fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
        let result = self
            .model
            .transcribe(samples, &TranscribeOptions::default())
            .map_err(|e| anyhow!(tr!("errors.transcriptionError", error = e)))?;
        Ok(result.text.trim().to_string())
    }
}

/// Phrases Whisper makes up on silence or noise: subtitle credits from its training
/// data. They are compared in lowercase and without trailing punctuation.
const WHISPER_HALLUCINATIONS: &[&str] = &[
    "subtítulos realizados por la comunidad de amara.org",
    "subtítulos por la comunidad de amara.org",
    "subtítols realitzats per la comunitat d'amara.org",
    "subtitles by the amara.org community",
    "gracias por ver el vídeo",
    "gracias por ver el video",
    "¡suscríbete",
    "suscríbete al canal",
    "thanks for watching",
    "thank you for watching",
    "gràcies per veure el vídeo",
];

/// Cleans up Whisper's output: removes sound tags ("[Música]", "(risas)") and the
/// known made-up phrases.
pub fn clean_whisper_text(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let folded = out.to_lowercase();
    let folded = folded.trim_end_matches(['.', '!', '¡', ' ']);
    if WHISPER_HALLUCINATIONS.iter().any(|h| folded.contains(h)) {
        return String::new();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whisper_sound_tags_and_known_hallucinations_are_removed() {
        assert_eq!(clean_whisper_text(" [Música] Bon dia a tothom. "), "Bon dia a tothom.");
        assert_eq!(clean_whisper_text("Vale (risas) seguimos"), "Vale seguimos");
        assert_eq!(clean_whisper_text("Subtítulos realizados por la comunidad de Amara.org"), "");
        assert_eq!(clean_whisper_text("¡Gracias por ver el vídeo!"), "");
        assert_eq!(clean_whisper_text("[MÚSICA]"), "");
        assert_eq!(clean_whisper_text("Gracias, Laura."), "Gracias, Laura.");
    }
}
