//! Transcription: speech engine, phrase segmentation and echo detection.

pub mod echo;
pub mod corrections;
pub mod offline;
pub mod phantom;
pub mod segmenter;
pub mod worker;

use std::path::Path;

use anyhow::{anyhow, Result};
use transcribe_rs::onnx::parakeet::ParakeetModel;
use transcribe_rs::onnx::Quantization;
use transcribe_rs::{SpeechModel, TranscribeOptions};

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

/// Whisper with whisper.cpp (D40), for Catalan and other languages Parakeet doesn't
/// know. It uses the GPU (Metal) on macOS and the CPU on Windows.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub struct WhisperSpeechEngine {
    engine: transcribe_rs::whisper_cpp::WhisperEngine,
    /// Language code ("ca", "es"...) or `None` to auto-detect it.
    language: Option<String>,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
impl WhisperSpeechEngine {
    pub fn load(model_file: &Path, language: Option<String>) -> Result<Self> {
        let engine = transcribe_rs::whisper_cpp::WhisperEngine::load(model_file)
            .map_err(|e| anyhow!(tr!("errors.whisperLoad", error = e)))?;
        Ok(Self { engine, language })
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
impl SpeechEngine for WhisperSpeechEngine {
    fn name(&self) -> &'static str {
        "Whisper"
    }

    fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
        // Whisper needs at least one second of audio: shorter phrases are padded
        // with silence.
        let padded;
        let input = if samples.len() < MIN_WHISPER_SAMPLES {
            padded = [samples, &vec![0.0; MIN_WHISPER_SAMPLES - samples.len()]].concat();
            &padded[..]
        } else {
            samples
        };
        let params = transcribe_rs::whisper_cpp::WhisperInferenceParams {
            language: self.language.clone(),
            ..Default::default()
        };
        let result = self
            .engine
            .transcribe_with(input, &params)
            .map_err(|e| anyhow!(tr!("errors.transcriptionError", error = e)))?;
        Ok(clean_whisper_text(&result.text))
    }
}

/// 1.1 seconds at 16 kHz.
#[cfg(any(target_os = "macos", target_os = "windows"))]
const MIN_WHISPER_SAMPLES: usize = 17_600;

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
