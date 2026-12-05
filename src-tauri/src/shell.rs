//! Integración con el sistema: icono de la barra de menús, atajos globales y
//! comportamiento de la ventana.

use std::sync::Mutex;
use std::time::Duration;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::events::{self, NavigateEvent};
use crate::state;

/// Etiqueta de la ventana principal (definida en `tauri.conf.json`).
pub const MAIN_WINDOW: &str = "main";
/// Argumento con el que se abre al iniciar sesión: arranca sin mostrar la ventana.
pub const START_HIDDEN_ARG: &str = "--oculta";
const TRAY_ID: &str = "main-tray";

/// Atajo para mostrar u ocultar la ventana: Ctrl+Option+N en macOS (Ctrl+Alt+N en el resto).
pub const TOGGLE_WINDOW_SHORTCUT_LABEL: &str = "Ctrl+⌥+N";
/// Atajo para empezar o parar la grabación.
pub const TOGGLE_RECORDING_SHORTCUT_LABEL: &str = "Ctrl+⌥+R";

/// Reuniones que se muestran en «Reuniones recientes».
const RECENT_MEETINGS: usize = 5;
/// Longitud máxima de un título en el menú.
const MAX_TITLE_CHARS: usize = 48;

/// Línea de estado del menú, que se actualiza cada segundo mientras se graba.
#[derive(Default)]
pub struct TrayStatus(Mutex<Option<MenuItem<Wry>>>);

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

/// Muestra la ventana en una vista concreta.
fn navigate(app: &AppHandle, view: &'static str, meeting_id: Option<String>) {
    show_main_window(app);
    let _ = app.emit(events::NAVIGATE, NavigateEvent { view, meeting_id });
}

/// Empieza o para la grabación (desde el menú del icono o el atajo).
pub fn toggle_recording(app: &AppHandle) {
    let app = app.clone();
    let recording = app.state::<state::AppState>().is_recording();
    tauri::async_runtime::spawn(async move {
        let result = if recording {
            state::stop_recording(&app).await.map(|_| ())
        } else {
            state::start_recording_async(&app).await.map(|_| ())
        };
        if let Err(e) = result {
            log::warn!("{e:#}");
            show_main_window(&app);
            let _ = app.emit(events::APP_WARNING, format!("{e:#}"));
        }
    });
}

/// Texto de la línea de estado y si se está grabando.
fn status_line(app: &AppHandle) -> String {
    let state = app.state::<state::AppState>();
    let recording = state.recording_status();
    match recording.state {
        "recording" => {
            let elapsed = recording
                .session
                .map(|s| (chrono::Local::now() - s.started_at).num_seconds().max(0))
                .unwrap_or(0);
            format!("● Grabando · {:02}:{:02}", elapsed / 60, elapsed % 60)
        }
        "stopping" => "Guardando la grabación…".to_string(),
        _ => match state.engine_status().state {
            "ready" => "Listo para grabar".to_string(),
            "loading" => "Cargando el modelo…".to_string(),
            "error" => "El modelo no se pudo cargar".to_string(),
            _ => "Falta descargar el modelo".to_string(),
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

/// Construye el menú con el estado actual (versión, grabación y últimas reuniones).
fn build_menu(app: &AppHandle) -> tauri::Result<(Menu<Wry>, MenuItem<Wry>)> {
    let state = app.state::<state::AppState>();
    let recording = state.recording_status().state;
    let meetings = state.store.list().unwrap_or_default();
    let last_with_notes = meetings.iter().find(|m| m.has_notes).is_some();
    let separator = || PredefinedMenuItem::separator(app);

    let version = format!("meeting-notes v{}", app.package_info().version);
    let version_i = MenuItem::with_id(app, "version", &version, false, None::<&str>)?;
    let status_i = MenuItem::with_id(app, "status", status_line(app), false, None::<&str>)?;

    let (record_label, record_enabled) = match recording {
        "recording" => ("Parar la grabación", true),
        "stopping" => ("Guardando…", false),
        _ => ("Empezar a grabar", state.engine_status().state == "ready"),
    };
    let record_i = MenuItem::with_id(app, "record", record_label, record_enabled, Some("Ctrl+Alt+R"))?;

    let recent = Submenu::with_id(app, "recent", "Reuniones recientes", !meetings.is_empty())?;
    for m in meetings.iter().take(RECENT_MEETINGS) {
        let label = format!("{} · {}", short_title(&m.meta.title), m.meta.started_at.format("%d/%m"));
        recent.append(&MenuItem::with_id(app, format!("meeting:{}", m.meta.id), label, true, None::<&str>)?)?;
    }
    recent.append(&separator()?)?;
    recent.append(&MenuItem::with_id(app, "meetings", "Ver todas", true, None::<&str>)?)?;

    let copy_i = MenuItem::with_id(
        app,
        "copy_notes",
        "Copiar las notas de la última reunión",
        last_with_notes,
        None::<&str>,
    )?;
    let folder_i = MenuItem::with_id(app, "folder", "Abrir la carpeta de reuniones", true, None::<&str>)?;
    let open_i = MenuItem::with_id(app, "open", "Abrir meeting-notes", true, Some("Ctrl+Alt+N"))?;
    let settings_i = MenuItem::with_id(app, "settings", "Ajustes…", true, Some("CmdOrCtrl+,"))?;
    let quit_i = MenuItem::with_id(app, "quit", "Salir", true, Some("CmdOrCtrl+Q"))?;

    let menu = Menu::with_items(
        app,
        &[
            &version_i,
            &status_i,
            &separator()?,
            &record_i,
            &separator()?,
            &recent,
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

/// Rehace el menú y el indicador de la barra con el estado actual. Se llama cuando
/// cambia la grabación, el motor o la lista de reuniones.
pub fn refresh_tray(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let title = match app.state::<state::AppState>().recording_status().state {
        "recording" => Some("● REC"),
        "stopping" => Some("Guardando…"),
        _ => None,
    };
    let _ = tray.set_title(title);
    match build_menu(app) {
        Ok((menu, status)) => {
            let _ = tray.set_tooltip(Some(status.text().unwrap_or_default()));
            let _ = tray.set_menu(Some(menu));
            *app.state::<TrayStatus>().0.lock().unwrap() = Some(status);
        }
        Err(e) => log::warn!("No se pudo rehacer el menú del icono: {e}"),
    }
}

/// Mientras se graba, actualiza el tiempo de la línea de estado cada segundo.
fn start_status_ticker(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new().name("menu-estado".into()).spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        if !app.state::<state::AppState>().is_recording() {
            continue;
        }
        let text = status_line(&app);
        if let Some(item) = app.state::<TrayStatus>().0.lock().unwrap().as_ref() {
            let _ = item.set_text(&text);
        }
        if let Some(tray) = app.tray_by_id(TRAY_ID) {
            let _ = tray.set_tooltip(Some(&text));
        }
    });
}

/// Copia al portapapeles las notas de la última reunión que las tenga.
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
        log::warn!("No se pudieron copiar las notas: {e}");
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
    *app.state::<TrayStatus>().0.lock().unwrap() = Some(status);

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(format!("meeting-notes v{}", app.package_info().version))
        .menu(&menu)
        // Clic izquierdo: mostrar/ocultar la ventana. Clic derecho: menú.
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "record" => toggle_recording(app),
            "settings" => navigate(app, "settings", None),
            "meetings" => navigate(app, "meetings", None),
            "copy_notes" => copy_last_notes(app),
            "folder" => open_meetings_folder(app),
            "quit" => {
                // Guarda la grabación en curso antes de salir.
                state::stop_recording_blocking(app);
                app.exit(0);
            }
            id => {
                if let Some(meeting) = id.strip_prefix("meeting:") {
                    navigate(app, "meeting", Some(meeting.to_string()));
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

    // En macOS, un icono plantilla que el sistema colorea según el tema. En Windows y
    // Linux no existe ese concepto: el icono negro se perdería en una barra oscura, así
    // que se usa el de la app, en color.
    tray = match (cfg!(target_os = "macos"), tray_icon()) {
        (true, Some(icon)) => tray.icon_templated(icon),
        _ => match app.default_window_icon() {
            Some(icon) => tray.icon(icon.clone()),
            None => tray,
        },
    };

    tray.build(app)?;
    start_status_ticker(app);
    Ok(())
}

/// Icono monocromo para la barra de menús (macOS lo colorea según el tema).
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
                }
            })
            .build(),
    )?;
    let shortcuts = app.global_shortcut();
    shortcuts.register(toggle_window)?;
    shortcuts.register(toggle_recording_shortcut)?;
    Ok(())
}
