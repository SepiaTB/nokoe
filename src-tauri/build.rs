/// The app's commands, the same as `invoke_handler` in `src/lib.rs`. Each gets an
/// `allow-<name>` permission (dashes for underscores), and each window gets only the
/// ones it calls, in `capabilities/` (S22). A command missing here is refused to every
/// window; a test in `lib.rs` checks that both lists match. Keep one quoted name per
/// line: a test in `lib.rs` reads this array.
const COMMANDS: &[&str] = &[
    "get_app_info",
    "get_model_status",
    "download_models",
    "get_engine_status",
    "get_recording_status",
    "start_recording",
    "stop_recording",
    "toggle_quick_note",
    "cancel_quick_note",
    "list_meetings",
    "get_meeting",
    "rename_meeting",
    "delete_meeting",
    "generate_notes",
    "open_meeting_folder",
    "get_settings",
    "save_settings",
    "get_secrets_status",
    "set_secret",
    "list_connectors",
    "check_notes_provider",
    "set_participants",
    "diarize_meeting",
    "set_speaker_name",
    "accept_speaker_suggestions",
    "dismiss_speaker_suggestion",
    "apply_correction_suggestion",
    "dismiss_correction_suggestion",
    "list_templates",
    "get_storage",
    "export_meeting",
    "export_subtitles",
    "delete_meeting_audio",
    "delete_old_audio",
    "get_questions",
    "ask_meeting",
    "clear_questions",
    "set_meeting_template",
    "open_meetings_folder",
    "open_logs_folder",
    "get_feedback_info",
    "import_audio",
    "import_extensions",
    "import_url",
    "list_speech_models",
    "download_speech_model",
    "delete_speech_model",
    "retranscribe_meeting",
    "list_meeting_apps",
    "get_detection_panel",
    "detection_action",
    "list_microphones",
    "test_audio",
    "open_privacy_settings",
    "get_mcp_setup",
];

fn main() {
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS));
    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
