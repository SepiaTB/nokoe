//! Núcleo de meeting-notes.
//!
//! App de barra de menús que captura el micro y el audio del sistema, los
//! transcribe en local con Parakeet frase a frase y genera notas con IA.
//!
//! - `audio`: captura, remuestreo a 16 kHz, WAV y niveles.
//! - `transcription`: motor (Parakeet), segmentador con VAD, hilo de transcripción, eco.
//! - `session`: una grabación en curso, que une todo lo anterior.
//! - `meetings`: almacenamiento de reuniones en carpetas.
//! - `notes`: prompts y proveedores de IA para las notas.
//! - `models`: descarga de modelos locales.
//! - `settings`: ajustes y claves en el Llavero.
//! - `state`: estado global y acciones; `commands`: la API para la interfaz;
//!   `events`: los eventos hacia la interfaz; `shell`: barra de menús y atajos.

pub mod audio;
pub mod commands;
pub mod diarization;
pub mod events;
pub mod meetings;
pub mod models;
pub mod notes;
pub mod session;
pub mod settings;
pub mod shell;
pub mod state;
pub mod transcription;

use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .level(log::LevelFilter::Info)
                // Las librerías de inferencia son muy verbosas en INFO.
                .level_for("transcribe_rs", log::LevelFilter::Warn)
                .level_for("ort", log::LevelFilter::Warn)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        // «Abrir al iniciar sesión» (D46): arranca con la ventana oculta.
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![shell::START_HIDDEN_ARG]),
        ))
        .setup(|app| {
            // App de barra de menús: sin icono en el Dock.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle();
            let data_dir = app.path().app_data_dir()?;
            let config_dir = app.path().app_config_dir()?;
            app.manage(state::AppState::new(data_dir, config_dir));

            shell::setup_tray(handle)?;
            if std::env::args().any(|a| a == shell::START_HIDDEN_ARG) {
                if let Some(window) = app.get_webview_window(shell::MAIN_WINDOW) {
                    let _ = window.hide();
                }
            }
            #[cfg(desktop)]
            shell::setup_global_shortcuts(handle)?;

            // Si los modelos ya están descargados, se carga Parakeet en segundo plano.
            state::ensure_engine(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            // Cerrar la ventana solo la oculta: la app sigue en la barra de menús.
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
            commands::check_notes_provider,
            commands::set_participants,
            commands::diarize_meeting,
            commands::set_speaker_name,
            commands::accept_speaker_suggestions,
            commands::dismiss_speaker_suggestion,
            commands::list_templates,
            commands::get_storage,
            commands::export_meeting,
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
            commands::list_speech_models,
            commands::download_speech_model,
            commands::delete_speech_model,
            commands::retranscribe_meeting,
        ])
        .build(tauri::generate_context!())
        .expect("error al arrancar meeting-notes")
        .run(|app, event| {
            // Cmd+Q u otra salida: guarda la grabación en curso antes de terminar.
            if let tauri::RunEvent::ExitRequested { .. } = event {
                state::stop_recording_blocking(app);
            }
        });
}
