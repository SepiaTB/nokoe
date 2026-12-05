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
