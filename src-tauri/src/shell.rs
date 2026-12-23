//! System integration: menu bar icon, global shortcuts and window behavior.

use std::sync::Mutex;
use std::time::Duration;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::events::{self, NavigateEvent};
use crate::meetings::MeetingKind;
use crate::state;

/// Label of the main window (defined in `tauri.conf.json`).
pub const MAIN_WINDOW: &str = "main";
/// Argument passed when the app opens at login: it starts without showing the window.
pub const START_HIDDEN_ARG: &str = "--oculta";
const TRAY_ID: &str = "main-tray";

/// Shortcut to show or hide the window: Ctrl+Option+N on macOS (Ctrl+Alt+N elsewhere).
pub const TOGGLE_WINDOW_SHORTCUT_LABEL: &str = "Ctrl+⌥+N";
/// Shortcut to start or stop recording.
pub const TOGGLE_RECORDING_SHORTCUT_LABEL: &str = "Ctrl+⌥+R";
/// Shortcut for a quick note (D59). Not Q: Ctrl+Alt+Q is AltGr+Q, which types "@" on
/// some Windows keyboards.
pub const QUICK_NOTE_SHORTCUT_LABEL: &str = "Ctrl+⌥+K";

/// Transcripts shown in "Recent transcripts".
const RECENT_MEETINGS: usize = 5;
/// Maximum length of a title in the menu.
const MAX_TITLE_CHARS: usize = 48;

/// Status line of the menu, updated every second while recording. Its lock is taken
/// only in `status_item` and `set_status_item`, which release it at once: every menu
/// and tray call waits for the main thread, and the main thread may be waiting for
/// this lock, so holding it across such a call can freeze the app.
#[derive(Default)]
pub struct TrayStatus(Mutex<Option<MenuItem<Wry>>>);

/// The status line's item: a copy (a handle to the same item), so the lock is
/// released before the caller uses it.
fn status_item(app: &AppHandle) -> Option<MenuItem<Wry>> {
    app.state::<TrayStatus>().0.lock().unwrap().clone()
}

/// Keeps the status line's item of a new menu. The old item is dropped after the
/// lock is released.
fn set_status_item(app: &AppHandle, item: MenuItem<Wry>) {
    let previous = app.state::<TrayStatus>().0.lock().unwrap().replace(item);
    drop(previous);
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            show_main_window(app);
        }
    }
}

/// Shows the window on a specific view.
fn navigate(app: &AppHandle, view: &'static str, meeting_id: Option<String>) {
    show_main_window(app);
    let _ = app.emit(events::NAVIGATE, NavigateEvent { view, meeting_id });
}

/// What the app can be asked to do from the command line, so Shortcuts, Raycast or a
/// script can drive it: `nokoe --toggle-recording`. Run while the app is open,
/// the single-instance plugin hands the arguments to it. Only flags: a URL scheme
/// would let any web page start a recording. A recording started this way shows a
/// system notification (S23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliAction {
    ToggleRecording,
    StartRecording,
    StopRecording,
    QuickNote,
    Show,
}

pub const CLI_FLAGS: &[(&str, CliAction)] = &[
    ("--toggle-recording", CliAction::ToggleRecording),
    ("--start-recording", CliAction::StartRecording),
    ("--stop-recording", CliAction::StopRecording),
    ("--quick-note", CliAction::QuickNote),
    ("--show", CliAction::Show),
];

/// What asked for a recording: the app itself (the menu bar menu, a shortcut, the
/// window, the detection panel) or the command line, which any program of the same
/// user can run (S23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    App,
    CommandLine,
}

/// Whether to show the notification: only when the command line started a recording
/// or a quick note of its own (S23). Stopping, marking a fragment or doing nothing is silent.
fn announces_start(origin: Origin, started: bool) -> bool {
    origin == Origin::CommandLine && started
}

/// Tells the user that the command line started a recording (S23). Sent from Rust, so no
/// window needs permission to send notifications. If the system hides it (notifications
/// off, a Focus mode), the log still says it.
fn notify_cli_start(app: &AppHandle) {
    use tauri_plugin_notification::NotificationExt;
    log::info!("A recording was started from the command line (S23)");
    if let Err(e) = app
        .notification()
        .builder()
        .title(tr!("core.cliRecordingTitle"))
        .body(tr!("core.cliRecordingBody"))
        .show()
    {
        log::warn!("Could not show the command line notification: {e}");
    }
}

/// The first action flag among the arguments, if any.
pub fn cli_action(args: &[String]) -> Option<CliAction> {
    args.iter().find_map(|arg| CLI_FLAGS.iter().find(|(flag, _)| flag == arg).map(|(_, action)| *action))
}

/// Does what a command-line flag asks. Starting waits for the transcription model
/// when the app has just been opened by the same command (up to a minute).
pub fn run_cli_action(app: &AppHandle, action: CliAction) {
    log::info!("Command line: {action:?}");
    let recording = || app.state::<state::AppState>().is_recording();
    match action {
        CliAction::Show => show_main_window(app),
        CliAction::QuickNote => when_engine_ready(app, |app| toggle_quick_note_from(app, Origin::CommandLine)),
        CliAction::ToggleRecording => toggle_recording_from(app, Origin::CommandLine),
        CliAction::StopRecording if recording() => toggle_recording_from(app, Origin::CommandLine),
        CliAction::StartRecording if !recording() => when_engine_ready(app, |app| {
            if !app.state::<state::AppState>().is_recording() {
                toggle_recording_from(app, Origin::CommandLine);
            }
        }),
        // Already in the state asked for.
        CliAction::StopRecording | CliAction::StartRecording => {}
    }
}

/// Runs `action` once the transcription model is no longer loading (at most a
/// minute), for a command that has just opened the app.
fn when_engine_ready(app: &AppHandle, action: fn(&AppHandle)) {
    let app = app.clone();
    let _ = std::thread::Builder::new().name("cli-accion".into()).spawn(move || {
        for _ in 0..120 {
            if app.state::<state::AppState>().engine_status().state != "loading" {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        action(&app);
    });
}

/// Starts or stops recording (from the tray menu or the shortcut).
pub fn toggle_recording(app: &AppHandle) {
    toggle_recording_from(app, Origin::App);
}

fn toggle_recording_from(app: &AppHandle, origin: Origin) {
    let app = app.clone();
    let recording = app.state::<state::AppState>().is_recording();
    tauri::async_runtime::spawn(async move {
        let result = if recording {
            state::stop_recording(&app).await.map(|_| false)
        } else {
            state::start_recording_async(&app).await.map(|_| true)
        };
        match result {
            Ok(started) => {
                if announces_start(origin, started) {
                    notify_cli_start(&app);
                }
            }
            Err(e) => {
                log::warn!("{e:#}");
                show_main_window(&app);
                let _ = app.emit(events::APP_WARNING, format!("{e:#}"));
            }
        }
    });
}

/// Quick note (D59): from the tray menu or the shortcut. Starts a note of its own, or
/// marks and takes a fragment of the recording in progress.
pub fn toggle_quick_note(app: &AppHandle) {
    toggle_quick_note_from(app, Origin::App);
}

fn toggle_quick_note_from(app: &AppHandle, origin: Origin) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match state::toggle_quick_note(&app).await {
            Ok(outcome) => {
                if announces_start(origin, outcome.action == "started") {
                    notify_cli_start(&app);
                }
            }
            Err(e) => {
                log::warn!("{e:#}");
                show_main_window(&app);
                let _ = app.emit(events::APP_WARNING, format!("{e:#}"));
            }
        }
    });
}

/// Text of the status line, which says whether it is recording.
fn status_line(app: &AppHandle) -> String {
    let state = app.state::<state::AppState>();
    let recording = state.recording_status();
    let is_note = recording.session.as_ref().is_some_and(|s| s.kind == MeetingKind::Note);
    match recording.state {
        "recording" => {
            let elapsed = recording
                .session
                .map(|s| (chrono::Local::now() - s.started_at).num_seconds().max(0))
                .unwrap_or(0);
            let elapsed = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);
            if is_note {
                tr!("tray.quickNoteRecording", elapsed = elapsed)
            } else {
                tr!("tray.recording", elapsed = elapsed)
            }
        }
        "stopping" => tr!("tray.saving"),
        _ => match state.engine_status().state {
            "ready" => tr!("tray.ready"),
            "loading" => tr!("tray.loadingModel"),
            "error" => tr!("tray.modelFailed"),
            _ => tr!("tray.modelMissing"),
        },
    }
}

fn short_title(title: &str) -> String {
    if title.chars().count() <= MAX_TITLE_CHARS {
        title.to_string()
    } else {
        let cut: String = title.chars().take(MAX_TITLE_CHARS - 1).collect();
        format!("{}…", cut.trim_end())
    }
}

/// Submenu with the latest items of a list (transcripts or notes) and a "See all" entry.
/// `prefix` and `see_all` are the ids of the menu events that open an item or the list.
fn recent_submenu(
    app: &AppHandle,
    id: &str,
    title: &str,
    prefix: &str,
    see_all: &str,
    items: &[crate::meetings::MeetingSummary],
) -> tauri::Result<Submenu<Wry>> {
    let submenu = Submenu::with_id(app, id, title, !items.is_empty())?;
    let date_format = tr!("core.shortDateFormat");
    for m in items.iter().take(RECENT_MEETINGS) {
        let label = format!("{} · {}", short_title(&m.meta.title), m.meta.started_at.format(&date_format));
        submenu.append(&MenuItem::with_id(app, format!("{prefix}:{}", m.meta.id), label, true, None::<&str>)?)?;
    }
    submenu.append(&PredefinedMenuItem::separator(app)?)?;
    submenu.append(&MenuItem::with_id(app, see_all, tr!("tray.seeAll"), true, None::<&str>)?)?;
    Ok(submenu)
}

/// Builds the menu with the current state (version, recording and latest transcripts),
/// in the app language.
fn build_menu(app: &AppHandle) -> tauri::Result<(Menu<Wry>, MenuItem<Wry>)> {
    let state = app.state::<state::AppState>();
    let recording = state.recording_status().state;
    let all = state.store.list().unwrap_or_default();
    let (notes, meetings): (Vec<_>, Vec<_>) = all.iter().cloned().partition(|m| m.meta.kind == MeetingKind::Note);
    let last_with_notes = all.iter().any(|m| m.has_notes);
    let quick_open = {
        let status = state.recording_status();
        status.quick_note.is_some() || status.session.is_some_and(|s| s.kind == MeetingKind::Note)
    };
    let separator = || PredefinedMenuItem::separator(app);

    let version = format!("Nokoe v{}", app.package_info().version);
    let version_i = MenuItem::with_id(app, "version", &version, false, None::<&str>)?;
    let status_i = MenuItem::with_id(app, "status", status_line(app), false, None::<&str>)?;

    let (record_label, record_enabled) = match recording {
        "recording" => (tr!("tray.stop"), true),
        "stopping" => (tr!("tray.savingShort"), false),
        _ => (tr!("tray.start"), state.engine_status().state == "ready"),
    };
    let record_i = MenuItem::with_id(app, "record", record_label, record_enabled, Some("Ctrl+Alt+R"))?;

    let (quick_label, quick_enabled) = match (recording, quick_open) {
        ("stopping", _) => (tr!("tray.quickNote"), false),
        (_, true) => (tr!("tray.finishQuickNote"), true),
        ("recording", false) => (tr!("tray.quickNote"), true),
        _ => (tr!("tray.quickNote"), state.engine_status().state == "ready"),
    };
    let quick_i = MenuItem::with_id(app, "quick_note", quick_label, quick_enabled, Some("Ctrl+Alt+K"))?;

    let recent = recent_submenu(app, "recent", &tr!("tray.recent"), "meeting", "meetings", &meetings)?;
    let recent_notes = recent_submenu(app, "recent_notes", &tr!("tray.recentNotes"), "note", "notes", &notes)?;

    let copy_i = MenuItem::with_id(app, "copy_notes", tr!("tray.copyNotes"), last_with_notes, None::<&str>)?;
    let folder_i = MenuItem::with_id(app, "folder", tr!("tray.openFolder"), true, None::<&str>)?;
    let open_i = MenuItem::with_id(app, "open", tr!("tray.open"), true, Some("Ctrl+Alt+N"))?;
    let settings_i = MenuItem::with_id(app, "settings", tr!("tray.settings"), true, Some("CmdOrCtrl+,"))?;
    let quit_i = MenuItem::with_id(app, "quit", tr!("tray.quit"), true, Some("CmdOrCtrl+Q"))?;

    let menu = Menu::with_items(
        app,
        &[
            &version_i,
            &status_i,
            &separator()?,
            &record_i,
            &quick_i,
            &separator()?,
            &recent,
            &recent_notes,
            &copy_i,
            &folder_i,
            &separator()?,
            &open_i,
            &settings_i,
            &separator()?,
            &quit_i,
        ],
    )?;
    Ok((menu, status_i))
}

/// Asks for the menu and the menu bar indicator to be rebuilt with the current state.
/// Called when the recording, the engine, the meeting list or the app language
/// changes, often from a command that runs on the main thread, so it only sends a
/// request: the "tray-menu" thread does the work (`rebuild_tray`). Does nothing
/// before `setup_tray`.
pub fn refresh_tray(app: &AppHandle) {
    if let Some(refresh) = app.try_state::<TrayRefresh>() {
        let _ = refresh.0.send(());
    }
}

/// Requests to rebuild the menu, read by the "tray-menu" thread (`start_tray_refresher`).
struct TrayRefresh(crossbeam_channel::Sender<()>);

/// Starts the "tray-menu" thread, which rebuilds the menu when `refresh_tray` asks.
/// Called once the tray exists.
fn start_tray_refresher(app: &AppHandle) {
    let (requests, received) = crossbeam_channel::unbounded::<()>();
    app.manage(TrayRefresh(requests));
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("tray-menu".into())
        .spawn(move || serve_requests(&received, || rebuild_tray(&app)));
}

/// Runs `rebuild` once for each burst of requests: the requests already waiting when a
/// rebuild starts are all covered by it, since it reads the state then, and a request
/// that arrives during a rebuild gets one more, so the menu always ends up with the
/// latest state. Returns once every sender is gone.
fn serve_requests(received: &crossbeam_channel::Receiver<()>, mut rebuild: impl FnMut()) {
    while received.recv().is_ok() {
        while received.try_recv().is_ok() {}
        rebuild();
    }
}

/// Rebuilds the menu and the menu bar indicator with the current state. Only on the
/// "tray-menu" thread: building the menu reads every meeting from disk, and each
/// menu and tray call waits for the main thread.
fn rebuild_tray(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let title = match app.state::<state::AppState>().recording_status().state {
        "recording" => Some("● REC".to_string()),
        "stopping" => Some(tr!("tray.savingShort")),
        _ => None,
    };
    let _ = tray.set_title(title);
    match build_menu(app) {
        Ok((menu, status)) => {
            let _ = tray.set_tooltip(Some(status.text().unwrap_or_default()));
            let _ = tray.set_menu(Some(menu));
            set_status_item(app, status);
        }
        Err(e) => log::warn!("Could not rebuild the tray menu: {e}"),
    }
}

/// While recording, updates the elapsed time in the status line every second.
fn start_status_ticker(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new().name("menu-estado".into()).spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        if !app.state::<state::AppState>().is_recording() {
            continue;
        }
        let text = status_line(&app);
        // `set_text` waits for the main thread: never with the `TrayStatus` lock held.
        if let Some(item) = status_item(&app) {
            let _ = item.set_text(&text);
        }
        if let Some(tray) = app.tray_by_id(TRAY_ID) {
            let _ = tray.set_tooltip(Some(&text));
        }
    });
}

/// Copies to the clipboard the notes of the latest meeting that has them.
fn copy_last_notes(app: &AppHandle) {
    let state = app.state::<state::AppState>();
    let Some(last) = state.store.list().unwrap_or_default().into_iter().find(|m| m.has_notes) else {
        return;
    };
    let Ok(detail) = state.store.detail(&last.meta.id) else {
        return;
    };
    let Some(notes) = detail.notes else {
        return;
    };
    use tauri_plugin_clipboard_manager::ClipboardExt;
    if let Err(e) = app.clipboard().write_text(notes) {
        log::warn!("Could not copy the notes: {e}");
    }
}

fn open_meetings_folder(app: &AppHandle) {
    use tauri_plugin_opener::OpenerExt;
    let root = app.state::<state::AppState>().store.root().to_path_buf();
    let _ = std::fs::create_dir_all(&root);
    let _ = app.opener().open_path(root.to_string_lossy(), None::<&str>);
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    app.manage(TrayStatus::default());
    let (menu, status) = build_menu(app)?;
    set_status_item(app, status);

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(format!("Nokoe v{}", app.package_info().version))
        .menu(&menu)
        // Left click: show/hide the window. Right click: menu.
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "record" => toggle_recording(app),
            "quick_note" => toggle_quick_note(app),
            "settings" => navigate(app, "settings", None),
            "meetings" => navigate(app, "meetings", None),
            "notes" => navigate(app, "notes", None),
            "copy_notes" => copy_last_notes(app),
            "folder" => open_meetings_folder(app),
            "quit" => {
                // Save the recording in progress before quitting.
                state::stop_recording_blocking(app);
                app.exit(0);
            }
            id => {
                if let Some(meeting) = id.strip_prefix("meeting:") {
                    navigate(app, "meeting", Some(meeting.to_string()));
                } else if let Some(note) = id.strip_prefix("note:") {
                    navigate(app, "note", Some(note.to_string()));
                }
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        });

    // On macOS, a template icon that the system tints to match the theme. Windows and
    // Linux have no such concept: a black icon would get lost on a dark bar, so the
    // app icon is used instead, in color.
    tray = match (cfg!(target_os = "macos"), tray_icon()) {
        (true, Some(icon)) => tray.icon_templated(icon),
        _ => match app.default_window_icon() {
            Some(icon) => tray.icon(icon.clone()),
            None => tray,
        },
    };

    tray.build(app)?;
    start_tray_refresher(app);
    start_status_ticker(app);
    Ok(())
}

/// The tray icon's position and size in physical pixels (x, y, width, height), in the
/// macOS menu bar or the Windows taskbar, if the system says where it is. The meeting
/// detection panel opens next to it (D64).
pub fn tray_rect(app: &AppHandle) -> Option<(f64, f64, f64, f64)> {
    let rect = app.tray_by_id(TRAY_ID)?.rect().ok().flatten()?;
    let scale = app.primary_monitor().ok().flatten().map(|m| m.scale_factor()).unwrap_or(1.0);
    let position = rect.position.to_physical::<f64>(scale);
    let size = rect.size.to_physical::<f64>(scale);
    Some((position.x, position.y, size.width, size.height))
}

/// Monochrome icon for the menu bar (macOS tints it to match the theme).
fn tray_icon() -> Option<tauri::image::Image<'static>> {
    tauri::image::Image::from_bytes(include_bytes!("../icons/tray-template.png")).ok()
}

#[cfg(desktop)]
pub fn setup_global_shortcuts(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    use tauri_plugin_global_shortcut::{
        Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
    };

    let toggle_window = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyN);
    let toggle_recording_shortcut =
        Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyR);
    let quick_note_shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyK);

    app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |app, shortcut, event| {
                if event.state() != ShortcutState::Pressed {
                    return;
                }
                if shortcut == &toggle_window {
                    toggle_main_window(app);
                } else if shortcut == &toggle_recording_shortcut {
                    toggle_recording(app);
                } else if shortcut == &quick_note_shortcut {
                    toggle_quick_note(app);
                }
            })
            .build(),
    )?;
    let shortcuts = app.global_shortcut();
    // A shortcut taken by another app must not stop the app from starting: log it instead.
    for shortcut in [toggle_window, toggle_recording_shortcut, quick_note_shortcut] {
        if let Err(error) = shortcuts.register(shortcut) {
            log::warn!("Could not register the global shortcut {shortcut:?}: {error}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    /// This file without its tests, for the checks of its wiring.
    fn code() -> &'static str {
        let source = include_str!("shell.rs");
        &source[..source.find("#[cfg(test)]").expect("the tests module")]
    }

    /// A top-level function of this file, from its signature to its closing brace.
    fn function_body(signature: &str) -> &'static str {
        let code = code();
        let start = code.find(signature).unwrap_or_else(|| panic!("{signature} not found"));
        let end = start + code[start..].find("\n}\n").expect("end of the function");
        &code[start..end]
    }

    /// The lines of a function, trimmed and without the empty ones, to compare it whole.
    fn lines_of(signature: &str) -> Vec<&'static str> {
        function_body(signature).lines().map(str::trim).filter(|l| !l.is_empty()).collect()
    }

    #[test]
    fn only_a_start_from_the_command_line_is_announced() {
        assert!(announces_start(Origin::CommandLine, true));
        assert!(!announces_start(Origin::CommandLine, false));
        assert!(!announces_start(Origin::App, true));
        assert!(!announces_start(Origin::App, false));
    }

    #[test]
    fn the_command_line_and_the_app_pass_their_own_origin() {
        // Reads this file: the wiring needs a running app, so it is checked in the source.
        let source = include_str!("shell.rs");
        let body = |signature: &str| {
            let start = source.find(signature).expect(signature);
            let end = start + source[start..].find("\n}\n").expect("end of the function");
            &source[start..end]
        };
        // Every recording or quick note the command line asks for carries its origin (S23).
        let cli = body("pub fn run_cli_action(");
        assert!(!cli.contains("toggle_recording(") && !cli.contains("toggle_quick_note("), "{cli}");
        assert_eq!(cli.matches("toggle_recording_from(app, Origin::CommandLine)").count(), 3, "{cli}");
        assert_eq!(cli.matches("toggle_quick_note_from(app, Origin::CommandLine)").count(), 1, "{cli}");
        assert_eq!(cli.matches("Origin::").count(), 4, "{cli}");
        // The tray menu and the shortcuts call these two, which never notify.
        assert!(body("pub fn toggle_recording(").contains("toggle_recording_from(app, Origin::App);"));
        assert!(body("pub fn toggle_quick_note(").contains("toggle_quick_note_from(app, Origin::App);"));
    }

    #[test]
    fn reads_the_command_line_action() {
        assert_eq!(cli_action(&args(&["nokoe", "--toggle-recording"])), Some(CliAction::ToggleRecording));
        assert_eq!(cli_action(&args(&["nokoe", "--oculta", "--stop-recording"])), Some(CliAction::StopRecording));
        assert_eq!(cli_action(&args(&["nokoe", "--quick-note"])), Some(CliAction::QuickNote));
        // Opening the app again, or at login: no action.
        assert_eq!(cli_action(&args(&["nokoe"])), None);
        assert_eq!(cli_action(&args(&["nokoe", START_HIDDEN_ARG])), None);
        assert_eq!(cli_action(&args(&["nokoe", "--record"])), None);
    }

    #[test]
    fn the_status_lock_is_never_held_across_a_tray_call() {
        // The ticker used to hold this lock while `set_text` waited for the main thread,
        // and the main thread waited for the lock in `refresh_tray`: the app froze.
        assert_eq!(code().matches("state::<TrayStatus>()").count(), 2, "TrayStatus is used outside status_item and set_status_item");
        // The two helpers, whole: the lock is a temporary of one statement, and the old
        // item is dropped after it.
        assert_eq!(
            lines_of("fn status_item("),
            ["fn status_item(app: &AppHandle) -> Option<MenuItem<Wry>> {", "app.state::<TrayStatus>().0.lock().unwrap().clone()"]
        );
        assert_eq!(
            lines_of("fn set_status_item("),
            [
                "fn set_status_item(app: &AppHandle, item: MenuItem<Wry>) {",
                "let previous = app.state::<TrayStatus>().0.lock().unwrap().replace(item);",
                "drop(previous);",
            ]
        );
        // The ticker takes no lock of any kind and calls `set_text` on the copy.
        let ticker = function_body("fn start_status_ticker(");
        for lock in [".lock()", "try_lock", ".read()", ".write()"] {
            assert!(!ticker.contains(lock), "the ticker takes a lock ({lock}): {ticker}");
        }
        assert!(ticker.contains("if let Some(item) = status_item(&app) {") && ticker.contains("let _ = item.set_text(&text);"), "{ticker}");
    }

    #[test]
    fn refresh_tray_only_sends_a_request() {
        // Synchronous commands call it on the main thread: sending is all it does.
        assert_eq!(
            lines_of("pub fn refresh_tray("),
            [
                "pub fn refresh_tray(app: &AppHandle) {",
                "if let Some(refresh) = app.try_state::<TrayRefresh>() {",
                "let _ = refresh.0.send(());",
                "}",
            ]
        );
    }

    #[test]
    fn the_menu_is_rebuilt_only_on_its_thread_once_the_tray_exists() {
        let code = code();
        let refresher = function_body("fn start_tray_refresher(");
        assert!(refresher.contains(".name(\"tray-menu\".into())"), "{refresher}");
        assert!(refresher.contains(".spawn(move || serve_requests(&received, || rebuild_tray(&app)))"), "{refresher}");
        assert_eq!(code.matches("rebuild_tray(&app)").count(), 1, "rebuild_tray is called outside the tray-menu thread");
        assert_eq!(code.matches("build_menu(app)").count(), 2, "build_menu is called outside rebuild_tray and setup_tray");
        assert!(function_body("fn rebuild_tray(").contains("build_menu(app)"));
        // In setup_tray: the first menu, the tray, then the thread and the ticker.
        let setup = function_body("pub fn setup_tray(");
        let at = |line: &str| setup.find(line).unwrap_or_else(|| panic!("{line} not in setup_tray"));
        assert!(at("build_menu(app)") < at("tray.build(app)?;"));
        assert!(at("tray.build(app)?;") < at("start_tray_refresher(app);"));
        assert!(at("start_tray_refresher(app);") < at("start_status_ticker(app);"));
    }

    /// How many times `serve_requests` rebuilds, calling `during` inside each rebuild,
    /// until every sender is gone. Fails if it has not returned after 5 s.
    fn rebuilds(received: crossbeam_channel::Receiver<()>, mut during: impl FnMut() + Send + 'static) -> usize {
        let (done, finished) = crossbeam_channel::bounded(1);
        std::thread::spawn(move || {
            let mut count = 0;
            serve_requests(&received, || {
                count += 1;
                during();
            });
            let _ = done.send(count);
        });
        finished.recv_timeout(Duration::from_secs(5)).expect("serve_requests returns once the senders are gone")
    }

    #[test]
    fn requests_waiting_together_get_one_rebuild() {
        let (requests, received) = crossbeam_channel::unbounded();
        for _ in 0..5 {
            requests.send(()).unwrap();
        }
        drop(requests);
        assert_eq!(rebuilds(received, || {}), 1);
    }

    #[test]
    fn a_request_during_a_rebuild_gets_one_more() {
        let (requests, received) = crossbeam_channel::unbounded();
        requests.send(()).unwrap();
        // During the first rebuild three more requests arrive, then the sender goes away.
        let mut late = Some(requests);
        let count = rebuilds(received, move || {
            if let Some(requests) = late.take() {
                for _ in 0..3 {
                    requests.send(()).unwrap();
                }
            }
        });
        assert_eq!(count, 2);
    }
}
