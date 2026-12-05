//! Audio: captura del micrófono y del sistema, remuestreo, niveles y WAV.

pub mod aec;
pub mod capture;
pub mod import;
pub mod level;
pub mod resample;
pub mod wav;

use serde::{Deserialize, Serialize};

/// Frecuencia de muestreo con la que trabajan el VAD y Parakeet.
pub const TARGET_SAMPLE_RATE: u32 = 16_000;

/// Fuente de audio. El micrófono es «Yo» y el audio del sistema es «Otros».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Mic,
    System,
}

impl Channel {
    pub const ALL: [Channel; 2] = [Channel::Mic, Channel::System];

    /// Identificador corto, usado en nombres de fichero e ids de segmento.
    pub fn as_str(&self) -> &'static str {
        match self {
            Channel::Mic => "mic",
            Channel::System => "system",
        }
    }

    /// Etiqueta que se muestra en la transcripción.
    pub fn speaker_label(&self) -> &'static str {
        match self {
            Channel::Mic => "Yo",
            Channel::System => "Otros",
        }
    }
}
