//! Tauri commands: the "commands" half of the UI ↔ core contract
//! (see `docs/architecture.md`). The equivalent TypeScript types
//! live in `src/types.ts`.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::meetings::{MeetingDetail, MeetingMeta, MeetingSummary};
use crate::models::{self, ModelStatus};
use crate::notes::providers::{self, ProviderCheck};
use crate::session::SessionInfo;
use crate::settings::{self, Settings};
use crate::shell;
use crate::state::{self, AppState, EngineStatus, RecordingStatus};

/// Errors reach the UI as text.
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
    quick_note_shortcut: String,
    meetings_dir: String,
    logs_dir: String,
    /// App language that matches the system, for "System" in Settings (D48).
    system_language: String,
    /// `macos`, `windows` or `linux`: which setup steps apply (D84).
    platform: String,
}

#[tauri::command]
pub fn get_app_info(app: AppHandle, state: State<'_, AppState>) -> AppInfo {
    let package = app.package_info();
    AppInfo {
        name: package.name.clone(),
        version: package.version.to_string(),
        toggle_shortcut: shell::TOGGLE_WINDOW_SHORTCUT_LABEL.to_string(),
        record_shortcut: shell::TOGGLE_RECORDING_SHORTCUT_LABEL.to_string(),
        quick_note_shortcut: shell::QUICK_NOTE_SHORTCUT_LABEL.to_string(),
        meetings_dir: state.store.root().to_string_lossy().to_string(),
        logs_dir: app
            .path()
            .app_log_dir()
            .map(|d| d.to_string_lossy().to_string())
            .unwrap_or_default(),
        system_language: crate::i18n::system_language().to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}

// ── Models and engine ───────────────────────────────────────────────────────

#[tauri::command]
pub fn get_model_status(state: State<'_, AppState>) -> ModelStatus {
    state.model_status()
}

#[tauri::command]
pub async fn download_models(app: AppHandle) -> CmdResult<()> {
    state::download_models(&app).await.map_err(err)
}

#[tauri::command]
pub fn get_engine_status(state: State<'_, AppState>) -> EngineStatus {
    state.engine_status()
}

// ── Recording ───────────────────────────────────────────────────────────────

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

/// Quick note (D59): starts one of its own, or marks the start or the end of a fragment of
/// the recording in progress. See `state::toggle_quick_note`.
#[tauri::command]
pub async fn toggle_quick_note(app: AppHandle) -> CmdResult<state::QuickNoteOutcome> {
    state::toggle_quick_note(&app).await.map_err(err)
}

/// Discards the start of a quick note taken from the recording in progress.
#[tauri::command]
pub fn cancel_quick_note(app: AppHandle) {
    state::cancel_quick_note(&app);
}

/// The final sentences of the recording in progress so far, for the Recording view to
/// catch up when the window is shown again or opened during a recording.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTranscript {
    meeting_id: String,
    segments: Vec<crate::meetings::Segment>,
}

/// `None` when nothing is recording. Async, so the main thread never waits for the
/// recording's lock, which a recording that is starting holds while it opens the devices.
#[tauri::command]
pub async fn get_live_transcript(app: AppHandle) -> Option<LiveTranscript> {
    let state = app.state::<AppState>();
    let recording = state.recording.lock().unwrap();
    recording.as_ref().map(|session| LiveTranscript {
        meeting_id: session.info.meeting_id.clone(),
        segments: session.segments(),
    })
}

// ── Meetings ────────────────────────────────────────────────────────────────

/// Lists the meetings; with `query`, only those that contain it in the title, notes
/// or transcript.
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

/// Moves the meeting to the Trash. The one being recorded cannot be deleted.
#[tauri::command]
pub fn delete_meeting(app: AppHandle, state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let recording_id = state.recording_status().session.map(|s| s.meeting_id);
    if recording_id.as_deref() == Some(id.as_str()) {
        return Err(tr!("errors.deleteWhileRecording"));
    }
    state.store.delete(&id).map_err(err)?;
    state::notify_meetings_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn get_meeting(state: State<'_, AppState>, id: String) -> CmdResult<MeetingDetail> {
    let mut detail = state.store.detail(&id).map_err(err)?;
    detail.processing = state.processing(&id);
    Ok(detail)
}

/// Separates the voices of an already saved meeting. Returns how many people there
/// are, or `None` if the models or the system audio are missing.
#[tauri::command]
pub async fn diarize_meeting(app: AppHandle, id: String) -> CmdResult<Option<usize>> {
    state::diarize_meeting(&app, &id).await.map_err(err)
}

/// Conversation with the AI about a meeting.
#[tauri::command]
pub fn get_questions(state: State<'_, AppState>, id: String) -> CmdResult<Vec<crate::meetings::Question>> {
    state.store.load_questions(&id).map_err(err)
}

/// Asks a question about the meeting and returns the whole conversation.
#[tauri::command]
pub async fn ask_meeting(app: AppHandle, id: String, question: String) -> CmdResult<Vec<crate::meetings::Question>> {
    state::ask_meeting(&app, &id, &question).await.map_err(err)
}

/// Deletes the conversation with the AI about a meeting.
#[tauri::command]
pub fn clear_questions(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    state.store.save_questions(&id, &[]).map_err(err)
}

/// Disk space used by meetings and models (D34). `days` sets which meetings count as
/// "old" so their audio can be freed.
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

/// Moves a meeting's audio to the Trash. Returns the bytes freed.
#[tauri::command]
pub fn delete_meeting_audio(app: AppHandle, state: State<'_, AppState>, id: String) -> CmdResult<u64> {
    if state.recording_status().session.is_some_and(|s| s.meeting_id == id) {
        return Err(tr!("errors.deleteAudioWhileRecording"));
    }
    let freed = state.store.delete_audio(&id).map_err(err)?;
    state::notify_meetings_changed(&app);
    Ok(freed)
}

/// Moves the audio of meetings older than `days` days to the Trash.
#[tauri::command]
pub fn delete_old_audio(app: AppHandle, state: State<'_, AppState>, days: i64) -> CmdResult<u64> {
    let freed = state.store.delete_old_audio(days.max(1)).map_err(err)?;
    state::notify_meetings_changed(&app);
    Ok(freed)
}

/// Exports the meeting to Markdown (notes and transcript). The save dialog is opened
/// here, not in the window, so the window never chooses a path (S3). Returns the path
/// written, or `None` if the user cancelled.
#[tauri::command]
pub async fn export_meeting(app: AppHandle, id: String) -> CmdResult<Option<String>> {
    let state = app.state::<AppState>();
    let meta = state.store.load_meta(&id).map_err(err)?;
    let default_name = crate::meetings::export_file_name(&meta);
    let dialog_app = app.clone();
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .add_filter("Markdown", &["md"])
            .set_file_name(default_name)
            .blocking_save_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(chosen) = chosen else { return Ok(None) };
    let path = chosen.into_path().map_err(|e| e.to_string())?;
    // Second line of defence: whatever the dialog returns, only Markdown files.
    crate::meetings::check_export_path(&path).map_err(err)?;
    let notes = state.store.load_notes(&id).map_err(err)?;
    let segments = state.store.load_transcript(&id).map_err(err)?;
    let markdown = crate::meetings::export_markdown(&meta, notes.as_deref(), &segments);
    std::fs::write(&path, markdown)
        .map_err(|e| tr!("errors.exportWriteFailed", path = path.display(), error = e))?;
    Ok(Some(path.to_string_lossy().to_string()))
}

/// Exports the transcript as subtitles (`.srt` or `.vtt`, by the extension chosen in
/// the save dialog the core opens). Returns the path written, or `None` if cancelled.
#[tauri::command]
pub async fn export_subtitles(app: AppHandle, id: String) -> CmdResult<Option<String>> {
    let state = app.state::<AppState>();
    let meta = state.store.load_meta(&id).map_err(err)?;
    let default_name = crate::meetings::export_file_name(&meta).trim_end_matches(".md").to_string() + ".srt";
    let dialog_app = app.clone();
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .add_filter("SubRip (.srt)", &["srt"])
            .add_filter("WebVTT (.vtt)", &["vtt"])
            .set_file_name(default_name)
            .blocking_save_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(chosen) = chosen else { return Ok(None) };
    let path = chosen.into_path().map_err(|e| e.to_string())?;
    // Second line of defence, as for Markdown: only subtitle files.
    crate::meetings::check_subtitles_path(&path).map_err(err)?;
    let format = crate::meetings::SubtitleFormat::of(&path).ok_or_else(|| tr!("errors.exportNotSubtitles"))?;
    let segments = state.store.load_transcript(&id).map_err(err)?;
    let words = crate::meetings::SpeakerWords::in_language(crate::i18n::current());
    let text = crate::meetings::export_subtitles(&meta, &segments, format, &words);
    std::fs::write(&path, text).map_err(|e| tr!("errors.exportWriteFailed", path = path.display(), error = e))?;
    Ok(Some(path.to_string_lossy().to_string()))
}

/// Available notes templates. The built-in structures come in `lang` (the window's
/// language, which may not have reached the core yet) or, without it, the app's.
#[tauri::command]
pub fn list_templates(state: State<'_, AppState>, lang: Option<String>) -> Vec<crate::notes::templates::TemplateInfo> {
    let custom = state.settings.lock().unwrap().custom_templates.clone();
    let lang = lang.as_deref().map(|l| crate::i18n::effective(l)).unwrap_or_else(crate::i18n::current);
    crate::notes::templates::list(&custom, lang)
}

/// Picks the notes template for a meeting (`null`: the default one).
#[tauri::command]
pub fn set_meeting_template(
    state: State<'_, AppState>,
    id: String,
    template: Option<String>,
) -> CmdResult<MeetingMeta> {
    state.store.set_template(&id, template).map_err(err)
}

/// Names a detected speaker (empty to clear the name).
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

/// Accepts all the speaker names suggested by the AI (D35).
#[tauri::command]
pub fn accept_speaker_suggestions(state: State<'_, AppState>, id: String) -> CmdResult<MeetingMeta> {
    let meta = state.store.accept_speaker_suggestions(&id).map_err(err)?;
    state::auto_export(&state, &id);
    Ok(meta)
}

/// Dismisses the name the AI suggests for a speaker.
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

/// Imports an audio file (for example, a voice memo from a phone) as a new meeting
/// (D39). Returns its id.
#[tauri::command]
pub async fn import_audio(app: AppHandle, path: String) -> CmdResult<String> {
    state::import_audio(&app, std::path::Path::new(&path)).await.map_err(err)
}

/// Imports the audio of a URL (YouTube, Vimeo, podcasts...) as a new meeting (D52).
/// Returns its id.
#[tauri::command]
pub async fn import_url(app: AppHandle, url: String) -> CmdResult<String> {
    state::import_url(&app, &url).await.map_err(err)
}

/// Transcribes a meeting again with another model or language (D40). Returns the
/// number of sentences.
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

/// Audio extensions that can be imported, for the open dialog.
#[tauri::command]
pub fn import_extensions() -> Vec<&'static str> {
    crate::audio::import::EXTENSIONS.to_vec()
}

/// Opens the logs folder (About, "Acerca de").
#[tauri::command]
pub fn open_logs_folder(app: AppHandle) -> CmdResult<()> {
    let dir = app.path().app_log_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// What "Report a problem" fills in (About): the system, the setup and the end of
/// the log, which the window shows and lets the user edit before anything leaves the app.
#[tauri::command]
pub async fn get_feedback_info(app: AppHandle) -> CmdResult<crate::feedback::FeedbackInfo> {
    use crate::feedback::{self, LOG_TAIL_CHARS, LOG_TAIL_LINES};
    let settings = app.state::<AppState>().settings.lock().unwrap().clone();
    // The file tauri-plugin-log writes with its default target (lib.rs).
    let log_file = app
        .path()
        .app_log_dir()
        .ok()
        .map(|dir| dir.join(format!("{}.log", app.package_info().name)));
    let home = app.path().home_dir().ok().map(|h| h.to_string_lossy().into_owned());
    // Off the main thread: reading the log, and `os_info`, which runs `lsb_release` on Linux.
    tauri::async_runtime::spawn_blocking(move || {
        let text = log_file
            .and_then(|file| std::fs::read(file).ok())
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default();
        feedback::FeedbackInfo {
            system: feedback::system_description(),
            setup: feedback::setup_description(&settings),
            log: feedback::log_tail(&text, home.as_deref(), LOG_TAIL_LINES, LOG_TAIL_CHARS),
        }
    })
    .await
    .map_err(|e| e.to_string())
}

// ── Settings ────────────────────────────────────────────────────────────────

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
        return Err(tr!("errors.changeModelWhileRecording"));
    }
    settings.save(&state.settings_path).map_err(err)?;
    *state.settings.lock().unwrap() = settings.clone();
    if previous.app_language != settings.app_language {
        crate::i18n::set_language(&settings.app_language);
        shell::refresh_tray(&app);
    }
    if engine_changed {
        state::reload_engine(&app).map_err(err)?;
    }
    Ok(settings)
}

/// Transcription model catalog, with what has been downloaded (D40).
#[tauri::command]
pub fn list_speech_models(state: State<'_, AppState>) -> Vec<models::SpeechModelInfo> {
    models::speech_models(&state.models_dir)
}

#[tauri::command]
pub async fn download_speech_model(app: AppHandle, id: String) -> CmdResult<()> {
    state::download_speech_model(&app, &id).await.map_err(err)
}

/// Deletes a downloaded Whisper model (not the one in use).
#[tauri::command]
pub fn delete_speech_model(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    if state.settings.lock().unwrap().speech_model == id {
        return Err(tr!("errors.modelInUse"));
    }
    models::delete_speech_model(&state.models_dir, &id).map_err(err)
}

/// Which API keys are saved in the Keychain, by account (never the keys).
#[tauri::command]
pub fn get_secrets_status() -> std::collections::BTreeMap<&'static str, bool> {
    providers::secret_accounts()
        .into_iter()
        .map(|account| (account, settings::has_secret(account)))
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetSecretArgs {
    /// Keychain account, from the connector's `apiKey` field.
    account: String,
    /// Empty to delete the key.
    value: String,
}

#[tauri::command]
pub fn set_secret(args: SetSecretArgs) -> CmdResult<std::collections::BTreeMap<&'static str, bool>> {
    settings::set_secret(&args.account, &args.value).map_err(err)?;
    Ok(get_secrets_status())
}

/// The AI connectors and their fields, to build the settings (D51).
#[tauri::command]
pub fn list_connectors() -> Vec<providers::ConnectorInfo> {
    providers::describe()
}

/// "Test connection": checks the provider with the settings being edited, without
/// generating anything.
#[tauri::command]
pub async fn check_notes_provider(settings: Settings) -> ProviderCheck {
    providers::check(&settings).await
}

// ── Meeting detection (D64) ─────────────────────────────────────────────────

/// The meeting apps that can be watched; empty where detection does not exist yet.
#[tauri::command]
pub fn list_meeting_apps() -> Vec<crate::detection::MeetingAppInfo> {
    crate::detection::meeting_apps()
}

/// What the detection panel shows now, for a panel that has just loaded.
#[tauri::command]
pub fn get_detection_panel(app: AppHandle) -> crate::detection::Panel {
    crate::detection::current_panel(&app)
}

/// The panel's buttons: `record`, `dismiss` ("Not now") or `keep` ("Keep recording").
#[tauri::command]
pub fn detection_action(app: AppHandle, action: String) -> CmdResult<()> {
    crate::detection::act(&app, &action).map_err(err)
}

/// The input devices for "Microphone" in Settings, with the system's default marked.
#[tauri::command]
pub fn list_microphones() -> Vec<crate::audio::capture::Microphone> {
    crate::audio::capture::microphones()
}

// ── First-run setup (D84) ───────────────────────────────────────────────────

/// Opens the microphone and the system audio for a few seconds, so macOS asks for
/// their permissions, sends their levels as `audio-level` events and says what each
/// one heard (D84). Not while recording.
#[tauri::command]
pub async fn test_audio(app: AppHandle) -> CmdResult<crate::audio::check::AudioCheck> {
    let state = app.state::<AppState>();
    state.begin_sound_test().map_err(err)?;
    let microphone = state.settings.lock().unwrap().microphone.clone();
    let emitter = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        crate::audio::check::check_sources(&microphone, crate::audio::check::TEST_DURATION, |mic, system| {
            let _ = emitter.emit(crate::events::AUDIO_LEVEL, crate::events::AudioLevelEvent { mic, system });
        })
    })
    .await
    .map_err(|e| e.to_string());
    state.end_sound_test();
    result
}

/// Opens the microphone (`microphone`) or system audio (`systemAudio`) pane of
/// System Settings. Does nothing outside macOS.
#[tauri::command]
pub fn open_privacy_settings(app: AppHandle, pane: String) -> CmdResult<()> {
    let url = crate::audio::check::privacy_url(&pane).ok_or_else(|| tr!("errors.unknownPrivacyPane", pane = pane))?;
    if cfg!(target_os = "macos") {
        app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ── Connect your AI (D85) ────────────────────────────────────────────────────

/// What Settings → "Connect your AI" shows: the program's path and each client's setup.
#[tauri::command]
pub async fn get_mcp_setup() -> CmdResult<crate::mcp::setup::McpSetup> {
    // Off the main thread: finding the program's path reads the file system.
    let command = tauri::async_runtime::spawn_blocking(crate::mcp::setup::server_command)
        .await
        .map_err(|e| e.to_string())?
        .map_err(err)?;
    Ok(crate::mcp::setup::McpSetup::for_command(&command, cfg!(windows)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Channel;
    use crate::meetings::Segment;

    #[test]
    fn the_live_transcript_has_the_names_the_window_reads() {
        // `LiveTranscript` in `src/types.ts`.
        let live = LiveTranscript {
            meeting_id: "2026-12-03_100000".into(),
            segments: vec![Segment {
                id: "mic-0".into(),
                channel: Channel::Mic,
                start_ms: 0,
                end_ms: 2_500,
                text: "Buenos días a todos.".into(),
                echo: false,
                speaker: None,
            }],
        };
        assert_eq!(
            serde_json::to_value(&live).unwrap(),
            serde_json::json!({
                "meetingId": "2026-12-03_100000",
                "segments": [{
                    "id": "mic-0", "channel": "mic", "startMs": 0, "endMs": 2_500,
                    "text": "Buenos días a todos.", "echo": false
                }]
            })
        );
    }
}
