//! Global app state and the actions that change it (loading the engine,
//! starting and stopping recordings, generating notes). The commands and the menu
//! bar icon call these functions.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use anyhow::{anyhow, Result};
use chrono::Local;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::audio::{Channel, TARGET_SAMPLE_RATE};
use crate::events::{self, NotesStatusEvent, QuickNoteSavedEvent};
use crate::meetings::{MeetingKind, MeetingMeta, MeetingStore};
use crate::models;
use crate::notes::{prompts, providers, templates};
use crate::session::{RecordingSession, SessionInfo};
use crate::settings::Settings;
use crate::shell;
use crate::transcription::worker::{self, EngineHandle};
use crate::transcription::ParakeetEngine;

pub enum EngineState {
    NotLoaded,
    Loading,
    Ready(EngineHandle),
    Failed(String),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    /// `not-loaded`, `loading`, `ready` or `error`.
    pub state: &'static str,
    pub engine_name: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingStatus {
    /// `idle`, `recording` or `stopping`.
    pub state: &'static str,
    pub session: Option<SessionInfo>,
    /// A quick note taken from the recording in progress is open (D59).
    pub quick_note: Option<QuickNoteMark>,
}

/// Where a quick note taken from a recording in progress started (D59).
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuickNoteMark {
    /// Milliseconds into the recording, on the clock of the transcript segments.
    pub start_ms: u64,
    pub started_at: chrono::DateTime<Local>,
}

/// What the quick note button or shortcut did (D59).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickNoteOutcome {
    /// `started` (its own recording), `marked` (the start of a fragment of the
    /// recording in progress) or `saved` (the note exists; its sentences are in).
    pub action: &'static str,
    pub meeting_id: Option<String>,
}

/// How long to wait, when a quick note ends, for the sentence being said to become final.
const QUICK_NOTE_TAIL: std::time::Duration = std::time::Duration::from_millis(1_500);
/// How long quitting waits for the transcription threads to free their models.
const EXIT_ENGINE_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

pub struct AppState {
    pub models_dir: PathBuf,
    pub settings_path: PathBuf,
    pub store: MeetingStore,
    pub settings: Mutex<Settings>,
    pub engine: Mutex<EngineState>,
    /// Model and language of the loaded engine (D40).
    pub loaded_model: Mutex<Option<(String, String)>>,
    /// The engine `retranscribe_meeting` loaded for another model, while it runs, so
    /// quitting can free it too. It is `Loading` from before the model loads, so quitting
    /// also waits for a model that is still loading, and `NotLoaded` when there is none.
    pub temporary_engine: Mutex<EngineState>,
    pub recording: Mutex<Option<RecordingSession>>,
    pub stopping: Mutex<Option<SessionInfo>>,
    /// Start of the quick note being taken from the recording in progress (D59).
    pub quick_mark: Mutex<Option<QuickNoteMark>>,
    pub downloading: AtomicBool,
    /// An audio import is in progress (D39): one at a time.
    pub importing: AtomicBool,
    /// The setup's sound test has the sources open (D84): one at a time, and no
    /// recording starts until it ends. See `begin_sound_test`.
    pub testing_audio: AtomicBool,
    pub notes_jobs: Mutex<HashSet<String>>,
    /// Meetings in the steps that follow a recording or an import (voices, then
    /// notes), with the step they are in, so a view that opens late knows.
    pub after_jobs: Mutex<HashMap<String, &'static str>>,
}

impl AppState {
    pub fn new(data_dir: PathBuf, config_dir: PathBuf) -> Self {
        let settings_path = crate::settings::settings_path(&config_dir);
        let models_dir = data_dir.join("models");
        let meetings_dir = data_dir.join("meetings");
        let settings = load_settings(&settings_path, &models_dir, &meetings_dir);
        crate::i18n::set_language(&settings.app_language);
        Self {
            models_dir,
            settings_path,
            store: MeetingStore::new(meetings_dir),
            settings: Mutex::new(settings),
            engine: Mutex::new(EngineState::NotLoaded),
            loaded_model: Mutex::new(None),
            temporary_engine: Mutex::new(EngineState::NotLoaded),
            recording: Mutex::new(None),
            stopping: Mutex::new(None),
            quick_mark: Mutex::new(None),
            downloading: AtomicBool::new(false),
            importing: AtomicBool::new(false),
            testing_audio: AtomicBool::new(false),
            notes_jobs: Mutex::new(HashSet::new()),
            after_jobs: Mutex::new(HashMap::new()),
        }
    }

    pub fn engine_status(&self) -> EngineStatus {
        match &*self.engine.lock().unwrap() {
            EngineState::NotLoaded => EngineStatus {
                state: "not-loaded",
                engine_name: None,
                error: None,
            },
            EngineState::Loading => EngineStatus {
                state: "loading",
                engine_name: None,
                error: None,
            },
            EngineState::Ready(h) => EngineStatus {
                state: "ready",
                engine_name: Some(h.engine_name.to_string()),
                error: None,
            },
            EngineState::Failed(e) => EngineStatus {
                state: "error",
                engine_name: None,
                error: Some(e.clone()),
            },
        }
    }

    /// What `get_model_status` returns: the models on disk for the chosen model
    /// (`models::status_for`) and whether a model download is running, so a view that
    /// did not start it can follow it, such as the Recording view when the setup ends
    /// before its download does (D84).
    pub fn model_status(&self) -> models::ModelStatus {
        let model = self.settings.lock().unwrap().speech_model.clone();
        let mut status = models::status_for(&self.models_dir, &model);
        status.downloading = self.downloading.load(Ordering::SeqCst);
        status
    }

    pub fn recording_status(&self) -> RecordingStatus {
        if let Some(session) = self.recording.lock().unwrap().as_ref() {
            return RecordingStatus {
                state: "recording",
                session: Some(session.info.clone()),
                quick_note: self.quick_mark.lock().unwrap().clone(),
            };
        }
        if let Some(info) = self.stopping.lock().unwrap().as_ref() {
            return RecordingStatus {
                state: "stopping",
                session: Some(info.clone()),
                quick_note: None,
            };
        }
        RecordingStatus {
            state: "idle",
            session: None,
            quick_note: None,
        }
    }

    pub fn is_recording(&self) -> bool {
        self.recording.lock().unwrap().is_some()
    }

    /// Marks the setup's sound test as running (D84). Refused while another test or a
    /// recording runs, which would open a second pair of streams. Call
    /// `end_sound_test` when it is over.
    pub fn begin_sound_test(&self) -> Result<()> {
        if self.testing_audio.swap(true, Ordering::SeqCst) {
            return Err(anyhow!(tr!("errors.soundTestRunning")));
        }
        // After the swap: a recording that starts from now on sees the test (`start_session`).
        if self.recording_status().state != "idle" {
            self.end_sound_test();
            return Err(anyhow!(tr!("errors.alreadyRecording")));
        }
        Ok(())
    }

    pub fn end_sound_test(&self) {
        self.testing_audio.store(false, Ordering::SeqCst);
    }

    /// A recording waits for the setup's sound test, which has the sources open (D84).
    fn check_no_sound_test(&self) -> Result<()> {
        if self.testing_audio.load(Ordering::SeqCst) {
            return Err(anyhow!(tr!("errors.soundTestRunning")));
        }
        Ok(())
    }

    /// What is being done with a meeting now: `notes` while its notes are being
    /// generated, `voices` while its voices are separated with the notes to follow.
    pub fn processing(&self, id: &str) -> Option<&'static str> {
        step_of(id, &self.notes_jobs.lock().unwrap(), &self.after_jobs.lock().unwrap())
    }

    fn set_after_step(&self, id: &str, step: Option<&'static str>) {
        let mut jobs = self.after_jobs.lock().unwrap();
        match step {
            Some(step) => jobs.insert(id.to_string(), step),
            None => jobs.remove(id),
        };
    }
}

/// Generating notes wins, whoever started it; otherwise the step after the recording.
fn step_of(id: &str, notes_jobs: &HashSet<String>, after_jobs: &HashMap<String, &'static str>) -> Option<&'static str> {
    if notes_jobs.contains(id) {
        Some("notes")
    } else {
        after_jobs.get(id).copied()
    }
}

/// The settings for `AppState::new`. With no settings file, an install that was used
/// before the first-run setup existed gets `setup_done`, saved before anything else
/// saves (D84). Kept apart from `AppState::new`, which also sets the process-wide
/// language, so a test can call it.
fn load_settings(settings_path: &Path, models_dir: &Path, meetings_dir: &Path) -> Settings {
    let mut settings = Settings::load(settings_path);
    if !settings.setup_done && !settings_path.exists() && used_before_setup(models_dir, meetings_dir) {
        settings.setup_done = true;
        if let Err(e) = settings.save(settings_path) {
            log::warn!("Could not save the settings: {e:#}");
        }
    }
    settings
}

/// Whether this install was used before the first-run setup existed (D84):
/// a transcription model is downloaded or a transcript is saved.
fn used_before_setup(models_dir: &Path, meetings_dir: &Path) -> bool {
    models::speech_models(models_dir).iter().any(|m| m.downloaded)
        || std::fs::read_dir(meetings_dir).is_ok_and(|mut entries| entries.next().is_some())
}

fn emit_engine_status(app: &AppHandle) {
    let status = app.state::<AppState>().engine_status();
    let _ = app.emit(events::ENGINE_STATUS, status);
    shell::refresh_tray(app);
}

/// Tells the window and the menu bar icon's menu that the meeting list has changed.
pub fn notify_meetings_changed(app: &AppHandle) {
    let _ = app.emit(events::MEETINGS_CHANGED, ());
    shell::refresh_tray(app);
}

fn emit_recording_status(app: &AppHandle) {
    let state = app.state::<AppState>();
    let status = state.recording_status();
    let _ = app.emit(events::RECORDING_STATE, status);
    shell::refresh_tray(app);
}

/// Loads Parakeet in the background if the models are downloaded and it is not loaded yet.
pub fn ensure_engine(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    // If the chosen model is gone (it was deleted), fall back to the default one.
    let model = if models::speech_model_downloaded(&state.models_dir, &settings.speech_model) {
        settings.speech_model.clone()
    } else {
        models::DEFAULT_SPEECH_MODEL.to_string()
    };
    if !models::silero_path(&state.models_dir).exists()
        || !models::speech_model_downloaded(&state.models_dir, &model)
    {
        return;
    }
    {
        let mut engine = state.engine.lock().unwrap();
        if matches!(*engine, EngineState::Loading | EngineState::Ready(_)) {
            return;
        }
        *engine = EngineState::Loading;
    }
    emit_engine_status(app);

    let app = app.clone();
    let language = settings.transcription_language.clone();
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        let started = std::time::Instant::now();
        let new_state = match load_speech_engine(&state.models_dir, &model, &language) {
            Ok(engine) => {
                log::info!("Model {model} loaded in {} ms", started.elapsed().as_millis());
                let (handle, _thread) = worker::spawn(engine);
                *state.loaded_model.lock().unwrap() = Some((model, language));
                EngineState::Ready(handle)
            }
            Err(e) => {
                log::error!("{e:#}");
                EngineState::Failed(format!("{e:#}"))
            }
        };
        *state.engine.lock().unwrap() = new_state;
        emit_engine_status(&app);
    });
}

/// Loads the engine for a catalog model (D40). `language` only matters for Whisper.
pub fn load_speech_engine(
    models_dir: &std::path::Path,
    model: &str,
    language: &str,
) -> Result<Box<dyn crate::transcription::SpeechEngine>> {
    match models::speech_model_engine(model) {
        Some(models::EngineKind::Whisper) => {
            #[cfg(any(target_os = "macos", target_os = "windows"))]
            {
                let path = models::whisper_model_path(models_dir, model)
                    .ok_or_else(|| anyhow!(tr!("errors.unknownModel", model = model)))?;
                // A language the model does not know is not passed on: Whisper detects it (D91).
                let known = models::whisper_language(model, language);
                if known.is_none() && !language.trim().is_empty() {
                    log::warn!("{model} does not know the language {:?}: it will detect it", language.trim());
                }
                Ok(Box::new(crate::transcription::WhisperSpeechEngine::load(&path, known)?))
            }
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            {
                let _ = language;
                Err(anyhow!(tr!("errors.whisperUnavailable")))
            }
        }
        _ => Ok(Box::new(ParakeetEngine::load(&models::parakeet_dir(models_dir))?)),
    }
}

/// Reloads the engine with the model and language from the settings. Not allowed
/// during a recording.
pub fn reload_engine(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    if state.recording.lock().unwrap().is_some() {
        return Err(anyhow!(tr!("errors.changeModelWhileRecording")));
    }
    {
        let mut engine = state.engine.lock().unwrap();
        if matches!(*engine, EngineState::Loading) {
            return Err(anyhow!(tr!("errors.modelStillLoading")));
        }
        if let EngineState::Ready(handle) = &*engine {
            handle.shutdown();
        }
        *engine = EngineState::NotLoaded;
    }
    *state.loaded_model.lock().unwrap() = None;
    ensure_engine(app);
    Ok(())
}

/// Downloads a transcription model from the catalog (D40).
pub async fn download_speech_model(app: &AppHandle, id: &str) -> Result<()> {
    let state = app.state::<AppState>();
    if state.downloading.swap(true, Ordering::SeqCst) {
        return Err(anyhow!(tr!("errors.downloadInProgress")));
    }
    let app_for_progress = app.clone();
    let result = models::download_speech_model(&state.models_dir, id, move |p| {
        let _ = app_for_progress.emit(events::MODEL_DOWNLOAD, p);
    })
    .await;
    end_download(app, &result);
    result?;
    ensure_engine(app);
    Ok(())
}

/// Downloads any missing models and then loads the engine.
pub async fn download_models(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    if state.downloading.swap(true, Ordering::SeqCst) {
        return Err(anyhow!(tr!("errors.downloadInProgress")));
    }
    let app_for_progress = app.clone();
    let result = models::download_missing(&state.models_dir, move |p| {
        let _ = app_for_progress.emit(events::MODEL_DOWNLOAD, p);
    })
    .await;
    end_download(app, &result);
    result?;
    ensure_engine(app);
    Ok(())
}

/// Ends a model download: clears the flag, then tells the window how it went
/// (`model-download-ended`), so a view that did not start it stops showing its progress
/// and says why it failed (the Recording view after the setup, D84).
fn end_download(app: &AppHandle, result: &Result<()>) {
    app.state::<AppState>().downloading.store(false, Ordering::SeqCst);
    let _ = app.emit(events::MODEL_DOWNLOAD_ENDED, events::ModelDownloadEndedEvent::of(result));
}

pub fn start_recording(app: &AppHandle) -> Result<SessionInfo> {
    start_session(app, MeetingKind::Meeting)
}

/// Starts a recording of the given kind: a meeting, or a quick note on its own (D59).
fn start_session(app: &AppHandle, kind: MeetingKind) -> Result<SessionInfo> {
    let state = app.state::<AppState>();
    if state.stopping.lock().unwrap().is_some() {
        return Err(anyhow!(tr!("errors.previousStillSaving")));
    }
    let info = {
        let mut slot = state.recording.lock().unwrap();
        if slot.is_some() {
            return Err(anyhow!(tr!("errors.alreadyRecording")));
        }
        // With the slot held, so a sound test that begins meanwhile waits and finds the recording.
        state.check_no_sound_test()?;
        let engine = match &*state.engine.lock().unwrap() {
            EngineState::Ready(h) => h.clone(),
            EngineState::Loading => {
                return Err(anyhow!(tr!("errors.engineLoading")))
            }
            EngineState::Failed(e) => return Err(anyhow!(tr!("errors.engineFailed", error = e))),
            EngineState::NotLoaded => {
                return Err(anyhow!(tr!("errors.downloadModelFirst")))
            }
        };
        let settings = state.settings.lock().unwrap().clone();
        let session =
            RecordingSession::start(app, &state.store, engine, &state.models_dir, &settings, kind)?;
        let info = session.info.clone();
        *state.quick_mark.lock().unwrap() = None;
        *slot = Some(session);
        info
    };
    emit_recording_status(app);
    notify_meetings_changed(app);
    Ok(info)
}

/// Same as `start_recording`, but off the main thread: opening the audio devices
/// can take a while (and the first time, macOS asks for permissions).
pub async fn start_recording_async(app: &AppHandle) -> Result<SessionInfo> {
    start_session_async(app, MeetingKind::Meeting).await
}

async fn start_session_async(app: &AppHandle, kind: MeetingKind) -> Result<SessionInfo> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || start_session(&app, kind))
        .await
        .map_err(|e| anyhow!(tr!("errors.startFailed", error = e)))?
}

pub async fn stop_recording(app: &AppHandle) -> Result<MeetingMeta> {
    let state = app.state::<AppState>();
    let session = state
        .recording
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| anyhow!(tr!("errors.notRecording")))?;
    *state.stopping.lock().unwrap() = Some(session.info.clone());
    emit_recording_status(app);

    let result = tauri::async_runtime::spawn_blocking(move || session.stop()).await;
    *state.stopping.lock().unwrap() = None;
    emit_recording_status(app);
    notify_meetings_changed(app);

    let meta = result.map_err(|e| anyhow!(tr!("errors.stopFailed", error = e)))??;

    // A quick note still open when the recording ends takes everything up to the end.
    let pending = state.quick_mark.lock().unwrap().take();
    if let Some(mark) = pending {
        match save_pending_fragment(&state, &mark, &meta) {
            Ok(note) => finish_note(app, &note),
            Err(e) => {
                log::warn!("Quick note at the end of {}: {e:#}", meta.id);
                let _ = app.emit(events::APP_WARNING, format!("{e:#}"));
            }
        }
    }
    if meta.kind == MeetingKind::Note {
        let _ = app.emit(
            events::QUICK_NOTE_SAVED,
            QuickNoteSavedEvent { meeting_id: meta.id.clone(), title: meta.title.clone() },
        );
    }
    after_meeting(app, &meta.id);
    Ok(meta)
}

/// Saves as a note the part of a finished recording that a quick note had left open.
fn save_pending_fragment(state: &AppState, mark: &QuickNoteMark, meta: &MeetingMeta) -> Result<MeetingMeta> {
    let segments = state.store.load_transcript(&meta.id)?;
    state.store.create_fragment_note(meta, &segments, mark.start_ms, meta.duration_ms)
}

/// A quick note taken from a recording has been saved: tells the window and starts
/// its AI cleanup (D59).
fn finish_note(app: &AppHandle, note: &MeetingMeta) {
    let _ = app.emit(
        events::QUICK_NOTE_SAVED,
        QuickNoteSavedEvent { meeting_id: note.id.clone(), title: note.title.clone() },
    );
    notify_meetings_changed(app);
    after_meeting(app, &note.id);
}

/// What the quick note button does, from what is being recorded and whether a fragment is open.
#[derive(Debug, PartialEq, Eq)]
enum QuickAction {
    Start,
    StopOwn,
    Mark,
    Finish,
}

fn quick_action(recording: Option<MeetingKind>, mark_open: bool) -> QuickAction {
    match recording {
        None => QuickAction::Start,
        Some(MeetingKind::Note) => QuickAction::StopOwn,
        Some(_) if mark_open => QuickAction::Finish,
        Some(_) => QuickAction::Mark,
    }
}

/// The quick note button and shortcut (D59), one action that depends on the state:
/// - idle: starts a recording of its own, of kind `note`;
/// - a meeting is being recorded: marks where the note starts, or, if it was already
///   marked, saves the fragment since then as a note;
/// - a quick note is being recorded on its own: stops it and saves it.
pub async fn toggle_quick_note(app: &AppHandle) -> Result<QuickNoteOutcome> {
    enum Plan {
        Start,
        StopOwn,
        Mark(u64),
        Finish(QuickNoteMark, u64, String),
    }
    let state = app.state::<AppState>();
    let plan = {
        let recording = state.recording.lock().unwrap();
        let mut mark = state.quick_mark.lock().unwrap();
        let kind = recording.as_ref().map(|s| s.info.kind);
        match (quick_action(kind, mark.is_some()), recording.as_ref()) {
            (QuickAction::Start, _) | (_, None) => Plan::Start,
            (QuickAction::StopOwn, _) => Plan::StopOwn,
            (QuickAction::Finish, Some(s)) => {
                Plan::Finish(mark.take().expect("open mark"), s.elapsed_ms(), s.info.meeting_id.clone())
            }
            (QuickAction::Mark, Some(s)) => Plan::Mark(s.elapsed_ms()),
        }
    };
    match plan {
        Plan::Start => {
            let info = start_session_async(app, MeetingKind::Note).await?;
            Ok(QuickNoteOutcome { action: "started", meeting_id: Some(info.meeting_id) })
        }
        Plan::StopOwn => {
            let meta = stop_recording(app).await?;
            Ok(QuickNoteOutcome { action: "saved", meeting_id: Some(meta.id) })
        }
        Plan::Mark(start_ms) => {
            *state.quick_mark.lock().unwrap() = Some(QuickNoteMark { start_ms, started_at: Local::now() });
            emit_recording_status(app);
            Ok(QuickNoteOutcome { action: "marked", meeting_id: None })
        }
        Plan::Finish(mark, end_ms, source) => {
            emit_recording_status(app);
            // The sentence being said when the button was pressed is not final yet.
            tokio::time::sleep(QUICK_NOTE_TAIL).await;
            let live = state
                .recording
                .lock()
                .unwrap()
                .as_ref()
                .filter(|s| s.info.meeting_id == source)
                .map(|s| s.segments());
            // If the recording ended in the meantime, its transcript is already on disk.
            let segments = match live {
                Some(segments) => segments,
                None => state.store.load_transcript(&source)?,
            };
            let meta = state.store.load_meta(&source)?;
            let note = state.store.create_fragment_note(&meta, &segments, mark.start_ms, end_ms)?;
            finish_note(app, &note);
            Ok(QuickNoteOutcome { action: "saved", meeting_id: Some(note.id) })
        }
    }
}

/// Discards the start of a quick note taken from the recording in progress.
pub fn cancel_quick_note(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.quick_mark.lock().unwrap().take().is_some() {
        emit_recording_status(app);
    }
}

/// Whether the notes are generated on their own once a meeting is saved: a quick note
/// gets its cleanup right away (D59); a recording, an import or a re-transcription only
/// with "Generate automatically when a recording ends" (D82).
fn notes_after_saving(settings: &Settings, is_note: bool) -> bool {
    settings.notes_enabled && (is_note || settings.auto_notes)
}

/// After saving a meeting (recorded or imported): separate the voices, if possible,
/// and then generate the notes, so they already know who said what. A quick note
/// skips the voices and only gets its AI cleanup, if AI notes are enabled (D59).
fn after_meeting(app: &AppHandle, meeting_id: &str) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    let app = app.clone();
    let id = meeting_id.to_string();
    let is_note = state.store.load_meta(&id).is_ok_and(|m| m.kind == MeetingKind::Note);
    let has_system_audio = state
        .store
        .dir(&id)
        .map(|d| d.join("system.wav").exists())
        .unwrap_or(false);
    let separate = !is_note && settings.diarization_enabled && has_system_audio;
    let notes = notes_after_saving(&settings, is_note);
    // Before anything runs, so a view opened right now already shows it in progress.
    let first_step = if separate { Some("voices") } else if notes { Some("notes") } else { None };
    state.set_after_step(&id, first_step);
    tauri::async_runtime::spawn(async move {
        if separate {
            match diarize_meeting(&app, &id).await {
                Ok(Some(n)) => log::info!("Voices of {id} separated: {n} people"),
                Ok(None) => {}
                Err(e) => log::warn!("Voice separation for {id}: {e:#}"),
            }
        }
        let state = app.state::<AppState>();
        if notes {
            state.set_after_step(&id, Some("notes"));
            if let Err(e) = generate_notes(&app, &id).await {
                if is_note {
                    log::warn!("Quick note cleanup: {e:#}");
                } else {
                    log::warn!("Automatic notes: {e:#}");
                }
            }
        }
        state.set_after_step(&id, None);
        // A view that saw the voices step learns that it is over.
        if separate && !notes {
            notify_meetings_changed(&app);
        }
    });
}

/// Transcribes a saved meeting again with another model or language (D40), for
/// example a Catalan meeting recorded with Parakeet. Saves the previous transcript
/// as `transcript.anterior.jsonl` and then continues as when a recording stops
/// (voices and notes). Returns the number of sentences.
pub async fn retranscribe_meeting(app: &AppHandle, id: &str, model: &str, language: &str) -> Result<usize> {
    if !models::is_language_code(language) {
        return Err(anyhow!(tr!("errors.invalidLanguage", value = language)));
    }
    let state = app.state::<AppState>();
    if state.recording.lock().unwrap().is_some() {
        return Err(anyhow!(tr!("errors.stopBeforeRetranscribe")));
    }
    if !models::speech_model_downloaded(&state.models_dir, model) {
        return Err(anyhow!(tr!("errors.modelNotDownloaded")));
    }
    let dir = state.store.dir(id)?;
    // The loaded engine is reused if it has the same model and language; otherwise
    // another one is loaded just for this meeting.
    let shared = match (&*state.engine.lock().unwrap(), &*state.loaded_model.lock().unwrap()) {
        (EngineState::Ready(handle), Some((m, l))) if m == model && l == language => Some(handle.clone()),
        _ => None,
    };
    if state.importing.swap(true, Ordering::SeqCst) {
        return Err(anyhow!(tr!("errors.transcriptionInProgress")));
    }
    let name = models::speech_models(&state.models_dir)
        .into_iter()
        .find(|m| m.id == model)
        .map(|m| m.name.to_string())
        .unwrap_or_else(|| model.to_string());
    let emit = {
        let app = app.clone();
        let (name, id) = (name.clone(), id.to_string());
        move |stage: &'static str, progress: f32, error: Option<String>| {
            let _ = app.emit(
                events::RETRANSCRIBE_PROGRESS,
                events::ImportProgressEvent {
                    file: name.clone(),
                    stage,
                    progress,
                    meeting_id: Some(id.clone()),
                    error,
                },
            );
        }
    };
    emit("decoding", 0.0, None);

    let store = state.store.clone();
    let models_dir = state.models_dir.clone();
    let (model, language, meeting) = (model.to_string(), language.to_string(), id.to_string());
    let progress_emit = emit.clone();
    let app_for_engine = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<usize> {
        let started = std::time::Instant::now();
        let app_state = app_for_engine.state::<AppState>();
        let (engine, temporary) = match shared {
            Some(handle) => (handle, false),
            None => {
                *app_state.temporary_engine.lock().unwrap() = EngineState::Loading;
                let loaded = load_speech_engine(&models_dir, &model, &language);
                let mut temporary_engine = app_state.temporary_engine.lock().unwrap();
                let engine = match loaded {
                    Ok(engine) => engine,
                    Err(e) => {
                        *temporary_engine = EngineState::NotLoaded;
                        return Err(e);
                    }
                };
                let (handle, _thread) = worker::spawn(engine);
                *temporary_engine = EngineState::Ready(handle.clone());
                (handle, true)
            }
        };
        progress_emit("transcribing", 0.0, None);
        let result = crate::transcription::offline::transcribe_meeting(&engine, &models_dir, &dir, |p| {
            progress_emit("transcribing", p, None)
        });
        if temporary {
            *app_state.temporary_engine.lock().unwrap() = EngineState::NotLoaded;
            engine.shutdown();
        }
        let mut segments = result?;
        // Read now, not when it started: a suggested correction applied meanwhile (#4) fixed
        // the transcript this one replaces.
        let corrections = app_state.settings.lock().unwrap().corrections.clone();
        crate::transcription::corrections::Corrections::parse(&corrections).apply_all(&mut segments);
        let previous = dir.join("transcript.jsonl");
        if previous.exists() {
            std::fs::copy(&previous, dir.join("transcript.anterior.jsonl"))?;
        }
        store.save_transcript(&meeting, &segments)?;
        log::info!(
            "Meeting {meeting} transcribed again with {model} (language \"{language}\") in {:.0} s: {} sentences",
            started.elapsed().as_secs_f64(),
            segments.len()
        );
        Ok(segments.len())
    })
    .await
    .map_err(|e| anyhow!(tr!("errors.retranscribeFailed", error = e)))
    .and_then(|r| r);
    state.importing.store(false, Ordering::SeqCst);
    notify_meetings_changed(app);

    match result {
        Ok(count) => {
            emit("done", 1.0, None);
            after_meeting(app, id);
            Ok(count)
        }
        Err(e) => {
            emit("error", 0.0, Some(format!("{e:#}")));
            Err(e)
        }
    }
}

/// Where an import came from when it was a URL (D52, D58).
pub struct UrlSource {
    pub url: String,
    pub title: Option<String>,
}

type ImportEmitter = Box<dyn Fn(&'static str, f32, Option<String>, Option<String>) + Send + Sync>;

/// Emits the progress of an import (`import-progress`) for `file`.
fn import_emitter(app: &AppHandle, file: String) -> ImportEmitter {
    let app = app.clone();
    Box::new(move |stage, progress, meeting_id, error| {
        let _ = app.emit(
            events::IMPORT_PROGRESS,
            events::ImportProgressEvent { file: file.clone(), stage, progress, meeting_id, error },
        );
    })
}

/// The checks every import starts with. Takes the "importing" flag, which the caller
/// has to release (`run_import` does), and returns the loaded engine.
fn begin_import(app: &AppHandle) -> Result<EngineHandle> {
    let state = app.state::<AppState>();
    if state.recording.lock().unwrap().is_some() {
        return Err(anyhow!(tr!("errors.stopBeforeImport")));
    }
    let engine = match &*state.engine.lock().unwrap() {
        EngineState::Ready(handle) => handle.clone(),
        _ => return Err(anyhow!(tr!("errors.engineNotReady"))),
    };
    if state.importing.swap(true, Ordering::SeqCst) {
        return Err(anyhow!(tr!("errors.importInProgress")));
    }
    Ok(engine)
}

/// Imports an audio file as a new meeting (D39): decodes it, saves it as
/// `system.wav` (in person everyone speaks on the same channel, and that way the
/// voices can be separated), transcribes it and then continues as when a recording
/// stops. Returns the id.
pub async fn import_audio(app: &AppHandle, path: &std::path::Path) -> Result<String> {
    let engine = begin_import(app)?;
    let file = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    run_import(app, engine, path, file, None).await
}

/// Imports the audio of a URL (D52, D58): fetches yt-dlp if it is missing or old,
/// downloads the audio into a scratch folder and goes on as "Import audio", with the
/// video's title, its date and the URL in the meeting.
pub async fn import_url(app: &AppHandle, url: &str) -> Result<String> {
    let url = crate::ytdlp::validate_url(url)?;
    let engine = begin_import(app)?;
    let state = app.state::<AppState>();
    let emit = import_emitter(app, url.to_string());
    emit("preparing", 0.0, None, None);

    let download = async {
        let tool = crate::ytdlp::ensure_tool(&state.models_dir, |p| {
            let fraction = if p.total_bytes > 0 { p.downloaded_bytes as f32 / p.total_bytes as f32 } else { 0.0 };
            emit("preparing", fraction, None, None);
        })
        .await?;
        let scratch = crate::ytdlp::ScratchDir::create()?;
        emit("downloading", 0.0, None, None);
        let (audio, info) =
            crate::ytdlp::download_audio(&tool, &url, scratch.path(), |p| emit("downloading", p, None, None)).await?;
        Ok::<_, anyhow::Error>((scratch, audio, info))
    }
    .await;

    match download {
        Err(e) => {
            state.importing.store(false, Ordering::SeqCst);
            emit("error", 0.0, None, Some(format!("{e:#}")));
            Err(e)
        }
        Ok((scratch, audio, info)) => {
            let title = info.clean_title();
            let source = UrlSource { url: url.to_string(), title: title.clone() };
            let shown = title.unwrap_or_else(|| url.to_string());
            let result = run_import(app, engine, &audio, shown, Some(source)).await;
            drop(scratch); // removes the downloaded audio
            result
        }
    }
}

/// Decodes, saves, transcribes and finishes an import; releases the "importing" flag.
async fn run_import(
    app: &AppHandle,
    engine: EngineHandle,
    path: &std::path::Path,
    file: String,
    source: Option<UrlSource>,
) -> Result<String> {
    let state = app.state::<AppState>();
    let emit = std::sync::Arc::new(import_emitter(app, file));
    emit("decoding", 0.0, None, None);

    let store = state.store.clone();
    let models_dir = state.models_dir.clone();
    let path = path.to_path_buf();
    let progress_emit = emit.clone();
    let corrections = app.state::<AppState>().settings.lock().unwrap().corrections.clone();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<String> {
        let started = std::time::Instant::now();
        let audio = crate::audio::import::decode_16k(&path)?;
        let duration_ms = audio.len() as u64 * 1_000 / TARGET_SAMPLE_RATE as u64;
        let started_at = match &source {
            // When it is imported, not when the video was published: the list is ordered
            // by date, and an old video would end up far down it (user's decision, D58).
            Some(_) => Local::now(),
            // The meeting date: the file's, which is usually when it was recorded.
            None => std::fs::metadata(&path)
                .and_then(|m| m.created().or_else(|_| m.modified()))
                .map(chrono::DateTime::<Local>::from)
                .map(|end| end - chrono::Duration::milliseconds(duration_ms as i64))
                .unwrap_or_else(|_| Local::now()),
        };
        let (mut meta, dir) = store.create_kind(started_at, MeetingKind::Import)?;
        let mut wav = crate::audio::wav::WavRecorder::create(&dir.join("system.wav"), TARGET_SAMPLE_RATE)?;
        wav.write(&audio)?;
        wav.finalize()?;
        meta.duration_ms = duration_ms;
        meta.ended_at = Some(started_at + chrono::Duration::milliseconds(duration_ms as i64));
        if let Some(source) = source {
            if let Some(title) = source.title {
                meta.title = title;
            }
            meta.source_url = Some(source.url);
        }
        store.save_meta(&meta)?;

        progress_emit("transcribing", 0.0, Some(meta.id.clone()), None);
        let vad = crate::transcription::offline::silero_vad(&models_dir)?;
        let mut segments = crate::transcription::offline::transcribe(&engine, vad, &audio, Channel::System, |p| {
            progress_emit("transcribing", p, Some(meta.id.clone()), None)
        })?;
        crate::transcription::corrections::Corrections::parse(&corrections).apply_all(&mut segments);
        store.save_transcript(&meta.id, &segments)?;
        log::info!(
            "Audio imported ({}): {:.0} s in {:.0} s, {} sentences → {}",
            path.display(),
            duration_ms as f64 / 1_000.0,
            started.elapsed().as_secs_f64(),
            segments.len(),
            meta.id
        );
        Ok(meta.id)
    })
    .await
    .map_err(|e| anyhow!(tr!("errors.importFailed", error = e)))
    .and_then(|r| r);
    state.importing.store(false, Ordering::SeqCst);
    notify_meetings_changed(app);

    match result {
        Ok(id) => {
            // First, so the transcript that opens on "done" shows the notes in progress.
            after_meeting(app, &id);
            emit("done", 1.0, Some(id.clone()), None);
            Ok(id)
        }
        Err(e) => {
            emit("error", 0.0, None, Some(format!("{e:#}")));
            Err(e)
        }
    }
}

/// Asks the configured AI about a meeting, with the previous conversation, and
/// saves the answer in `preguntas.json` (D33).
pub async fn ask_meeting(app: &AppHandle, meeting_id: &str, question: &str) -> Result<Vec<crate::meetings::Question>> {
    let state = app.state::<AppState>();
    let question = question.trim();
    if question.is_empty() {
        return Err(anyhow!(tr!("errors.emptyQuestion")));
    }
    let settings = state.settings.lock().unwrap().clone();
    let meta = state.store.load_meta(meeting_id)?;
    let segments = state.store.load_transcript(meeting_id)?;
    if segments.iter().all(|s| s.echo) {
        return Err(anyhow!(tr!("errors.noTranscript")));
    }
    let notes = state.store.load_notes(meeting_id)?;
    let mut questions = state.store.load_questions(meeting_id)?;
    let history: Vec<(String, String)> = questions.iter().map(|q| (q.question.clone(), q.answer.clone())).collect();
    let (system, user) = prompts::ask(
        &meta,
        &segments,
        notes.as_deref(),
        &history,
        question,
        &settings.user_name,
        crate::i18n::current(),
    );
    let started = std::time::Instant::now();
    let answer = providers::complete(&settings, &system, &user).await?;
    log::info!(
        "Question about {meeting_id} answered with {} in {:.0} s",
        settings.notes_provider,
        started.elapsed().as_secs_f64()
    );
    questions.push(crate::meetings::Question {
        question: question.to_string(),
        answer,
        asked_at: chrono::Local::now(),
    });
    state.store.save_questions(meeting_id, &questions)?;
    Ok(questions)
}

/// Separates the "Others" voices of a saved meeting and assigns a person to each
/// system sentence (D31). Returns how many people there are, or `None` if it can't
/// (the models are missing or there is no system audio).
pub async fn diarize_meeting(app: &AppHandle, meeting_id: &str) -> Result<Option<usize>> {
    let state = app.state::<AppState>();
    if !models::status(&state.models_dir).diarization_ready {
        log::info!("No voice separation models: voices of {meeting_id} are not separated");
        return Ok(None);
    }
    let dir = state.store.dir(meeting_id)?;
    if !dir.join("system.wav").exists() {
        return Err(anyhow!(tr!("errors.noSystemAudio")));
    }
    let models_dir = state.models_dir.clone();
    let store = state.store.clone();
    let user_name = state.settings.lock().unwrap().user_name.clone();
    let id = meeting_id.to_string();
    let count = tauri::async_runtime::spawn_blocking(move || {
        crate::diarization::diarize_saved(&store, &models_dir, &id, &user_name)
    })
    .await
    .map_err(|e| anyhow!(tr!("errors.diarizationFailed", error = e)))??;
    auto_export(&state, meeting_id);
    notify_meetings_changed(app);
    Ok(Some(count))
}

/// Stops the recording in progress synchronously (when quitting the app). It runs on
/// every way out (the tray's Quit, `ExitRequested` and `Exit`); only the first call finds
/// the recording. It must not panic: the release build aborts on a panic.
pub fn stop_recording_blocking(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else { return };
    let session = state.recording.lock().ok().and_then(|mut recording| recording.take());
    let pending = state.quick_mark.lock().ok().and_then(|mut mark| mark.take());
    if let Some(session) = session {
        match session.stop() {
            Ok(meta) => {
                if let Some(mark) = pending {
                    if let Err(e) = save_pending_fragment(&state, &mark, &meta) {
                        log::warn!("Quick note on exit: {e:#}");
                    }
                }
            }
            Err(e) => log::error!("Failed to save the recording on exit: {e:#}"),
        }
    }
}

/// When the process exits (`RunEvent::Exit`, after the recording was saved): stops the
/// transcription threads and waits for them to free their models. whisper.cpp's Metal
/// backend aborts the process ("quit unexpectedly") if a model's GPU buffers are still
/// alive when the C++ static destructors run at exit (macOS 15 or later). It must not
/// panic: the release build aborts on a panic.
pub fn release_engines_blocking(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else { return };
    let deadline = std::time::Instant::now() + EXIT_ENGINE_WAIT;
    let handles = take_engines_for_exit(&[&state.engine, &state.temporary_engine], deadline);
    if handles.is_empty() {
        return;
    }
    let started = std::time::Instant::now();
    if worker::release_all(&handles, deadline.saturating_duration_since(std::time::Instant::now())) {
        log::info!("Transcription engines freed before exiting in {} ms", started.elapsed().as_millis());
    } else {
        log::warn!("A transcription engine was still busy after {} s: exiting without waiting for it", EXIT_ENGINE_WAIT.as_secs());
    }
}

/// For `release_engines_blocking`: waits, until `deadline`, for the engines that are still
/// loading, then takes those that are ready and leaves them `NotLoaded`. It must not panic.
fn take_engines_for_exit(engines: &[&Mutex<EngineState>], deadline: std::time::Instant) -> Vec<EngineHandle> {
    // A model that is still loading becomes Ready (or Failed) in a moment: wait for it.
    let loading = || {
        engines
            .iter()
            .any(|engine| engine.lock().map(|e| matches!(*e, EngineState::Loading)).unwrap_or(false))
    };
    while loading() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let mut handles = Vec::new();
    for engine in engines {
        if let Ok(mut engine) = engine.lock() {
            if let EngineState::Ready(handle) = std::mem::replace(&mut *engine, EngineState::NotLoaded) {
                handles.push(handle);
            }
        }
    }
    handles
}

/// Exports the meeting to the folder set in Settings, if there is one (D38). Only
/// meetings with notes; a failure is logged and does not interrupt anything else.
pub fn auto_export(state: &AppState, id: &str) {
    let folder = state.settings.lock().unwrap().export_folder.trim().to_string();
    if folder.is_empty() {
        return;
    }
    if !matches!(state.store.load_notes(id), Ok(Some(notes)) if !notes.trim().is_empty()) {
        return;
    }
    match state.store.export_to_folder(id, std::path::Path::new(&folder)) {
        Ok(path) => log::info!("Meeting {id} exported to {}", path.display()),
        Err(e) => log::warn!("Could not export meeting {id}: {e:#}"),
    }
}

/// The AI cleanup of a quick note (D59): a title and a few bullet points, in the app
/// language. The title replaces the default one.
async fn generate_quick_note(
    state: &AppState,
    settings: &Settings,
    meta: &MeetingMeta,
    segments: &[crate::meetings::Segment],
) -> Result<String> {
    let (system, user) = prompts::quick_note(
        meta,
        segments,
        &settings.vocabulary,
        &settings.user_name,
        crate::i18n::current(),
    );
    let started = std::time::Instant::now();
    let markdown = providers::complete(settings, &system, &user).await?;
    log::info!(
        "Quick note {} cleaned up with {:?} in {:.0} s",
        meta.id,
        settings.notes_provider,
        started.elapsed().as_secs_f64()
    );
    state.store.save_notes(&meta.id, &markdown)?;
    if crate::i18n::is_default_title(&meta.title, meta.started_at) {
        if let Some(title) = prompts::extract_title(&markdown) {
            state.store.rename(&meta.id, &title)?;
        }
    }
    Ok(markdown.trim().to_string())
}

/// Generates (or regenerates) the final notes of a meeting and saves them in `notes.md`.
pub async fn generate_notes(app: &AppHandle, meeting_id: &str) -> Result<String> {
    let state = app.state::<AppState>();
    if !state.notes_jobs.lock().unwrap().insert(meeting_id.to_string()) {
        return Err(anyhow!(tr!("errors.notesInProgress")));
    }
    let emit = |status: &'static str, error: Option<String>| {
        let _ = app.emit(
            events::NOTES_STATUS,
            NotesStatusEvent {
                meeting_id: meeting_id.to_string(),
                status,
                error,
            },
        );
    };
    emit("generating", None);

    let result = async {
        let settings = state.settings.lock().unwrap().clone();
        let meta = state.store.load_meta(meeting_id)?;
        let segments = state.store.load_transcript(meeting_id)?;
        if segments.iter().all(|s| s.echo) {
            return Err(anyhow!(tr!("errors.noTranscript")));
        }
        if meta.kind == MeetingKind::Note {
            return generate_quick_note(&state, &settings, &meta, &segments).await;
        }
        let template = meta.template.clone().unwrap_or_else(|| settings.default_template.clone());
        let (system, user) = prompts::final_notes(
            &meta,
            &segments,
            &settings.notes_instructions,
            &settings.vocabulary,
            &settings.user_name,
            &template,
            &settings.custom_templates,
            crate::i18n::current(),
        );
        let started = std::time::Instant::now();
        let markdown = providers::complete(&settings, &system, &user).await?;
        log::info!(
            "Notes for {meeting_id} generated with {} in {:.0} s ({} characters)",
            settings.notes_provider,
            started.elapsed().as_secs_f64(),
            markdown.chars().count()
        );
        let (markdown, voice_names) = prompts::split_voice_names(&markdown);
        let (markdown, suggested_corrections) = prompts::split_corrections(&markdown);
        let (markdown, chosen) = templates::split_used(&markdown, &settings.custom_templates);
        state.store.save_notes(meeting_id, &markdown)?;
        let used = if template == templates::AUTOMATIC {
            log::info!("Template chosen by the AI: {}", chosen.as_deref().unwrap_or("none"));
            chosen
        } else {
            Some(template.clone())
        };
        state.store.set_template_used(meeting_id, used)?;
        if segments.iter().any(|s| s.speaker.is_some()) {
            // Only for the people who appear in the transcript (D35).
            let suggestions = voice_names
                .into_iter()
                .filter(|(n, _)| segments.iter().any(|s| s.speaker == Some(*n)))
                .collect();
            let meta = state.store.set_speaker_suggestions(meeting_id, suggestions)?;
            if !meta.speaker_suggestions.is_empty() {
                log::info!("The AI suggests {} names for the voices", meta.speaker_suggestions.len());
            }
        }
        // Only those that would change this transcript and are not a rule yet (#4).
        save_correction_suggestions(&state, meeting_id, suggested_corrections, &segments)?;
        if crate::i18n::is_default_title(&meta.title, meta.started_at) {
            if let Some(title) = prompts::extract_title(&markdown) {
                state.store.rename(meeting_id, &title)?;
            }
        }
        Ok(markdown)
    }
    .await;

    state.notes_jobs.lock().unwrap().remove(meeting_id);
    if result.is_ok() {
        auto_export(&state, meeting_id);
    }
    match &result {
        Ok(_) => emit("ready", None),
        Err(e) => emit("error", Some(format!("{e:#}"))),
    }
    notify_meetings_changed(app);
    result
}

/// Keeps the transcript corrections the AI suggests (#4) that are worth showing
/// (`corrections::worth_suggesting`), replacing the previous ones.
fn save_correction_suggestions(
    state: &AppState,
    meeting_id: &str,
    suggested: Vec<(String, String)>,
    segments: &[crate::meetings::Segment],
) -> Result<MeetingMeta> {
    let rules = state.settings.lock().unwrap().corrections.clone();
    let suggestions = crate::transcription::corrections::worth_suggesting(suggested, &rules, segments);
    if !suggestions.is_empty() {
        log::info!("The AI suggests {} corrections for the transcript", suggestions.len());
    }
    state.store.set_correction_suggestions(meeting_id, suggestions)
}

/// Applies a transcript correction the AI suggested (#4): fixes the meeting's
/// transcript and adds the rule to the corrections in Settings, so the next transcripts
/// come out right. Not while the meeting's voices or notes are being made: the notes
/// would replace the suggestions with ones made from the transcript before the
/// correction. If the settings cannot be saved, neither is the correction (see
/// `MeetingStore::apply_correction_suggestion`). The settings stay locked throughout, so
/// two corrections applied at once lose neither a sentence nor a rule.
pub fn apply_correction_suggestion(state: &AppState, id: &str, wrong: &str) -> Result<MeetingMeta> {
    if state.processing(id).is_some() {
        return Err(anyhow!(tr!("errors.transcriptBusy")));
    }
    let mut settings = state.settings.lock().unwrap();
    let mut updated = settings.clone();
    let meta = state.store.apply_correction_suggestion(id, wrong, |applied| {
        updated.corrections =
            crate::transcription::corrections::with_rule(&settings.corrections, &applied.wrong, &applied.right);
        updated.save(&state.settings_path)
    })?;
    *settings = updated;
    drop(settings);
    auto_export(state, id);
    Ok(meta)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every Whisper engine is loaded through `load_speech_engine`, and the language it gets
    /// must go through `models::whisper_language` (D91). Loading one needs a model file, so
    /// this reads the function's source.
    #[test]
    fn whisper_gets_its_language_through_whisper_language() {
        /// The function's code in `source`, whichever line endings git gave the file.
        fn load_speech_engine_body(source: &str) -> String {
            let source = source.replace("\r\n", "\n");
            let (_, rest) = source.split_once("pub fn load_speech_engine(").unwrap();
            let (body, _) = rest.split_once("\n}\n").unwrap();
            body.to_string()
        }
        let source = include_str!("state.rs");
        let body = load_speech_engine_body(source);
        assert!(body.contains("let known = models::whisper_language(model, language);"));
        assert!(body.contains("WhisperSpeechEngine::load(&path, known)"));
        // The same function, and no more, in a checkout with CRLF line endings.
        let crlf = source.replace("\r\n", "\n").replace('\n', "\r\n");
        assert_eq!(load_speech_engine_body(&crlf), body);
    }

    #[test]
    fn a_transcript_says_which_step_it_is_in() {
        let mut notes = HashSet::new();
        let mut after = HashMap::new();
        assert_eq!(step_of("a", &notes, &after), None);
        after.insert("a".to_string(), "voices");
        assert_eq!(step_of("a", &notes, &after), Some("voices"));
        assert_eq!(step_of("b", &notes, &after), None);
        notes.insert("a".to_string());
        assert_eq!(step_of("a", &notes, &after), Some("notes"));
    }

    #[test]
    fn the_quick_note_button_depends_on_what_is_being_recorded() {
        // Nothing recording: a note of its own.
        assert_eq!(quick_action(None, false), QuickAction::Start);
        // A meeting is recording: first press marks the start, the second saves the fragment.
        assert_eq!(quick_action(Some(MeetingKind::Meeting), false), QuickAction::Mark);
        assert_eq!(quick_action(Some(MeetingKind::Meeting), true), QuickAction::Finish);
        // A note of its own is recording: pressing again stops it.
        assert_eq!(quick_action(Some(MeetingKind::Note), false), QuickAction::StopOwn);
    }

    #[test]
    fn the_status_carries_the_open_note_in_camel_case() {
        let status = RecordingStatus {
            state: "recording",
            session: None,
            quick_note: Some(QuickNoteMark { start_ms: 12_000, started_at: Local::now() }),
        };
        let json = serde_json::to_value(&status).unwrap();
        assert_eq!(json["quickNote"]["startMs"], 12_000);
        assert!(json["quickNote"]["startedAt"].is_string());
    }

    /// A model that does nothing, for the exit tests.
    struct Idle;

    impl crate::transcription::SpeechEngine for Idle {
        fn name(&self) -> &'static str {
            "idle"
        }

        fn transcribe(&mut self, _: &[f32]) -> Result<String> {
            Ok(String::new())
        }
    }

    #[test]
    fn exit_waits_for_a_temporary_engine_that_is_still_loading() {
        // Re-transcription registers its engine as Loading before the model loads.
        let engine = Mutex::new(EngineState::NotLoaded);
        let temporary = std::sync::Arc::new(Mutex::new(EngineState::Loading));
        let loader = {
            let temporary = temporary.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(200));
                let (handle, thread) = worker::spawn(Box::new(Idle));
                *temporary.lock().unwrap() = EngineState::Ready(handle);
                thread
            })
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let handles = take_engines_for_exit(&[&engine, &*temporary], deadline);
        assert_eq!(handles.len(), 1);
        assert!(matches!(*temporary.lock().unwrap(), EngineState::NotLoaded));
        assert!(worker::release_all(&handles, std::time::Duration::from_secs(5)));
        loader.join().unwrap().join().unwrap();
    }

    #[test]
    fn exit_stops_waiting_for_a_model_at_the_deadline() {
        let engine = Mutex::new(EngineState::Loading);
        let started = std::time::Instant::now();
        let handles = take_engines_for_exit(&[&engine], started + std::time::Duration::from_millis(100));
        assert!(handles.is_empty());
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }

    #[test]
    fn an_install_with_a_model_or_a_transcript_was_used_before_the_setup() {
        let root = std::env::temp_dir().join(format!("nokoe-used-before-setup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let models_dir = root.join("models");
        let meetings_dir = root.join("meetings");
        std::fs::create_dir_all(&models_dir).unwrap();
        std::fs::create_dir_all(&meetings_dir).unwrap();

        assert!(!used_before_setup(&models_dir, &meetings_dir));

        let meeting = meetings_dir.join("2026-12-06_100000");
        std::fs::create_dir_all(&meeting).unwrap();
        assert!(used_before_setup(&models_dir, &meetings_dir));
        std::fs::remove_dir_all(&meeting).unwrap();

        let size = models::speech_models(&models_dir)
            .into_iter()
            .find(|m| m.id == "whisper-small")
            .unwrap()
            .size_bytes;
        let path = models::whisper_model_path(&models_dir, "whisper-small").unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::File::create(&path).unwrap().set_len(size).unwrap();
        assert!(used_before_setup(&models_dir, &meetings_dir));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn only_a_new_install_gets_the_setup() {
        let root = std::env::temp_dir().join(format!("nokoe-setup-gate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let models_dir = root.join("data/models");
        let meetings_dir = root.join("data/meetings");
        let settings_path = crate::settings::settings_path(&root.join("config"));
        std::fs::create_dir_all(&models_dir).unwrap();
        std::fs::create_dir_all(&meetings_dir).unwrap();

        // A new install: the setup shows, and nothing is written until it saves.
        assert!(!load_settings(&settings_path, &models_dir, &meetings_dir).setup_done);
        assert!(!settings_path.exists());

        // A transcript and no settings file: someone who used the app before the setup.
        std::fs::create_dir_all(meetings_dir.join("2026-12-06_100000")).unwrap();
        assert!(load_settings(&settings_path, &models_dir, &meetings_dir).setup_done);
        assert!(Settings::load(&settings_path).setup_done, "saved, so it stays done");

        // A settings file saved by the setup itself (quit halfway): it shows again.
        let halfway = Settings { speech_model: "whisper-small".into(), ..Settings::default() };
        halfway.save(&settings_path).unwrap();
        assert!(!load_settings(&settings_path, &models_dir, &meetings_dir).setup_done);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_sound_test_runs_alone() {
        let root = std::env::temp_dir().join(format!("nokoe-sound-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let config_dir = root.join("config");
        // In English, the language the other tests read the core's texts in.
        let english = Settings { app_language: "en".into(), ..Settings::default() };
        english.save(&crate::settings::settings_path(&config_dir)).unwrap();
        let state = AppState::new(root.join("data"), config_dir);
        const WAIT: &str = "Wait until the sound test finishes.";

        assert!(state.check_no_sound_test().is_ok());
        state.begin_sound_test().unwrap();
        // A second test (Back, then the step again) and a recording wait for it.
        assert_eq!(state.begin_sound_test().unwrap_err().to_string(), WAIT);
        assert_eq!(state.check_no_sound_test().unwrap_err().to_string(), WAIT);
        state.end_sound_test();
        assert!(state.check_no_sound_test().is_ok());

        // Not while a recording is being saved, and a refused test leaves no mark.
        *state.stopping.lock().unwrap() = Some(SessionInfo {
            meeting_id: "2026-12-06_100000".into(),
            kind: MeetingKind::Meeting,
            title: String::new(),
            started_at: Local::now(),
            sources: Vec::new(),
            warnings: Vec::new(),
        });
        assert_eq!(state.begin_sound_test().unwrap_err().to_string(), "A recording is already in progress");
        assert!(state.check_no_sound_test().is_ok());

        // The wiring needs a running app, so it is checked in the source.
        let body = |file: &str, signature: &str| {
            let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file)).unwrap();
            let start = source.find(signature).expect(signature);
            let end = start + source[start..].find("\n}\n").expect("end of the function");
            source[start..end].to_string()
        };
        assert!(body("state.rs", "fn start_session(").contains("state.check_no_sound_test()?;"));
        let command = body("commands.rs", "pub async fn test_audio(");
        assert!(command.contains("state.begin_sound_test()") && command.contains("state.end_sound_test();"), "{command}");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn notes_are_generated_on_their_own_only_when_asked() {
        let with = |notes_enabled, auto_notes| Settings { notes_enabled, auto_notes, ..Default::default() };
        assert!(!notes_after_saving(&with(true, false), false));
        assert!(notes_after_saving(&with(true, true), false));
        assert!(notes_after_saving(&with(true, false), true));
        assert!(!notes_after_saving(&with(false, true), false));
        assert!(!notes_after_saving(&with(false, true), true));
    }

    #[test]
    fn the_model_status_says_whether_a_download_is_running() {
        let root = std::env::temp_dir().join(format!("nokoe-model-status-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let config_dir = root.join("config");
        // In English, the language the other tests read the core's texts in.
        let english = Settings { app_language: "en".into(), ..Settings::default() };
        english.save(&crate::settings::settings_path(&config_dir)).unwrap();
        let state = AppState::new(root.join("data"), config_dir);

        // Nothing on disk and nothing downloading: the card offers the download.
        let idle = state.model_status();
        assert!(!idle.ready);
        assert!(!idle.downloading);

        // A download still running, as the setup's when the setup ends first (D84). The
        // window reads the field in camel case.
        state.downloading.store(true, Ordering::SeqCst);
        let running = serde_json::to_value(state.model_status()).unwrap();
        assert_eq!(running["downloading"], serde_json::json!(true), "{running}");
        assert_eq!(running["ready"], serde_json::json!(false), "{running}");

        state.downloading.store(false, Ordering::SeqCst);
        assert!(!state.model_status().downloading);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_end_of_a_model_download_is_announced() {
        // The name the window listens to (`EVENTS.modelDownloadEnded` in `src/api.ts`; the
        // Vitest test emits it written out).
        assert_eq!(events::MODEL_DOWNLOAD_ENDED, "model-download-ended");

        // What the window gets: no error when it finished, and the text of the command's
        // error (`commands::err`, with its causes) when it failed.
        let finished = serde_json::to_value(events::ModelDownloadEndedEvent::of(&Ok(()))).unwrap();
        assert_eq!(finished, serde_json::json!({ "error": null }));
        let cut: Result<()> = Err(anyhow!("connection reset").context("The download of whisper-small was cut off"));
        let failed = serde_json::to_value(events::ModelDownloadEndedEvent::of(&cut)).unwrap();
        assert_eq!(
            failed,
            serde_json::json!({ "error": "The download of whisper-small was cut off: connection reset" })
        );

        // The wiring needs a running app, so it is checked in the source: both downloads
        // announce their end, finished or failed, after clearing the flag, and
        // `get_model_status` reads the flag.
        let body = |file: &str, signature: &str| {
            let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file)).unwrap();
            let start = source.find(signature).expect(signature);
            let end = start + source[start..].find("\n}\n").expect("end of the function");
            source[start..end].to_string()
        };
        for download in ["pub async fn download_speech_model(", "pub async fn download_models("] {
            let code = body("state.rs", download);
            let ended = code.find("end_download(app, &result);").expect(download);
            assert!(ended < code.find("result?;").expect(download), "{code}");
        }
        let end = body("state.rs", "fn end_download(");
        assert!(end.find("store(false").expect(&end) < end.find("MODEL_DOWNLOAD_ENDED").expect(&end), "{end}");
        assert!(body("commands.rs", "pub fn get_model_status(").contains("state.model_status()"));
    }

    #[test]
    fn a_suggested_correction_fixes_the_transcript_and_goes_to_the_settings() {
        let root = std::env::temp_dir().join(format!("nokoe-corrections-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let config_dir = root.join("config");
        let settings_path = crate::settings::settings_path(&config_dir);
        // With an export folder (D38), so the export follows the fixed transcript.
        let vault = root.join("vault");
        std::fs::create_dir_all(&vault).unwrap();
        // In English, the language the other tests read the core's texts in, and with a
        // rule of the user's own.
        let english = Settings {
            app_language: "en".into(),
            corrections: "Ikker = Iker".into(),
            export_folder: vault.to_string_lossy().into_owned(),
            ..Settings::default()
        };
        english.save(&settings_path).unwrap();
        let state = AppState::new(root.join("data"), config_dir.clone());
        let (meta, _) = state.store.create(Local::now()).unwrap();
        let said = crate::meetings::Segment {
            id: "system-0".into(),
            channel: Channel::System,
            start_ms: 0,
            end_ms: 2_000,
            text: "Probamos parakit con Ikker.".into(),
            echo: false,
            speaker: None,
        };
        state.store.save_transcript(&meta.id, std::slice::from_ref(&said)).unwrap();
        // Suggestions come with the notes, and only a meeting with notes is exported.
        state.store.save_notes(&meta.id, "# Daily").unwrap();

        // What generate_notes keeps of the AI's line: what would change this transcript and
        // is not a rule yet.
        let suggested = [("parakit", "Parakeet"), ("Ikker", "Iker"), ("Zoe", "Zoë")]
            .map(|(wrong, right)| (wrong.to_string(), right.to_string()))
            .to_vec();
        let saved = save_correction_suggestions(&state, &meta.id, suggested, std::slice::from_ref(&said)).unwrap();
        let parakit = crate::meetings::SuggestedCorrection { wrong: "parakit".into(), right: "Parakeet".into() };
        assert_eq!(saved.correction_suggestions, vec![parakit.clone()]);

        // Not while the voices or the notes are being made: the notes would replace the
        // suggestions. Nothing changes.
        state.after_jobs.lock().unwrap().insert(meta.id.clone(), "voices");
        let busy = apply_correction_suggestion(&state, &meta.id, "parakit").unwrap_err();
        assert_eq!(busy.to_string(), "Wait until the voices or the notes of this transcript are ready");
        state.after_jobs.lock().unwrap().clear();
        state.notes_jobs.lock().unwrap().insert(meta.id.clone());
        assert!(apply_correction_suggestion(&state, &meta.id, "parakit").is_err());
        state.notes_jobs.lock().unwrap().clear();
        let nothing_changed = || {
            assert_eq!(state.store.load_meta(&meta.id).unwrap().correction_suggestions, vec![parakit.clone()]);
            assert_eq!(state.store.load_transcript(&meta.id).unwrap()[0].text, "Probamos parakit con Ikker.");
            assert_eq!(state.settings.lock().unwrap().corrections, "Ikker = Iker");
        };
        nothing_changed();

        // Nor when the settings cannot be saved (a file where their folder goes): the
        // transcript is not fixed without its rule, and the suggestion can be applied later.
        let aside = root.join("config-aside");
        std::fs::rename(&config_dir, &aside).unwrap();
        std::fs::write(&config_dir, "").unwrap();
        assert!(apply_correction_suggestion(&state, &meta.id, "parakit").is_err());
        nothing_changed();
        std::fs::remove_file(&config_dir).unwrap();
        std::fs::rename(&aside, &config_dir).unwrap();

        let applied = apply_correction_suggestion(&state, &meta.id, "parakit").unwrap();
        assert!(applied.correction_suggestions.is_empty());
        assert_eq!(state.store.load_transcript(&meta.id).unwrap()[0].text, "Probamos Parakeet con Ikker.");
        // After the user's own rule, in memory and on disk.
        assert_eq!(state.settings.lock().unwrap().corrections, "Ikker = Iker\nparakit = Parakeet");
        assert_eq!(Settings::load(&settings_path).corrections, "Ikker = Iker\nparakit = Parakeet");
        // And exported again, with the fixed transcript.
        let exported = state.store.load_meta(&meta.id).unwrap().exported_file.expect("exported to the folder");
        let file = std::fs::read_to_string(vault.join(exported)).unwrap();
        assert!(file.contains("Probamos Parakeet con Ikker."), "{file}");

        // generate_notes, retranscribe_meeting and the command need a running app, and an AI
        // or a model, so their wiring is checked in the source.
        let body = |file: &str, signature: &str| {
            let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file)).unwrap();
            let start = source.find(signature).expect(signature);
            let end = start + source[start..].find("\n}\n").expect("end of the function");
            source[start..end].to_string()
        };
        let notes = body("state.rs", "pub async fn generate_notes(");
        let split = notes
            .find("let (markdown, suggested_corrections) = prompts::split_corrections(&markdown);")
            .expect("the corrections line is split off");
        assert!(split < notes.find("state.store.save_notes(meeting_id, &markdown)?;").unwrap(), "before the notes are saved");
        // Eight spaces: for every meeting, not only inside the voices' block (twelve).
        assert!(
            notes.contains("\n        save_correction_suggestions(&state, meeting_id, suggested_corrections, &segments)?;\n"),
            "{notes}"
        );
        // The rules of a re-transcription are those there are when it ends, so it keeps a
        // correction applied while it ran.
        let again = body("state.rs", "pub async fn retranscribe_meeting(");
        let transcribed = again.find("offline::transcribe_meeting(").expect("it transcribes");
        assert!(again.find(".corrections.clone()").expect("it reads the rules") > transcribed, "{again}");
        let command = body("commands.rs", "pub async fn apply_correction_suggestion(");
        assert!(command.contains("state::apply_correction_suggestion(&app.state::<AppState>(), &id, &wrong)"), "{command}");
        std::fs::remove_dir_all(&root).ok();
    }
}
