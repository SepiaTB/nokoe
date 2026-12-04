//! Núcleo de meeting-notes.
//!
//! Fase 0 (esqueleto): la app vive en la barra de menús, tiene una ventana que se
//! muestra u oculta desde el icono o con un atajo global, y expone un primer
//! command (`get_app_info`) para comprobar el canal interfaz ↔ núcleo.
//! El contrato completo está en `docs/investigacion/05-app-de-escritorio.md`.

pub mod audio;
pub mod meetings;
pub mod transcription;

use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WindowEvent,
};

/// Etiqueta de la ventana principal (definida en `tauri.conf.json`).
const MAIN_WINDOW: &str = "main";

/// Texto del atajo global, tal como se muestra en la interfaz.
/// Ctrl+Option+N en macOS (Ctrl+Alt+N en Windows/Linux): casi ninguna app lo usa.
const TOGGLE_SHORTCUT_LABEL: &str = "Ctrl+⌥+N";

/// Información básica de la app que consume la interfaz.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    name: String,
    version: String,
    toggle_shortcut: String,
}

#[tauri::command]
fn get_app_info(app: AppHandle) -> AppInfo {
    let package = app.package_info();
    AppInfo {
        name: package.name.clone(),
        version: package.version.to_string(),
        toggle_shortcut: TOGGLE_SHORTCUT_LABEL.to_string(),
    }
}

/// Muestra la ventana principal y le da el foco.
fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Muestra la ventana si está oculta y la oculta si está visible.
fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            show_main_window(app);
        }
    }
}

/// Crea el icono de la barra de menús con su menú.
fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Abrir meeting-notes", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Salir", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(app, &[&open, &quit])?;

    let mut tray = TrayIconBuilder::with_id("main-tray")
        .tooltip("meeting-notes")
        .menu(&menu)
        // Clic izquierdo: mostrar/ocultar la ventana. Clic derecho: menú.
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "quit" => app.exit(0),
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

    // De momento usamos el icono de la app; más adelante, un icono monocromo propio.
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }

    tray.build(app)?;
    Ok(())
}

/// Registra el atajo global que muestra u oculta la ventana.
#[cfg(desktop)]
fn setup_global_shortcut(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    use tauri_plugin_global_shortcut::{
        Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
    };

    let toggle = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyN);

    app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |app, shortcut, event| {
                if shortcut == &toggle && event.state() == ShortcutState::Pressed {
                    toggle_main_window(app);
                }
            })
            .build(),
    )?;
    app.global_shortcut().register(toggle)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // App de barra de menús: sin icono en el Dock.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle();
            setup_tray(handle)?;

            #[cfg(desktop)]
            setup_global_shortcut(handle)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            // Cerrar la ventana solo la oculta: la app sigue en la barra de menús.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == MAIN_WINDOW {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![get_app_info])
        .run(tauri::generate_context!())
        .expect("error al arrancar meeting-notes");
}
