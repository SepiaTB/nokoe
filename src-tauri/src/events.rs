//! Events from the core to the UI (the "events" half of the contract,
//! see `docs/architecture.md`). The equivalent TypeScript types
//! live in `src/types.ts`.

use serde::Serialize;

use crate::meetings::Segment;

/// Recording state (`RecordingStatus`).
pub const RECORDING_STATE: &str = "recording-state";
/// Mic and system audio levels, ~10 times per second (`AudioLevelEvent`).
pub const AUDIO_LEVEL: &str = "audio-level";
/// New or updated sentence: draft or final (`TranscriptSegmentEvent`).
pub const TRANSCRIPT_SEGMENT: &str = "transcript-segment";
/// A draft whose final sentence turned out empty (`SegmentRemovedEvent`).
pub const TRANSCRIPT_SEGMENT_REMOVED: &str = "transcript-segment-removed";
/// Live notes updated (`LiveNotesEvent`).
pub const LIVE_NOTES: &str = "live-notes";
/// Progress of the final notes generation (`NotesStatusEvent`).
pub const NOTES_STATUS: &str = "notes-status";
/// Model download progress (`models::DownloadProgress`).
pub const MODEL_DOWNLOAD: &str = "model-download";
/// A model download finished or failed (`ModelDownloadEndedEvent`).
pub const MODEL_DOWNLOAD_ENDED: &str = "model-download-ended";
/// Transcription engine state (`EngineStatus`).
pub const ENGINE_STATUS: &str = "engine-status";
/// Non-blocking warning to show the user (text).
pub const APP_WARNING: &str = "app-warning";
/// The meeting list has changed (no payload).
pub const MEETINGS_CHANGED: &str = "meetings-changed";
/// Show a view of the window, from the tray menu (`NavigateEvent`).
pub const NAVIGATE: &str = "navigate";
/// Progress of Import audio ("Importar audio") (`ImportProgressEvent`, D39).
pub const IMPORT_PROGRESS: &str = "import-progress";
/// Progress of Transcribe again ("Volver a transcribir") (`ImportProgressEvent`, with
/// the model name in `file`, D40).
pub const RETRANSCRIBE_PROGRESS: &str = "retranscribe-progress";

/// A quick note has been saved (`QuickNoteSavedEvent`, D59).
pub const QUICK_NOTE_SAVED: &str = "quick-note-saved";
/// What the meeting detection panel shows (`detection::Panel`, D64).
pub const DETECTION_PANEL: &str = "detection-panel";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickNoteSavedEvent {
    pub meeting_id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportProgressEvent {
    /// Name of the file being imported.
    pub file: String,
    /// `preparing` (fetching yt-dlp), `downloading` (the audio of a URL, D52),
    /// `decoding`, `transcribing`, `done` or `error`.
    pub stage: &'static str,
    /// From 0 to 1 while downloading or transcribing.
    pub progress: f32,
    pub meeting_id: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigateEvent {
    /// `settings`, `meetings`, `meeting`, `notes` or `note`.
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
    /// `generating`, `ready` or `error`.
    pub status: &'static str,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelDownloadEndedEvent {
    /// Why the download failed, the same text its command returns; `None` if it finished.
    pub error: Option<String>,
}

impl ModelDownloadEndedEvent {
    pub fn of(result: &anyhow::Result<()>) -> Self {
        Self { error: result.as_ref().err().map(|e| format!("{e:#}")) }
    }
}
