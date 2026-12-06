//! Nokoe core.
//!
//! Menu bar app that captures the microphone and system audio, transcribes them
//! locally with Parakeet sentence by sentence, and generates notes with AI.
//!
//! - `audio`: capture, resampling to 16 kHz, WAV and levels.
//! - `transcription`: engine (Parakeet), VAD segmenter, transcription thread, echo.
//! - `session`: a recording in progress, which ties all of the above together.
//! - `meetings`: meeting storage in folders.
//! - `notes`: prompts and AI providers for the notes.
//! - `models`: local model downloads.
//! - `settings`: settings and keys in the Keychain.
//! - `state`: global state and actions; `commands`: the API for the UI;
//!   `events`: events sent to the UI; `shell`: menu bar and shortcuts.
//! - `i18n`: the app language for the core's texts (menu, titles, messages).
//! - `detection`: offers to record when a meeting app opens the microphone (D64).
//! - `rename`: moves what meeting-notes left to Nokoe's places (D70).

// First, so that every module can use `tr!`.
#[macro_use]
pub mod i18n;
pub mod audio;
pub mod commands;
pub mod detection;
pub mod diarization;
pub mod events;
pub mod meetings;
pub mod models;
pub mod notes;
pub mod openpgp;
pub mod rename;
pub mod session;
pub mod settings;
pub mod shell;
pub mod state;
pub mod transcription;
pub mod ytdlp;

use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();

    // Single instance: opening the app again shows the window of the one that is already
    // running (closing the window only hides it, and the app stays in the tray). Without
    // this, the second instance would try to register the global shortcuts again and fail
    // at startup. It has to be the first plugin.
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
        // `nokoe --toggle-recording` and friends (Shortcuts, Raycast): do it
        // without showing the window. Otherwise, opening the app again shows it.
        match shell::cli_action(&args) {
            Some(action) => shell::run_cli_action(app, action),
            None => shell::show_main_window(app),
        }
    }));

    builder
        .plugin(
            tauri_plugin_log::Builder::new()
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .level(log::LevelFilter::Info)
                // The inference libraries are very verbose at INFO.
                .level_for("transcribe_rs", log::LevelFilter::Warn)
                .level_for("ort", log::LevelFilter::Warn)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        // "Open at login" (D46): starts with the window hidden.
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![shell::START_HIDDEN_ARG]),
        ))
        .setup(|app| {
            // Menu bar app: no Dock icon.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle();
            // Before anything reads the data: what meeting-notes left moves here (D70).
            rename::migrate(handle);
            let data_dir = app.path().app_data_dir()?;
            let config_dir = app.path().app_config_dir()?;
            app.manage(state::AppState::new(data_dir, config_dir));

            shell::setup_tray(handle)?;
            detection::start(handle);
            // Opened by a command-line action: do it, and keep the window hidden.
            let launch_args: Vec<String> = std::env::args().collect();
            let launch_action = shell::cli_action(&launch_args);
            if std::env::args().any(|a| a == shell::START_HIDDEN_ARG) || launch_action.is_some_and(|a| a != shell::CliAction::Show) {
                if let Some(window) = app.get_webview_window(shell::MAIN_WINDOW) {
                    let _ = window.hide();
                }
            }
            #[cfg(desktop)]
            shell::setup_global_shortcuts(handle)?;

            // If the models are already downloaded, Parakeet loads in the background.
            state::ensure_engine(handle);
            // Nothing is recording yet, so toggling means starting (once the model loads).
            match launch_action {
                Some(shell::CliAction::ToggleRecording) => shell::run_cli_action(handle, shell::CliAction::StartRecording),
                Some(action) => shell::run_cli_action(handle, action),
                None => {}
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window only hides it: the app stays in the menu bar.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == shell::MAIN_WINDOW {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::get_model_status,
            commands::download_models,
            commands::get_engine_status,
            commands::get_recording_status,
            commands::start_recording,
            commands::stop_recording,
            commands::toggle_quick_note,
            commands::cancel_quick_note,
            commands::list_meetings,
            commands::get_meeting,
            commands::rename_meeting,
            commands::delete_meeting,
            commands::generate_notes,
            commands::open_meeting_folder,
            commands::get_settings,
            commands::save_settings,
            commands::get_secrets_status,
            commands::set_secret,
            commands::list_connectors,
            commands::check_notes_provider,
            commands::set_participants,
            commands::diarize_meeting,
            commands::set_speaker_name,
            commands::accept_speaker_suggestions,
            commands::dismiss_speaker_suggestion,
            commands::list_templates,
            commands::get_storage,
            commands::export_meeting,
            commands::export_subtitles,
            commands::delete_meeting_audio,
            commands::delete_old_audio,
            commands::get_questions,
            commands::ask_meeting,
            commands::clear_questions,
            commands::set_meeting_template,
            commands::open_meetings_folder,
            commands::open_logs_folder,
            commands::import_audio,
            commands::import_extensions,
            commands::import_url,
            commands::list_speech_models,
            commands::download_speech_model,
            commands::delete_speech_model,
            commands::retranscribe_meeting,
            commands::list_meeting_apps,
            commands::get_detection_panel,
            commands::detection_action,
            commands::list_microphones,
        ])
        .build(tauri::generate_context!())
        .expect("failed to start Nokoe")
        .run(|app, event| match event {
            // `app.exit` (the tray's Quit): save the recording in progress before quitting.
            tauri::RunEvent::ExitRequested { .. } => state::stop_recording_blocking(app),
            // The process is about to exit. Cmd+Q from the app menu, logging out, shutting
            // down and an AppleScript quit only reach this event, never `ExitRequested`
            // (tao has no applicationShouldTerminate), so save the recording here too (a
            // second call finds nothing), then free the models (Whisper's Metal backend
            // aborts the process if one is still alive).
            tauri::RunEvent::Exit => {
                state::stop_recording_blocking(app);
                state::release_engines_blocking(app);
            }
            _ => {}
        });
}
