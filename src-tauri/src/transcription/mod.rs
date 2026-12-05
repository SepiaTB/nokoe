//! Transcripción: motor de voz, segmentación por frases y detección de eco.

pub mod echo;
pub mod offline;
pub mod phantom;
pub mod segmenter;
pub mod worker;

use std::path::Path;

use anyhow::{anyhow, Result};
use transcribe_rs::onnx::parakeet::ParakeetModel;
use transcribe_rs::onnx::Quantization;
use transcribe_rs::{SpeechModel, TranscribeOptions};

/// Motor de transcripción intercambiable (decisión D8).
///
/// Recibe audio mono a 16 kHz en `f32` y devuelve el texto.
pub trait SpeechEngine: Send {
    fn name(&self) -> &'static str;
    fn transcribe(&mut self, samples: &[f32]) -> Result<String>;
}

/// Parakeet TDT 0.6B v3 (int8, ONNX) a través de `transcribe-rs`.
pub struct ParakeetEngine {
    model: ParakeetModel,
}

impl ParakeetEngine {
    /// Carga el modelo desde un directorio con `encoder-model.int8.onnx`,
    /// `decoder_joint-model.int8.onnx`, `nemo128.onnx` y `vocab.txt`.
    pub fn load(model_dir: &Path) -> Result<Self> {
        let model = ParakeetModel::load(model_dir, &Quantization::Int8)
            .map_err(|e| anyhow!("No se pudo cargar Parakeet: {e}"))?;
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
            .map_err(|e| anyhow!("Error de transcripción: {e}"))?;
        Ok(result.text.trim().to_string())
    }
}

/// Whisper con whisper.cpp y la GPU del Mac (D40), para catalán y otros idiomas que
/// Parakeet no sabe. De momento solo en macOS.
#[cfg(target_os = "macos")]
pub struct WhisperSpeechEngine {
    engine: transcribe_rs::whisper_cpp::WhisperEngine,
    /// Código del idioma («ca», «es»…) o `None` para que lo detecte.
    language: Option<String>,
}

#[cfg(target_os = "macos")]
impl WhisperSpeechEngine {
    pub fn load(model_file: &Path, language: Option<String>) -> Result<Self> {
        let engine = transcribe_rs::whisper_cpp::WhisperEngine::load(model_file)
            .map_err(|e| anyhow!("No se pudo cargar Whisper: {e}"))?;
        Ok(Self { engine, language })
    }
}

#[cfg(target_os = "macos")]
impl SpeechEngine for WhisperSpeechEngine {
    fn name(&self) -> &'static str {
        "Whisper"
    }

    fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
        // Whisper necesita al menos un segundo de audio: las frases más cortas se
        // completan con silencio.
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
            .map_err(|e| anyhow!("Error de transcripción: {e}"))?;
        Ok(clean_whisper_text(&result.text))
    }
}

/// Un segundo y una décima a 16 kHz.
#[cfg(target_os = "macos")]
const MIN_WHISPER_SAMPLES: usize = 17_600;

/// Frases que Whisper se inventa con silencio o ruido: créditos de subtítulos de sus
/// datos de entrenamiento. Se comparan en minúsculas y sin puntuación final.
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

/// Limpia lo que devuelve Whisper: quita las etiquetas de sonido («[Música]»,
/// «(risas)») y las frases inventadas conocidas.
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
