//! Commands de Tauri: la mitad «órdenes» del contrato interfaz ↔ núcleo
//! (ver `docs/architecture.md`). Los tipos equivalentes en
//! TypeScript están en `src/types.ts`.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::meetings::{MeetingDetail, MeetingMeta, MeetingSummary};
use crate::models::{self, ModelStatus};
use crate::notes::providers::{self, ProviderCheck};
use crate::session::SessionInfo;
use crate::settings::{self, SecretKind, Settings};
use crate::shell;
use crate::state::{self, AppState, EngineStatus, RecordingStatus};

/// Los errores llegan a la interfaz como texto.
type CmdResult<T> = Result<T, String>;

fn err(e: anyhow::Error) -> String {
    format!("{e:#}")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    name: String,
    version: String,
    toggle_shortcut: String,
    record_shortcut: String,
    meetings_dir: String,
    logs_dir: String,
}

#[tauri::command]
pub fn get_app_info(app: AppHandle, state: State<'_, AppState>) -> AppInfo {
    let package = app.package_info();
    AppInfo {
        name: package.name.clone(),
        version: package.version.to_string(),
        toggle_shortcut: shell::TOGGLE_WINDOW_SHORTCUT_LABEL.to_string(),
        record_shortcut: shell::TOGGLE_RECORDING_SHORTCUT_LABEL.to_string(),
        meetings_dir: state.store.root().to_string_lossy().to_string(),
        logs_dir: app
            .path()
            .app_log_dir()
            .map(|d| d.to_string_lossy().to_string())
            .unwrap_or_default(),
    }
}

// ── Modelos y motor ─────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_model_status(state: State<'_, AppState>) -> ModelStatus {
    models::status(&state.models_dir)
}

#[tauri::command]
pub async fn download_models(app: AppHandle) -> CmdResult<()> {
    state::download_models(&app).await.map_err(err)
}

#[tauri::command]
pub fn get_engine_status(state: State<'_, AppState>) -> EngineStatus {
    state.engine_status()
}

// ── Grabación ───────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_recording_status(state: State<'_, AppState>) -> RecordingStatus {
    state.recording_status()
}

#[tauri::command]
pub async fn start_recording(app: AppHandle) -> CmdResult<SessionInfo> {
    state::start_recording_async(&app).await.map_err(err)
}

#[tauri::command]
pub async fn stop_recording(app: AppHandle) -> CmdResult<MeetingMeta> {
    state::stop_recording(&app).await.map_err(err)
}

// ── Reuniones ───────────────────────────────────────────────────────────────

/// Lista las reuniones; con `query`, solo las que lo contienen en el título, las notas
/// o la transcripción.
#[tauri::command]
pub fn list_meetings(
    state: State<'_, AppState>,
    query: Option<String>,
) -> CmdResult<Vec<MeetingSummary>> {
    match query {
        Some(q) if !q.trim().is_empty() => state.store.search(&q).map_err(err),
        _ => state.store.list().map_err(err),
    }
}

/// Mueve la reunión a la Papelera. No se puede borrar la que se está grabando.
#[tauri::command]
pub fn delete_meeting(app: AppHandle, state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let recording_id = state.recording_status().session.map(|s| s.meeting_id);
    if recording_id.as_deref() == Some(id.as_str()) {
        return Err("No se puede borrar la reunión que se está grabando".into());
    }
    state.store.delete(&id).map_err(err)?;
    state::notify_meetings_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn get_meeting(state: State<'_, AppState>, id: String) -> CmdResult<MeetingDetail> {
    state.store.detail(&id).map_err(err)
}

/// Separa las voces de una reunión ya guardada. Devuelve cuántas personas hay, o
/// `None` si faltan los modelos o el audio del sistema.
#[tauri::command]
pub async fn diarize_meeting(app: AppHandle, id: String) -> CmdResult<Option<usize>> {
    state::diarize_meeting(&app, &id).await.map_err(err)
}

/// Conversación con la IA sobre una reunión.
#[tauri::command]
pub fn get_questions(state: State<'_, AppState>, id: String) -> CmdResult<Vec<crate::meetings::Question>> {
    state.store.load_questions(&id).map_err(err)
}

/// Hace una pregunta sobre la reunión y devuelve la conversación completa.
#[tauri::command]
pub async fn ask_meeting(app: AppHandle, id: String, question: String) -> CmdResult<Vec<crate::meetings::Question>> {
    state::ask_meeting(&app, &id, &question).await.map_err(err)
}

/// Borra la conversación con la IA sobre una reunión.
#[tauri::command]
pub fn clear_questions(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    state.store.save_questions(&id, &[]).map_err(err)
}

/// Espacio de las reuniones y de los modelos (D34). `days` marca qué reuniones son
/// «antiguas» para liberar su audio.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    #[serde(flatten)]
    meetings: crate::meetings::Storage,
    models_bytes: u64,
}

#[tauri::command]
pub fn get_storage(state: State<'_, AppState>, days: i64) -> CmdResult<StorageInfo> {
    let models_bytes = models::status(&state.models_dir);
    Ok(StorageInfo {
        meetings: state.store.storage(days).map_err(err)?,
        models_bytes: models_bytes.total_bytes - models_bytes.missing_bytes,
    })
}

/// Manda a la Papelera el audio de una reunión. Devuelve los bytes liberados.
#[tauri::command]
pub fn delete_meeting_audio(app: AppHandle, state: State<'_, AppState>, id: String) -> CmdResult<u64> {
    if state.recording_status().session.is_some_and(|s| s.meeting_id == id) {
        return Err("No se puede borrar el audio de la reunión que se está grabando".into());
    }
    let freed = state.store.delete_audio(&id).map_err(err)?;
    state::notify_meetings_changed(&app);
    Ok(freed)
}

/// Manda a la Papelera el audio de las reuniones de más de `days` días.
#[tauri::command]
pub fn delete_old_audio(app: AppHandle, state: State<'_, AppState>, days: i64) -> CmdResult<u64> {
    let freed = state.store.delete_old_audio(days.max(1)).map_err(err)?;
    state::notify_meetings_changed(&app);
    Ok(freed)
}

/// Exporta la reunión a Markdown (notas y transcripción) en `path`.
#[tauri::command]
pub fn export_meeting(state: State<'_, AppState>, id: String, path: String) -> CmdResult<()> {
    let meta = state.store.load_meta(&id).map_err(err)?;
    let notes = state.store.load_notes(&id).map_err(err)?;
    let segments = state.store.load_transcript(&id).map_err(err)?;
    let markdown = crate::meetings::export_markdown(&meta, notes.as_deref(), &segments);
    std::fs::write(&path, markdown).map_err(|e| format!("No se pudo guardar {path}: {e}"))
}

/// Plantillas de notas disponibles.
#[tauri::command]
pub fn list_templates(state: State<'_, AppState>) -> Vec<crate::notes::templates::TemplateInfo> {
    let custom = state.settings.lock().unwrap().custom_templates.clone();
    crate::notes::templates::list(&custom)
}

/// Elige la plantilla de notas de una reunión (`null`: la de por defecto).
#[tauri::command]
pub fn set_meeting_template(
    state: State<'_, AppState>,
    id: String,
    template: Option<String>,
) -> CmdResult<MeetingMeta> {
    state.store.set_template(&id, template).map_err(err)
}

/// Pone nombre a una persona detectada (vacío para quitarlo).
#[tauri::command]
pub fn set_speaker_name(
    state: State<'_, AppState>,
    id: String,
    speaker: u32,
    name: String,
) -> CmdResult<MeetingMeta> {
    let meta = state.store.set_speaker_name(&id, speaker, &name).map_err(err)?;
    state::auto_export(&state, &id);
    Ok(meta)
}

/// Acepta todos los nombres que sugiere la IA para las voces (D35).
#[tauri::command]
pub fn accept_speaker_suggestions(state: State<'_, AppState>, id: String) -> CmdResult<MeetingMeta> {
    let meta = state.store.accept_speaker_suggestions(&id).map_err(err)?;
    state::auto_export(&state, &id);
    Ok(meta)
}

/// Descarta el nombre que sugiere la IA para una voz.
#[tauri::command]
pub fn dismiss_speaker_suggestion(
    state: State<'_, AppState>,
    id: String,
    speaker: u32,
) -> CmdResult<MeetingMeta> {
    state.store.dismiss_speaker_suggestion(&id, speaker).map_err(err)
}

#[tauri::command]
pub fn set_participants(
    state: State<'_, AppState>,
    id: String,
    participants: Vec<String>,
) -> CmdResult<MeetingMeta> {
    let meta = state.store.set_participants(&id, &participants).map_err(err)?;
    state::auto_export(&state, &id);
    Ok(meta)
}

#[tauri::command]
pub fn rename_meeting(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    title: String,
) -> CmdResult<MeetingMeta> {
    let meta = state.store.rename(&id, &title).map_err(err)?;
    state::auto_export(&state, &id);
    state::notify_meetings_changed(&app);
    Ok(meta)
}

#[tauri::command]
pub async fn generate_notes(app: AppHandle, id: String) -> CmdResult<String> {
    state::generate_notes(&app, &id).await.map_err(err)
}

#[tauri::command]
pub fn open_meeting_folder(app: AppHandle, id: String) -> CmdResult<()> {
    let state = app.state::<AppState>();
    let dir = state.store.dir(&id).map_err(err)?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_meetings_folder(app: AppHandle) -> CmdResult<()> {
    let state = app.state::<AppState>();
    let root = state.store.root().to_path_buf();
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(root.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Importa un fichero de audio (por ejemplo, una nota de voz del móvil) como reunión
/// nueva (D39). Devuelve su id.
#[tauri::command]
pub async fn import_audio(app: AppHandle, path: String) -> CmdResult<String> {
    state::import_audio(&app, std::path::Path::new(&path)).await.map_err(err)
}

/// Vuelve a transcribir una reunión con otro modelo o idioma (D40). Devuelve el número
/// de frases.
#[tauri::command]
pub async fn retranscribe_meeting(
    app: AppHandle,
    id: String,
    model: String,
    language: Option<String>,
) -> CmdResult<usize> {
    state::retranscribe_meeting(&app, &id, &model, language.as_deref().unwrap_or(""))
        .await
        .map_err(err)
}

/// Extensiones de audio que se pueden importar, para el diálogo de abrir.
#[tauri::command]
pub fn import_extensions() -> Vec<&'static str> {
    crate::audio::import::EXTENSIONS.to_vec()
}

/// Abre la carpeta de los logs (Acerca de).
#[tauri::command]
pub fn open_logs_folder(app: AppHandle) -> CmdResult<()> {
    let dir = app.path().app_log_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

// ── Ajustes ─────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, state: State<'_, AppState>, settings: Settings) -> CmdResult<Settings> {
    settings.validate().map_err(err)?;
    let previous = state.settings.lock().unwrap().clone();
    let engine_changed = previous.speech_model != settings.speech_model
        || previous.transcription_language != settings.transcription_language;
    if engine_changed && state.recording.lock().unwrap().is_some() {
        return Err("No se puede cambiar de modelo mientras se graba".into());
    }
    settings.save(&state.settings_path).map_err(err)?;
    *state.settings.lock().unwrap() = settings.clone();
    if engine_changed {
        state::reload_engine(&app).map_err(err)?;
    }
    Ok(settings)
}

/// Catálogo de modelos de transcripción, con lo descargado (D40).
#[tauri::command]
pub fn list_speech_models(state: State<'_, AppState>) -> Vec<models::SpeechModelInfo> {
    models::speech_models(&state.models_dir)
}

#[tauri::command]
pub async fn download_speech_model(app: AppHandle, id: String) -> CmdResult<()> {
    state::download_speech_model(&app, &id).await.map_err(err)
}

/// Borra un modelo Whisper descargado (no el que está en uso).
#[tauri::command]
pub fn delete_speech_model(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    if state.settings.lock().unwrap().speech_model == id {
        return Err("Es el modelo en uso: elige otro antes de borrarlo".into());
    }
    models::delete_speech_model(&state.models_dir, &id).map_err(err)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretsStatus {
    anthropic_api_key: bool,
    openai_api_key: bool,
}

#[tauri::command]
pub fn get_secrets_status() -> SecretsStatus {
    SecretsStatus {
        anthropic_api_key: settings::has_secret(SecretKind::AnthropicApiKey),
        openai_api_key: settings::has_secret(SecretKind::OpenaiApiKey),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetSecretArgs {
    kind: SecretKind,
    /// Vacío para borrar la clave.
    value: String,
}

#[tauri::command]
pub fn set_secret(args: SetSecretArgs) -> CmdResult<SecretsStatus> {
    settings::set_secret(args.kind, &args.value).map_err(err)?;
    Ok(get_secrets_status())
}

/// «Probar conexión»: comprueba el proveedor con los ajustes que se están editando,
/// sin generar nada.
#[tauri::command]
pub async fn check_notes_provider(settings: Settings) -> ProviderCheck {
    providers::check(&settings).await
}
