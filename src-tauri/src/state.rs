//! Estado global de la app y las acciones que lo modifican (cargar el motor,
//! empezar y parar grabaciones, generar notas). Los commands y el icono de la barra
//! llaman a estas funciones.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use anyhow::{anyhow, Result};
use chrono::Local;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::audio::{Channel, TARGET_SAMPLE_RATE};
use crate::events::{self, NotesStatusEvent};
use crate::meetings::{MeetingMeta, MeetingStore};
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
    /// `not-loaded`, `loading`, `ready` o `error`.
    pub state: &'static str,
    pub engine_name: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingStatus {
    /// `idle`, `recording` o `stopping`.
    pub state: &'static str,
    pub session: Option<SessionInfo>,
}

pub struct AppState {
    pub models_dir: PathBuf,
    pub settings_path: PathBuf,
    pub store: MeetingStore,
    pub settings: Mutex<Settings>,
    pub engine: Mutex<EngineState>,
    /// Modelo e idioma del motor cargado (D40).
    pub loaded_model: Mutex<Option<(String, String)>>,
    pub recording: Mutex<Option<RecordingSession>>,
    pub stopping: Mutex<Option<SessionInfo>>,
    pub downloading: AtomicBool,
    /// Hay una importación de audio en marcha (D39): una cada vez.
    pub importing: AtomicBool,
    pub notes_jobs: Mutex<HashSet<String>>,
}

impl AppState {
    pub fn new(data_dir: PathBuf, config_dir: PathBuf) -> Self {
        let settings_path = crate::settings::settings_path(&config_dir);
        let settings = Settings::load(&settings_path);
        Self {
            models_dir: data_dir.join("models"),
            settings_path,
            store: MeetingStore::new(data_dir.join("meetings")),
            settings: Mutex::new(settings),
            engine: Mutex::new(EngineState::NotLoaded),
            loaded_model: Mutex::new(None),
            recording: Mutex::new(None),
            stopping: Mutex::new(None),
            downloading: AtomicBool::new(false),
            importing: AtomicBool::new(false),
            notes_jobs: Mutex::new(HashSet::new()),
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

    pub fn recording_status(&self) -> RecordingStatus {
        if let Some(session) = self.recording.lock().unwrap().as_ref() {
            return RecordingStatus {
                state: "recording",
                session: Some(session.info.clone()),
            };
        }
        if let Some(info) = self.stopping.lock().unwrap().as_ref() {
            return RecordingStatus {
                state: "stopping",
                session: Some(info.clone()),
            };
        }
        RecordingStatus {
            state: "idle",
            session: None,
        }
    }

    pub fn is_recording(&self) -> bool {
        self.recording.lock().unwrap().is_some()
    }
}

fn emit_engine_status(app: &AppHandle) {
    let status = app.state::<AppState>().engine_status();
    let _ = app.emit(events::ENGINE_STATUS, status);
    shell::refresh_tray(app);
}

/// Avisa a la ventana y al menú del icono de que la lista de reuniones ha cambiado.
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

/// Carga Parakeet en segundo plano si los modelos están descargados y aún no se cargó.
pub fn ensure_engine(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    // Si el modelo elegido ya no está (se borró), se usa el de por defecto.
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
                log::info!("Modelo {model} cargado en {} ms", started.elapsed().as_millis());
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

/// Carga el motor de un modelo del catálogo (D40). `language` solo cuenta en Whisper.
pub fn load_speech_engine(
    models_dir: &std::path::Path,
    model: &str,
    language: &str,
) -> Result<Box<dyn crate::transcription::SpeechEngine>> {
    match models::speech_model_engine(model) {
        Some(models::EngineKind::Whisper) => {
            #[cfg(target_os = "macos")]
            {
                let path = models::whisper_model_path(models_dir, model)
                    .ok_or_else(|| anyhow!("Modelo desconocido: {model}"))?;
                let language = (!language.trim().is_empty()).then(|| language.trim().to_string());
                Ok(Box::new(crate::transcription::WhisperSpeechEngine::load(&path, language)?))
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = language;
                Err(anyhow!("Whisper todavía no está disponible en este sistema"))
            }
        }
        _ => Ok(Box::new(ParakeetEngine::load(&models::parakeet_dir(models_dir))?)),
    }
}

/// Vuelve a cargar el motor con el modelo y el idioma de los ajustes. No se puede
/// durante una grabación.
pub fn reload_engine(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    if state.recording.lock().unwrap().is_some() {
        return Err(anyhow!("No se puede cambiar de modelo mientras se graba"));
    }
    {
        let mut engine = state.engine.lock().unwrap();
        if matches!(*engine, EngineState::Loading) {
            return Err(anyhow!("El modelo todavía se está cargando: inténtalo en unos segundos"));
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

/// Descarga un modelo de transcripción del catálogo (D40).
pub async fn download_speech_model(app: &AppHandle, id: &str) -> Result<()> {
    let state = app.state::<AppState>();
    if state.downloading.swap(true, Ordering::SeqCst) {
        return Err(anyhow!("Ya hay una descarga en marcha"));
    }
    let app_for_progress = app.clone();
    let result = models::download_speech_model(&state.models_dir, id, move |p| {
        let _ = app_for_progress.emit(events::MODEL_DOWNLOAD, p);
    })
    .await;
    state.downloading.store(false, Ordering::SeqCst);
    result?;
    ensure_engine(app);
    Ok(())
}

/// Descarga los modelos que falten y después carga el motor.
pub async fn download_models(app: &AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    if state.downloading.swap(true, Ordering::SeqCst) {
        return Err(anyhow!("La descarga ya está en marcha"));
    }
    let app_for_progress = app.clone();
    let result = models::download_missing(&state.models_dir, move |p| {
        let _ = app_for_progress.emit(events::MODEL_DOWNLOAD, p);
    })
    .await;
    state.downloading.store(false, Ordering::SeqCst);
    result?;
    ensure_engine(app);
    Ok(())
}

pub fn start_recording(app: &AppHandle) -> Result<SessionInfo> {
    let state = app.state::<AppState>();
    if state.stopping.lock().unwrap().is_some() {
        return Err(anyhow!("Todavía se está guardando la grabación anterior"));
    }
    let info = {
        let mut slot = state.recording.lock().unwrap();
        if slot.is_some() {
            return Err(anyhow!("Ya hay una grabación en curso"));
        }
        let engine = match &*state.engine.lock().unwrap() {
            EngineState::Ready(h) => h.clone(),
            EngineState::Loading => {
                return Err(anyhow!("El modelo de transcripción se está cargando; espera unos segundos"))
            }
            EngineState::Failed(e) => return Err(anyhow!("El modelo no se pudo cargar: {e}")),
            EngineState::NotLoaded => {
                return Err(anyhow!("Primero descarga el modelo de transcripción"))
            }
        };
        let settings = state.settings.lock().unwrap().clone();
        let session =
            RecordingSession::start(app, &state.store, engine, &state.models_dir, &settings)?;
        let info = session.info.clone();
        *slot = Some(session);
        info
    };
    emit_recording_status(app);
    notify_meetings_changed(app);
    Ok(info)
}

/// Igual que `start_recording`, pero fuera del hilo principal: abrir los dispositivos
/// de audio puede tardar (y la primera vez, macOS pide permisos).
pub async fn start_recording_async(app: &AppHandle) -> Result<SessionInfo> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || start_recording(&app))
        .await
        .map_err(|e| anyhow!("Error al empezar la grabación: {e}"))?
}

pub async fn stop_recording(app: &AppHandle) -> Result<MeetingMeta> {
    let state = app.state::<AppState>();
    let session = state
        .recording
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| anyhow!("No hay ninguna grabación en curso"))?;
    *state.stopping.lock().unwrap() = Some(session.info.clone());
    emit_recording_status(app);

    let result = tauri::async_runtime::spawn_blocking(move || session.stop()).await;
    *state.stopping.lock().unwrap() = None;
    emit_recording_status(app);
    notify_meetings_changed(app);

    let meta = result.map_err(|e| anyhow!("Error al parar la grabación: {e}"))??;

    after_meeting(app, &meta.id);
    Ok(meta)
}

/// Después de guardar una reunión (grabada o importada): separar las voces, si se
/// puede, y luego las notas, que así ya saben quién dice cada cosa.
fn after_meeting(app: &AppHandle, meeting_id: &str) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    let app = app.clone();
    let id = meeting_id.to_string();
    let has_system_audio = state
        .store
        .dir(&id)
        .map(|d| d.join("system.wav").exists())
        .unwrap_or(false);
    tauri::async_runtime::spawn(async move {
        if settings.diarization_enabled && has_system_audio {
            match diarize_meeting(&app, &id).await {
                Ok(Some(n)) => log::info!("Voces de {id} separadas: {n} personas"),
                Ok(None) => {}
                Err(e) => log::warn!("Separación de voces de {id}: {e:#}"),
            }
        }
        if settings.auto_notes && settings.notes_enabled {
            if let Err(e) = generate_notes(&app, &id).await {
                log::warn!("Notas automáticas: {e:#}");
            }
        }
    });
}

/// Vuelve a transcribir una reunión guardada con otro modelo o idioma (D40), por
/// ejemplo una reunión en catalán grabada con Parakeet. Guarda la transcripción
/// anterior como `transcript.anterior.jsonl` y sigue como al parar una grabación
/// (voces y notas). Devuelve el número de frases.
pub async fn retranscribe_meeting(app: &AppHandle, id: &str, model: &str, language: &str) -> Result<usize> {
    let state = app.state::<AppState>();
    if state.recording.lock().unwrap().is_some() {
        return Err(anyhow!("Para volver a transcribir, para antes la grabación"));
    }
    if !models::speech_model_downloaded(&state.models_dir, model) {
        return Err(anyhow!("Ese modelo no está descargado: descárgalo en Modelos"));
    }
    let dir = state.store.dir(id)?;
    // El motor cargado sirve si es el mismo modelo e idioma; si no, se carga otro solo
    // para esta reunión.
    let shared = match (&*state.engine.lock().unwrap(), &*state.loaded_model.lock().unwrap()) {
        (EngineState::Ready(handle), Some((m, l))) if m == model && l == language => Some(handle.clone()),
        _ => None,
    };
    if state.importing.swap(true, Ordering::SeqCst) {
        return Err(anyhow!("Ya hay otra transcripción en marcha"));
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
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<usize> {
        let started = std::time::Instant::now();
        let (engine, temporary) = match shared {
            Some(handle) => (handle, false),
            None => {
                let (handle, _thread) = worker::spawn(load_speech_engine(&models_dir, &model, &language)?);
                (handle, true)
            }
        };
        progress_emit("transcribing", 0.0, None);
        let result = crate::transcription::offline::transcribe_meeting(&engine, &models_dir, &dir, |p| {
            progress_emit("transcribing", p, None)
        });
        if temporary {
            engine.shutdown();
        }
        let segments = result?;
        let previous = dir.join("transcript.jsonl");
        if previous.exists() {
            std::fs::copy(&previous, dir.join("transcript.anterior.jsonl"))?;
        }
        store.save_transcript(&meeting, &segments)?;
        log::info!(
            "Reunión {meeting} transcrita de nuevo con {model} (idioma «{language}») en {:.0} s: {} frases",
            started.elapsed().as_secs_f64(),
            segments.len()
        );
        Ok(segments.len())
    })
    .await
    .map_err(|e| anyhow!("Error al volver a transcribir: {e}"))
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

/// Importa un fichero de audio como una reunión nueva (D39): lo decodifica, lo guarda
/// como `system.wav` (en persona todos hablan por el mismo canal, y así se separan
/// las voces), lo transcribe y sigue como al parar una grabación. Devuelve el id.
pub async fn import_audio(app: &AppHandle, path: &std::path::Path) -> Result<String> {
    let state = app.state::<AppState>();
    if state.recording.lock().unwrap().is_some() {
        return Err(anyhow!("Para importar audio, para antes la grabación"));
    }
    let engine = match &*state.engine.lock().unwrap() {
        EngineState::Ready(handle) => handle.clone(),
        _ => return Err(anyhow!("El motor de transcripción no está listo: descarga el modelo o espera a que cargue")),
    };
    if state.importing.swap(true, Ordering::SeqCst) {
        return Err(anyhow!("Ya se está importando otro audio"));
    }
    let file = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let emit = {
        let app = app.clone();
        let file = file.clone();
        move |stage: &'static str, progress: f32, meeting_id: Option<String>, error: Option<String>| {
            let _ = app.emit(
                events::IMPORT_PROGRESS,
                events::ImportProgressEvent { file: file.clone(), stage, progress, meeting_id, error },
            );
        }
    };
    emit("decoding", 0.0, None, None);

    let store = state.store.clone();
    let models_dir = state.models_dir.clone();
    let path = path.to_path_buf();
    let progress_emit = emit.clone();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<String> {
        let started = std::time::Instant::now();
        let audio = crate::audio::import::decode_16k(&path)?;
        let duration_ms = audio.len() as u64 * 1_000 / TARGET_SAMPLE_RATE as u64;
        // La fecha de la reunión: la del fichero, que suele ser la de la grabación.
        let started_at = std::fs::metadata(&path)
            .and_then(|m| m.created().or_else(|_| m.modified()))
            .map(chrono::DateTime::<Local>::from)
            .map(|end| end - chrono::Duration::milliseconds(duration_ms as i64))
            .unwrap_or_else(|_| Local::now());
        let (mut meta, dir) = store.create(started_at)?;
        let mut wav = crate::audio::wav::WavRecorder::create(&dir.join("system.wav"), TARGET_SAMPLE_RATE)?;
        wav.write(&audio)?;
        wav.finalize()?;
        meta.duration_ms = duration_ms;
        meta.ended_at = Some(started_at + chrono::Duration::milliseconds(duration_ms as i64));
        store.save_meta(&meta)?;

        progress_emit("transcribing", 0.0, Some(meta.id.clone()), None);
        let vad = crate::transcription::offline::silero_vad(&models_dir)?;
        let segments = crate::transcription::offline::transcribe(&engine, vad, &audio, Channel::System, |p| {
            progress_emit("transcribing", p, Some(meta.id.clone()), None)
        })?;
        store.save_transcript(&meta.id, &segments)?;
        log::info!(
            "Audio importado ({}): {:.0} s en {:.0} s, {} frases → {}",
            path.display(),
            duration_ms as f64 / 1_000.0,
            started.elapsed().as_secs_f64(),
            segments.len(),
            meta.id
        );
        Ok(meta.id)
    })
    .await
    .map_err(|e| anyhow!("Error al importar el audio: {e}"))
    .and_then(|r| r);
    state.importing.store(false, Ordering::SeqCst);
    notify_meetings_changed(app);

    match result {
        Ok(id) => {
            emit("done", 1.0, Some(id.clone()), None);
            after_meeting(app, &id);
            Ok(id)
        }
        Err(e) => {
            emit("error", 0.0, None, Some(format!("{e:#}")));
            Err(e)
        }
    }
}

/// Pregunta a la IA configurada sobre una reunión, con la conversación previa, y
/// guarda la respuesta en `preguntas.json` (D33).
pub async fn ask_meeting(app: &AppHandle, meeting_id: &str, question: &str) -> Result<Vec<crate::meetings::Question>> {
    let state = app.state::<AppState>();
    let question = question.trim();
    if question.is_empty() {
        return Err(anyhow!("Escribe una pregunta"));
    }
    let settings = state.settings.lock().unwrap().clone();
    let meta = state.store.load_meta(meeting_id)?;
    let segments = state.store.load_transcript(meeting_id)?;
    if segments.iter().all(|s| s.echo) {
        return Err(anyhow!("La reunión no tiene transcripción"));
    }
    let notes = state.store.load_notes(meeting_id)?;
    let mut questions = state.store.load_questions(meeting_id)?;
    let history: Vec<(String, String)> = questions.iter().map(|q| (q.question.clone(), q.answer.clone())).collect();
    let (system, user) = prompts::ask(&meta, &segments, notes.as_deref(), &history, question, &settings.user_name);
    let started = std::time::Instant::now();
    let answer = providers::complete(&settings, &system, &user).await?;
    log::info!(
        "Pregunta sobre {meeting_id} respondida con {:?} en {:.0} s",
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

/// Separa las voces de «Otros» de una reunión guardada y asigna una persona a cada
/// frase del sistema (D31). Devuelve cuántas personas hay, o `None` si no se puede
/// (faltan los modelos o no hay audio del sistema).
pub async fn diarize_meeting(app: &AppHandle, meeting_id: &str) -> Result<Option<usize>> {
    let state = app.state::<AppState>();
    if !models::status(&state.models_dir).diarization_ready {
        log::info!("Sin modelos de separación de voces: no se separan las voces de {meeting_id}");
        return Ok(None);
    }
    let dir = state.store.dir(meeting_id)?;
    if !dir.join("system.wav").exists() {
        return Err(anyhow!("La reunión ya no tiene el audio del sistema: no se pueden separar las voces"));
    }
    let models_dir = state.models_dir.clone();
    let store = state.store.clone();
    let user_name = state.settings.lock().unwrap().user_name.clone();
    let id = meeting_id.to_string();
    let count = tauri::async_runtime::spawn_blocking(move || {
        crate::diarization::diarize_saved(&store, &models_dir, &id, &user_name)
    })
    .await
    .map_err(|e| anyhow!("Error al separar las voces: {e}"))??;
    auto_export(&state, meeting_id);
    notify_meetings_changed(app);
    Ok(Some(count))
}

/// Para la grabación en curso de forma síncrona (al salir de la app).
pub fn stop_recording_blocking(app: &AppHandle) {
    let state = app.state::<AppState>();
    let session = state.recording.lock().unwrap().take();
    if let Some(session) = session {
        if let Err(e) = session.stop() {
            log::error!("Error al guardar la grabación al salir: {e:#}");
        }
    }
}

/// Exporta la reunión a la carpeta de Ajustes, si hay una (D38). Solo las reuniones con
/// notas; un fallo se apunta en el log y no interrumpe lo demás.
pub fn auto_export(state: &AppState, id: &str) {
    let folder = state.settings.lock().unwrap().export_folder.trim().to_string();
    if folder.is_empty() {
        return;
    }
    if !matches!(state.store.load_notes(id), Ok(Some(notes)) if !notes.trim().is_empty()) {
        return;
    }
    match state.store.export_to_folder(id, std::path::Path::new(&folder)) {
        Ok(path) => log::info!("Reunión {id} exportada a {}", path.display()),
        Err(e) => log::warn!("No se pudo exportar la reunión {id}: {e:#}"),
    }
}

/// Genera (o regenera) las notas finales de una reunión y las guarda en `notes.md`.
pub async fn generate_notes(app: &AppHandle, meeting_id: &str) -> Result<String> {
    let state = app.state::<AppState>();
    if !state.notes_jobs.lock().unwrap().insert(meeting_id.to_string()) {
        return Err(anyhow!("Ya se están generando las notas de esta reunión"));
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
            return Err(anyhow!("La reunión no tiene transcripción"));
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
        );
        let started = std::time::Instant::now();
        let markdown = providers::complete(&settings, &system, &user).await?;
        log::info!(
            "Notas de {meeting_id} generadas con {:?} en {:.0} s ({} caracteres)",
            settings.notes_provider,
            started.elapsed().as_secs_f64(),
            markdown.chars().count()
        );
        let (markdown, voice_names) = prompts::split_voice_names(&markdown);
        let (markdown, chosen) = templates::split_used(&markdown, &settings.custom_templates);
        state.store.save_notes(meeting_id, &markdown)?;
        let used = if template == templates::AUTOMATIC {
            log::info!("Plantilla elegida por la IA: {}", chosen.as_deref().unwrap_or("ninguna"));
            chosen
        } else {
            Some(template.clone())
        };
        state.store.set_template_used(meeting_id, used)?;
        if segments.iter().any(|s| s.speaker.is_some()) {
            // Solo para las personas que salen en la transcripción (D35).
            let suggestions = voice_names
                .into_iter()
                .filter(|(n, _)| segments.iter().any(|s| s.speaker == Some(*n)))
                .collect();
            let meta = state.store.set_speaker_suggestions(meeting_id, suggestions)?;
            if !meta.speaker_suggestions.is_empty() {
                log::info!("La IA sugiere {} nombres para las voces", meta.speaker_suggestions.len());
            }
        }
        if meta.title.starts_with("Reunión del ") {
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
