//! Eventos del núcleo hacia la interfaz (mitad «eventos» del contrato,
//! ver `docs/arquitectura.md`). Los tipos equivalentes en
//! TypeScript están en `src/types.ts`.

use serde::Serialize;

use crate::meetings::Segment;

/// Estado de la grabación (`RecordingStatus`).
pub const RECORDING_STATE: &str = "recording-state";
/// Niveles de audio de micro y sistema, ~10 veces por segundo (`AudioLevelEvent`).
pub const AUDIO_LEVEL: &str = "audio-level";
/// Frase nueva o actualizada: borrador o final (`TranscriptSegmentEvent`).
pub const TRANSCRIPT_SEGMENT: &str = "transcript-segment";
/// Un borrador cuya frase final resultó vacía (`SegmentRemovedEvent`).
pub const TRANSCRIPT_SEGMENT_REMOVED: &str = "transcript-segment-removed";
/// Notas en vivo actualizadas (`LiveNotesEvent`).
pub const LIVE_NOTES: &str = "live-notes";
/// Progreso de la generación de notas finales (`NotesStatusEvent`).
pub const NOTES_STATUS: &str = "notes-status";
/// Progreso de la descarga de modelos (`models::DownloadProgress`).
pub const MODEL_DOWNLOAD: &str = "model-download";
/// Estado del motor de transcripción (`EngineStatus`).
pub const ENGINE_STATUS: &str = "engine-status";
/// Aviso no bloqueante para mostrar al usuario (texto).
pub const APP_WARNING: &str = "app-warning";
/// La lista de reuniones ha cambiado (sin datos).
pub const MEETINGS_CHANGED: &str = "meetings-changed";
/// Mostrar una vista de la ventana, desde el menú del icono (`NavigateEvent`).
pub const NAVIGATE: &str = "navigate";
/// Progreso de «Importar audio» (`ImportProgressEvent`, D39).
pub const IMPORT_PROGRESS: &str = "import-progress";
/// Progreso de «Volver a transcribir» (`ImportProgressEvent`, con el nombre del
/// modelo en `file`, D40).
pub const RETRANSCRIBE_PROGRESS: &str = "retranscribe-progress";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportProgressEvent {
    /// Nombre del fichero que se importa.
    pub file: String,
    /// `decoding`, `transcribing`, `done` o `error`.
    pub stage: &'static str,
    /// De 0 a 1 mientras se transcribe.
    pub progress: f32,
    pub meeting_id: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigateEvent {
    /// `settings`, `meetings` o `meeting`.
    pub view: &'static str,
    pub meeting_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioLevelEvent {
    pub mic: f32,
    pub system: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptSegmentEvent {
    pub meeting_id: String,
    pub segment: Segment,
    pub is_final: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentRemovedEvent {
    pub meeting_id: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveNotesEvent {
    pub meeting_id: String,
    pub markdown: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotesStatusEvent {
    pub meeting_id: String,
    /// `generating`, `ready` o `error`.
    pub status: &'static str,
    pub error: Option<String>,
}
