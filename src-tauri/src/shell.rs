//! Integración con el sistema: icono de la barra de menús, atajos globales y
//! comportamiento de la ventana.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::state;

/// Etiqueta de la ventana principal (definida en `tauri.conf.json`).
pub const MAIN_WINDOW: &str = "main";
const TRAY_ID: &str = "main-tray";

/// Atajo para mostrar u ocultar la ventana: Ctrl+Option+N en macOS (Ctrl+Alt+N en el resto).
pub const TOGGLE_WINDOW_SHORTCUT_LABEL: &str = "Ctrl+⌥+N";
/// Atajo para empezar o parar la grabación.
pub const TOGGLE_RECORDING_SHORTCUT_LABEL: &str = "Ctrl+⌥+R";

/// Elemento del menú que cambia entre «Empezar a grabar» y «Parar grabación».
pub struct TrayMenu {
    record: MenuItem<Wry>,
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
            use tauri::Emitter;
            let _ = app.emit(crate::events::APP_WARNING, format!("{e:#}"));
        }
    });
}

/// Refleja el estado de la grabación en el icono de la barra.
pub fn update_recording_indicator(app: &AppHandle, state: &str) {
    let (title, label) = match state {
        "recording" => (Some("● REC"), "Parar grabación"),
        "stopping" => (Some("Guardando…"), "Guardando…"),
        _ => (None, "Empezar a grabar"),
    };
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_title(title);
    }
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.record.set_text(label);
        let _ = menu.record.set_enabled(state != "stopping");
    }
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Abrir meeting-notes", true, None::<&str>)?;
    let record = MenuItem::with_id(app, "record", "Empezar a grabar", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Salir", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(app, &[&open, &record, &separator, &quit])?;
    app.manage(TrayMenu {
        record: record.clone(),
    });

    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("meeting-notes")
        .menu(&menu)
        // Clic izquierdo: mostrar/ocultar la ventana. Clic derecho: menú.
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "record" => toggle_recording(app),
            "quit" => {
                // Guarda la grabación en curso antes de salir.
                state::stop_recording_blocking(app);
                app.exit(0);
            }
            _ => {}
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

    tray = match tray_icon() {
        Some(icon) => tray.icon_templated(icon),
        None => match app.default_window_icon() {
            Some(icon) => tray.icon(icon.clone()),
            None => tray,
        },
    };

    tray.build(app)?;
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
