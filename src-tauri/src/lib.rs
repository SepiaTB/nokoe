//! Nokoe core.
//!
//! Menu bar app that captures the microphone and system audio, transcribes them
//! locally with Parakeet sentence by sentence, and generates notes with AI.
//!
//! - `audio`: capture, resampling to 16 kHz, WAV and levels.
//! - `transcription`: engine (Parakeet), VAD segmenter, transcription thread, echo.
//! - `session`: a recording in progress, which ties all of the above together.
//! - `meetings`: meeting storage in folders.
//! - `mcp`: `nokoe --mcp`, the meetings for the user's own AI over MCP, read-only (D85).
//! - `notes`: prompts and AI providers for the notes.
//! - `models`: local model downloads.
//! - `settings`: settings and keys in the Keychain.
//! - `state`: global state and actions; `commands`: the API for the UI;
//!   `events`: events sent to the UI; `shell`: menu bar and shortcuts.
//! - `i18n`: the app language for the core's texts (menu, titles, messages).
//! - `detection`: offers to record when a meeting app opens the microphone (D64).
//! - `feedback`: system, setup and log tail for "Report a problem" in About (D83).
//! - `rename`: moves what meeting-notes left to Nokoe's places (D70).

// First, so that every module can use `tr!`.
#[macro_use]
pub mod i18n;
pub mod audio;
pub mod commands;
pub mod detection;
pub mod diarization;
pub mod events;
pub mod feedback;
pub mod mcp;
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
    // `nokoe --mcp` (D85): the meetings for the user's AI over stdin/stdout, with no
    // window. Before the builder: the single-instance plugin would hand the arguments to
    // the running app instead.
    if mcp::requested(&std::env::args().collect::<Vec<_>>()) {
        mcp::run_stdio();
    }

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
        // System notifications, sent from Rust only: a recording started from the command line (S23).
        .plugin(tauri_plugin_notification::init())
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
            commands::get_live_transcript,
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
            commands::get_feedback_info,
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
            commands::test_audio,
            commands::open_privacy_settings,
            commands::get_mcp_setup,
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use tauri::test::{get_ipc_response, mock_builder, MockRuntime, INVOKE_KEY};
    use tauri::{Manager, WebviewWindow, WebviewWindowBuilder};

    /// What only the detection panel calls (D64).
    const PANEL_ONLY: &[&str] = &["get_detection_panel", "detection_action"];
    /// Everything the panel may call.
    const PANEL: &[&str] = &["get_app_info", "get_settings", "get_detection_panel", "detection_action"];

    /// The commands in `invoke_handler`, read from this file.
    fn handler_commands() -> BTreeSet<String> {
        let source = include_str!("lib.rs");
        let start = source.find("generate_handler![").expect("invoke_handler");
        let end = start + source[start..].find("])").expect("end of invoke_handler");
        source[start..end]
            .split("commands::")
            .skip(1)
            .map(|s| s.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap().to_string())
            .collect()
    }

    /// The commands declared in `build.rs` (`COMMANDS`).
    fn declared_commands() -> BTreeSet<String> {
        let source = include_str!("../build.rs");
        let start = source.find("const COMMANDS").expect("COMMANDS in build.rs");
        let end = start + source[start..].find("];").expect("end of COMMANDS");
        source[start..end].split('"').skip(1).step_by(2).map(String::from).collect()
    }

    /// The app commands a capability file grants: `allow-get-app-info` → `get_app_info`.
    fn granted(capability: &str) -> BTreeSet<String> {
        let json: serde_json::Value = serde_json::from_str(capability).unwrap();
        json["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p.as_str())
            // Plugin permissions have a prefix (`opener:`, `notification:`) and are ignored.
            .filter(|p| !p.contains(':'))
            .filter_map(|p| p.strip_prefix("allow-"))
            .map(|p| p.replace('-', "_"))
            .collect()
    }

    #[test]
    fn every_command_is_declared_and_granted() {
        let declared = declared_commands();
        assert_eq!(declared, handler_commands());
        let panel: BTreeSet<String> = PANEL.iter().map(|c| c.to_string()).collect();
        assert_eq!(granted(include_str!("../capabilities/panel.json")), panel);
        let main: BTreeSet<String> = declared.into_iter().filter(|c| !PANEL_ONLY.contains(&c.as_str())).collect();
        assert_eq!(granted(include_str!("../capabilities/default.json")), main);
    }

    /// The main window asks WebKit not to throttle or suspend its page while hidden
    /// (macOS 14 or later), so the live transcript keeps up during a recording nobody is
    /// watching. A precaution, not the fix of a measured problem.
    #[test]
    fn the_main_window_keeps_running_while_hidden() {
        let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let windows = config["app"]["windows"].as_array().expect("app.windows");
        let main = windows.iter().find(|w| w["label"] == crate::shell::MAIN_WINDOW).expect("the main window");
        assert_eq!(main["backgroundThrottling"], "disabled");
    }

    /// Whether the permissions let `command` through from this window.
    fn allowed(window: &WebviewWindow<MockRuntime>, command: &str) -> bool {
        let response = get_ipc_response(
            window,
            tauri::webview::InvokeRequest {
                cmd: command.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                // The devUrl: a local page in a debug build, like the app's own.
                url: "http://localhost:1420/".parse().unwrap(),
                body: tauri::ipc::InvokeBody::default(),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        );
        // No handlers are registered: a command the permissions let through gets
        // "not found", and any other error fails the test instead of counting as allowed.
        let error = response.expect_err("the mock app has no command handlers").to_string();
        if error.contains("not allowed") {
            return false;
        }
        assert!(error.contains("not found"), "unexpected error for {command}: {error}");
        true
    }

    /// The app with Tauri's mock runtime. `test = true`: the app's `run()` already embeds
    /// the Info.plist on macOS, and a second copy would not link.
    fn mock_app() -> tauri::App<MockRuntime> {
        mock_builder()
            .build(tauri::generate_context!("tauri.conf.json", test = true))
            .expect("the app builds with the mock runtime")
    }

    #[test]
    fn each_window_can_only_call_its_own_commands() {
        let app = mock_app();
        let main = app
            .get_webview_window("main")
            .unwrap_or_else(|| WebviewWindowBuilder::new(&app, "main", Default::default()).build().unwrap());
        let panel = WebviewWindowBuilder::new(&app, "panel", Default::default()).build().unwrap();
        let other = WebviewWindowBuilder::new(&app, "other", Default::default()).build().unwrap();
        for command in declared_commands() {
            let in_panel = PANEL.contains(&command.as_str());
            assert_eq!(allowed(&panel, &command), in_panel, "panel: {command}");
            assert_eq!(allowed(&main, &command), !PANEL_ONLY.contains(&command.as_str()), "main: {command}");
            assert!(!allowed(&other, &command), "a window without a capability: {command}");
        }
        // No window may send a notification; they may only ask whether it is allowed (S23).
        for window in [&main, &panel] {
            assert!(!allowed(window, "plugin:notification|notify"), "{}: notify", window.label());
            assert!(allowed(window, "plugin:notification|is_permission_granted"), "{}", window.label());
        }
    }

    #[test]
    fn the_mcp_server_reads_the_folder_the_app_uses() {
        let app = mock_app();
        assert_eq!(crate::mcp::meetings_dir(), Some(app.path().app_data_dir().unwrap().join("meetings")));
    }

    #[test]
    fn the_mcp_flag_is_handled_before_the_builder() {
        let source = include_str!("lib.rs");
        let run = &source[source.find("pub fn run()").expect("run()")..];
        let check = run.find("mcp::requested(").expect("the --mcp check");
        let builder = run.find("tauri::Builder::default()").expect("the builder");
        assert!(check < builder, "`nokoe --mcp` must be handled before the Tauri builder");
    }
}
