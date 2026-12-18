//! Meeting detection (D64): when an app the user ticked (Teams by default) keeps the
//! microphone open, a small panel offers to record; when that app lets go of the
//! microphone, the recording stops on its own after a grace period. macOS and Windows,
//! off by default. Research: `docs/research/16-meeting-detection.md`.
//!
//! - `Detector`: the rules, with no Tauri and no clock of its own, so they are tested
//!   with made-up times.
//! - `macos`: which processes use the microphone, from Core Audio.
//! - `wasapi`: the same on Windows, from WASAPI's audio sessions and the process list.
//! - `start`: the thread that polls, ticks the detector and drives the panel window.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod wasapi;

use std::collections::HashMap;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::events;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use crate::meetings::MeetingKind;
use crate::shell;
use crate::state;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use crate::state::AppState;

/// A meeting app the user can tick in Settings. Its audio often runs in a helper
/// process, so the identifiers are prefixes: bundle ids on macOS, executable names on
/// Windows, each with the name the panel shows.
pub struct MeetingApp {
    pub id: &'static str,
    pub name: &'static str,
    pub bundles: &'static [(&'static str, &'static str)],
    /// Windows: prefixes of the executable name, in lowercase ("ms-teams" matches
    /// "ms-teams.exe"), each with the name the panel shows. Empty: not offered on Windows.
    pub exes: &'static [(&'static str, &'static str)],
}

/// The apps offered in Settings, in the order shown. Bundle ids checked against the
/// installed apps where possible (see the research note).
pub static MEETING_APPS: &[MeetingApp] = &[
    MeetingApp {
        id: "teams",
        name: "Microsoft Teams",
        // New Teams is `com.microsoft.teams2`, with `.helper` and `.modulehost`.
        bundles: &[("com.microsoft.teams", "Teams")],
        exes: &[("ms-teams", "Teams"), ("teams.exe", "Teams")],
    },
    MeetingApp { id: "zoom", name: "Zoom", bundles: &[("us.zoom.xos", "Zoom")], exes: &[("zoom.exe", "Zoom")] },
    MeetingApp {
        id: "slack",
        name: "Slack",
        bundles: &[("com.tinyspeck.slackmacgap", "Slack")],
        exes: &[("slack.exe", "Slack")],
    },
    MeetingApp {
        id: "webex",
        name: "Webex",
        bundles: &[("Cisco-Systems.Spark", "Webex")],
        exes: &[("ciscocollabhost", "Webex"), ("webex", "Webex"), ("atmgr.exe", "Webex")],
    },
    MeetingApp { id: "facetime", name: "FaceTime", bundles: &[("com.apple.FaceTime", "FaceTime")], exes: &[] },
    MeetingApp {
        id: "browsers",
        name: "Browsers",
        // Only the browser is known, not the tab. Safari captures in WebKit's GPU process.
        bundles: &[
            ("com.google.Chrome", "Chrome"),
            ("com.brave.Browser", "Brave"),
            ("com.microsoft.edgemac", "Edge"),
            ("org.mozilla.firefox", "Firefox"),
            ("company.thebrowser.Browser", "Arc"),
            ("com.apple.Safari", "Safari"),
            ("com.apple.WebKit.GPU", "Safari"),
        ],
        exes: &[("chrome.exe", "Chrome"), ("brave.exe", "Brave"), ("msedge.exe", "Edge"), ("firefox.exe", "Firefox"), ("arc.exe", "Arc")],
    },
];

/// Watched by default (D64).
pub const DEFAULT_APPS: &[&str] = &["teams"];

/// Which identifiers a system reports for a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessIds {
    /// macOS bundle ids (`com.microsoft.teams2.helper`), from Core Audio.
    Bundle,
    /// Windows executable names in lowercase (`ms-teams.exe`), from WASAPI.
    Exe,
}

impl MeetingApp {
    /// This app's identifier prefixes on a system, each with the name the panel shows.
    pub fn ids(&self, kind: ProcessIds) -> &'static [(&'static str, &'static str)] {
        match kind {
            ProcessIds::Bundle => self.bundles,
            ProcessIds::Exe => self.exes,
        }
    }
}

/// What this system reports; `None` where detection does not exist (Linux).
const THIS_SYSTEM: Option<ProcessIds> = if cfg!(target_os = "macos") {
    Some(ProcessIds::Bundle)
} else if cfg!(target_os = "windows") {
    Some(ProcessIds::Exe)
} else {
    None
};

/// A meeting app as the window lists it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingAppInfo {
    pub id: &'static str,
    pub name: &'static str,
}

/// The apps to offer in Settings and in the first-run setup: none where detection does
/// not exist (Linux).
pub fn meeting_apps() -> Vec<MeetingAppInfo> {
    catalog_for(THIS_SYSTEM)
}

/// The apps a system can watch: those with identifiers there (no FaceTime on Windows).
pub fn catalog_for(kind: Option<ProcessIds>) -> Vec<MeetingAppInfo> {
    let Some(kind) = kind else { return Vec::new() };
    MEETING_APPS
        .iter()
        .filter(|a| !a.ids(kind).is_empty())
        .map(|a| MeetingAppInfo { id: a.id, name: a.name })
        .collect()
}

/// The processes using the microphone that belong to a watched app, for the log: it
/// tells which process of an app opens the microphone (the research note's open question).
pub fn watched_processes(processes: &[String], watched: &[String], kind: ProcessIds) -> Vec<String> {
    let prefixes: Vec<&str> = MEETING_APPS
        .iter()
        .filter(|a| watched.iter().any(|w| w == a.id))
        .flat_map(|a| a.ids(kind).iter().map(|(prefix, _)| *prefix))
        .collect();
    let mut found: Vec<String> = processes.iter().filter(|b| prefixes.iter().any(|p| b.starts_with(p))).cloned().collect();
    found.sort();
    found.dedup();
    found
}

/// The name to show for the first process using the microphone that belongs to a
/// watched app, in the catalog's order.
pub fn watched_on_mic(processes: &[String], watched: &[String], kind: ProcessIds) -> Option<&'static str> {
    MEETING_APPS.iter().filter(|a| watched.iter().any(|w| w == a.id)).find_map(|app| {
        app.ids(kind)
            .iter()
            .find(|(prefix, _)| processes.iter().any(|b| b.starts_with(prefix)))
            .map(|(_, name)| *name)
    })
}

/// A running process as Windows lists it: its executable name in lowercase, and its parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessEntry {
    pub exe: String,
    pub parent: u32,
}

/// Processes that show another app's web content: Microsoft Edge WebView2, used by new
/// Teams. A microphone they open counts as the app that started them.
const HOST_PROCESSES: &[&str] = &["msedgewebview2.exe"];

/// The executable a microphone session counts as: the process's own or, for a WebView2
/// process, the first ancestor that is not one (at most 4 levels up, so a loop of
/// reused process ids cannot hang it). `None` if the process is gone.
pub fn owner_exe(pid: u32, processes: &HashMap<u32, ProcessEntry>) -> Option<String> {
    let mut current = pid;
    let mut entry = processes.get(&pid)?;
    for _ in 0..4 {
        let parent = entry.parent;
        if !HOST_PROCESSES.contains(&entry.exe.as_str()) || parent == 0 || parent == current {
            break;
        }
        let Some(up) = processes.get(&parent) else { break };
        current = parent;
        entry = up;
    }
    Some(entry.exe.clone())
}

/// An executable name from Windows' fixed-size UTF-16 buffer: up to the first NUL, in lowercase.
pub fn exe_name_from_wide(wide: &[u16]) -> String {
    let len = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..len]).to_lowercase()
}

// ── The rules ───────────────────────────────────────────────────────────────

/// How long the app has to hold the microphone before it counts as a call, so a
/// device test or a glitch does not.
pub const CONFIRM_MS: u64 = 3_000;
/// How long after the app lets go of the microphone the call counts as over (and a
/// recording that saw it stops), so a brief cut does not end it.
pub const END_GRACE_MS: u64 = 20_000;
/// How long the offer stays up when nobody answers; then it counts as "Not now".
pub const OFFER_TIMEOUT_MS: u64 = 60_000;

/// What is being recorded, as far as detection cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorder {
    Idle,
    /// A meeting: it may stop on its own when the call ends.
    Meeting,
    /// A quick note of its own, or a recording being saved: left alone.
    Busy,
}

/// What the panel shows. `stop_at` is in the detector's clock (milliseconds since
/// the Unix epoch in the app), so the window can count down.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Panel {
    Hidden,
    /// "Looks like you're in a Teams meeting": Record / Not now.
    Offer { app: String },
    /// "The Teams call has ended": stops at `stop_at`, unless Keep recording.
    Ending { app: String, stop_at: u64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub panel: Panel,
    /// Stop the recording now: the call it saw is over.
    pub stop: bool,
}

#[derive(Debug, Clone)]
struct Call {
    app: String,
    /// The last time a watched app held the microphone.
    last_held: u64,
}

/// The detection rules (D64). Feed it what is on the microphone every so often with
/// `tick`; the buttons call `dismiss` and `keep_recording`.
#[derive(Debug, Default)]
pub struct Detector {
    /// A watched app holds the microphone, not long enough yet: since when, and which.
    candidate: Option<(u64, String)>,
    call: Option<Call>,
    /// When the offer for this call went up.
    offered_at: Option<u64>,
    /// No offer for this call: "Not now", it timed out, or it was already recorded.
    dismissed: bool,
    /// The meeting being recorded saw a call, so it stops when the call ends.
    recording_saw_call: bool,
}

impl Detector {
    pub fn tick(&mut self, now: u64, on_mic: Option<&str>, recorder: Recorder, can_record: bool) -> Output {
        // The call: confirmed after CONFIRM_MS on the microphone, over after END_GRACE_MS off it.
        match on_mic {
            Some(app) => match &mut self.call {
                Some(call) => call.last_held = now,
                None => {
                    let since = match &self.candidate {
                        Some((since, _)) => *since,
                        None => {
                            self.candidate = Some((now, app.to_string()));
                            now
                        }
                    };
                    if now.saturating_sub(since) >= CONFIRM_MS {
                        log::info!("Meeting detected: {app} is using the microphone");
                        self.call = Some(Call { app: app.to_string(), last_held: now });
                        self.candidate = None;
                    }
                }
            },
            None => self.candidate = None,
        }
        let held = on_mic.is_some();
        let ended = self.call.as_ref().is_some_and(|c| !held && now.saturating_sub(c.last_held) >= END_GRACE_MS);

        // A recording (or a note, or saving) during the call answers the offer: no
        // offer for this call any more, even if the user stops by hand.
        if recorder != Recorder::Idle && self.call.is_some() {
            self.dismissed = true;
            self.offered_at = None;
        }
        if recorder != Recorder::Meeting {
            self.recording_saw_call = false;
        } else if self.call.is_some() && held {
            self.recording_saw_call = true;
        }

        let mut stop = false;
        if ended {
            if let Some(call) = self.call.take() {
                log::info!("Meeting over: {} let go of the microphone", call.app);
            }
            stop = recorder == Recorder::Meeting && self.recording_saw_call;
            self.recording_saw_call = false;
            self.dismissed = false;
            self.offered_at = None;
        }

        let panel = match &self.call {
            None => Panel::Hidden,
            Some(call) => match recorder {
                Recorder::Meeting if self.recording_saw_call && !held => Panel::Ending {
                    app: call.app.clone(),
                    stop_at: call.last_held + END_GRACE_MS,
                },
                Recorder::Idle if can_record && !self.dismissed => {
                    let shown = *self.offered_at.get_or_insert(now);
                    if now.saturating_sub(shown) >= OFFER_TIMEOUT_MS {
                        self.dismissed = true;
                        self.offered_at = None;
                        Panel::Hidden
                    } else {
                        Panel::Offer { app: call.app.clone() }
                    }
                }
                _ => Panel::Hidden,
            },
        };
        Output { panel, stop }
    }

    /// "Not now": no offer until this call is over.
    pub fn dismiss(&mut self) {
        self.dismissed = true;
        self.offered_at = None;
    }

    /// "Keep recording": this recording no longer stops when the call ends.
    pub fn keep_recording(&mut self) {
        self.recording_saw_call = false;
    }

    /// Detection turned off: forget everything.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

// ── In the app ──────────────────────────────────────────────────────────────

/// Label of the panel window.
pub const PANEL_WINDOW: &str = "panel";
const PANEL_WIDTH: f64 = 340.0;
const PANEL_HEIGHT: f64 = 104.0;
/// How often the microphone is checked.
#[cfg(any(target_os = "macos", target_os = "windows"))]
const POLL: std::time::Duration = std::time::Duration::from_millis(1_500);

#[derive(Default)]
pub struct DetectionState {
    pub detector: Mutex<Detector>,
    pub panel: Mutex<Option<Panel>>,
    /// The watched processes on the microphone at the last check, to log changes.
    pub on_mic: Mutex<Vec<String>>,
}

/// Starts detection (macOS and Windows): a thread that checks the microphone while it is
/// on in Settings.
pub fn start(app: &AppHandle) {
    app.manage(DetectionState::default());
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        let app = app.clone();
        let _ = std::thread::Builder::new().name("deteccion-reuniones".into()).spawn(move || {
            #[cfg(target_os = "windows")]
            wasapi::init_thread();
            loop {
                std::thread::sleep(POLL);
                tick(&app);
            }
        });
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn recorder(state: &AppState) -> Recorder {
    let status = state.recording_status();
    match (status.state, status.session.map(|s| s.kind)) {
        ("recording", Some(MeetingKind::Note)) => Recorder::Busy,
        ("recording", _) => Recorder::Meeting,
        ("stopping", _) => Recorder::Busy,
        _ => Recorder::Idle,
    }
}

/// The processes using the microphone now, as this system names them.
#[cfg(target_os = "macos")]
fn processes_on_mic() -> Vec<String> {
    macos::apps_using_microphone()
}

/// The processes using the microphone now, as this system names them.
#[cfg(target_os = "windows")]
fn processes_on_mic() -> Vec<String> {
    wasapi::apps_using_microphone()
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn tick(app: &AppHandle) {
    let Some(kind) = THIS_SYSTEM else { return };
    let state = app.state::<AppState>();
    let (enabled, watched) = {
        let settings = state.settings.lock().unwrap();
        (settings.meeting_detection, settings.detection_apps.clone())
    };
    let detection = app.state::<DetectionState>();
    if !enabled || watched.is_empty() {
        detection.detector.lock().unwrap().reset();
        show_panel(app, Panel::Hidden);
        return;
    }
    let processes = processes_on_mic();
    let seen = watched_processes(&processes, &watched, kind);
    {
        let mut last = detection.on_mic.lock().unwrap();
        if *last != seen {
            log::info!("Watched apps on the microphone: {seen:?}");
            *last = seen;
        }
    }
    let on_mic = watched_on_mic(&processes, &watched, kind);
    let recorder = recorder(&state);
    let can_record = state.engine_status().state == "ready";
    let output = detection.detector.lock().unwrap().tick(now_ms(), on_mic, recorder, can_record);
    show_panel(app, output.panel);
    if output.stop {
        log::info!("Stopping the recording: the call is over");
        stop_recording(app);
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn stop_recording(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = state::stop_recording(&app).await {
            log::warn!("{e:#}");
            let _ = app.emit(events::APP_WARNING, format!("{e:#}"));
        }
    });
}

/// What the panel shows now (for a panel that has just loaded).
pub fn current_panel(app: &AppHandle) -> Panel {
    app.state::<DetectionState>().panel.lock().unwrap().clone().unwrap_or(Panel::Hidden)
}

/// The panel's buttons: `record`, `dismiss` ("Not now") or `keep` ("Keep recording").
pub fn act(app: &AppHandle, action: &str) -> anyhow::Result<()> {
    let detection = app.state::<DetectionState>();
    match action {
        "record" => {
            detection.detector.lock().unwrap().dismiss();
            show_panel(app, Panel::Hidden);
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = state::start_recording_async(&app).await {
                    log::warn!("{e:#}");
                    shell::show_main_window(&app);
                    let _ = app.emit(events::APP_WARNING, format!("{e:#}"));
                }
            });
        }
        "dismiss" => {
            detection.detector.lock().unwrap().dismiss();
            show_panel(app, Panel::Hidden);
        }
        "keep" => {
            detection.detector.lock().unwrap().keep_recording();
            show_panel(app, Panel::Hidden);
        }
        other => anyhow::bail!("unknown action: {other}"),
    }
    Ok(())
}

/// Shows, updates or hides the panel when what it shows changes.
fn show_panel(app: &AppHandle, panel: Panel) {
    let detection = app.state::<DetectionState>();
    {
        let mut current = detection.panel.lock().unwrap();
        if current.as_ref() == Some(&panel) || (current.is_none() && panel == Panel::Hidden) {
            return;
        }
        *current = Some(panel.clone());
    }
    let _ = app.emit(events::DETECTION_PANEL, &panel);
    if panel == Panel::Hidden {
        if let Some(window) = app.get_webview_window(PANEL_WINDOW) {
            let _ = window.hide();
        }
        return;
    }
    let Some(window) = panel_window(app) else {
        return;
    };
    place_near_tray(app, &window);
    let _ = window.show();
}

/// The panel window, created hidden the first time. Always on top, on every Space, not in
/// screen sharing, and clickable without bringing the app forward (on Windows it never
/// takes the focus).
fn panel_window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    if let Some(window) = app.get_webview_window(PANEL_WINDOW) {
        return Some(window);
    }
    let builder = tauri::WebviewWindowBuilder::new(app, PANEL_WINDOW, tauri::WebviewUrl::App("panel.html".into()))
        .title("Nokoe")
        .inner_size(PANEL_WIDTH, PANEL_HEIGHT)
        .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .content_protected(true)
        .accept_first_mouse(true)
        .focused(false)
        .visible(false);
    // Windows activates a window when it is shown again: never take the focus from the call.
    #[cfg(target_os = "windows")]
    let builder = builder.focusable(false);
    builder
        .build()
        .map_err(|e| log::warn!("Could not create the detection panel: {e}"))
        .ok()
}

/// Where the panel goes, in physical pixels: centered on the tray icon, under it when the
/// icon is in the top half of the work area (the macOS menu bar) and over it otherwise
/// (the Windows taskbar), 6 px away, and kept inside the work area, at least 8 px from its
/// left and right edges (both scaled). Without the icon's position: the work area's top
/// right corner when `top` (macOS), its bottom right corner otherwise. `tray` and `work`
/// are (x, y, width, height).
pub fn panel_position(
    tray: Option<(f64, f64, f64, f64)>,
    work: (f64, f64, f64, f64),
    size: (f64, f64),
    scale: f64,
    top: bool,
) -> (f64, f64) {
    let (wx, wy, ww, wh) = work;
    let (width, height) = size;
    let (x, y) = match tray {
        Some((tx, ty, tw, th)) => {
            let x = tx + tw / 2.0 - width / 2.0;
            let y = if ty + th / 2.0 < wy + wh / 2.0 { ty + th + 6.0 * scale } else { ty - height - 6.0 * scale };
            (x, y)
        }
        None => {
            let x = wx + ww - width - 12.0 * scale;
            let y = if top { wy + 8.0 * scale } else { wy + wh - height - 8.0 * scale };
            (x, y)
        }
    };
    // `max` then `min`, not `clamp`: `clamp` panics when the work area is smaller than the
    // panel, and the release build aborts on a panic.
    let x = x.max(wx + 8.0 * scale).min(wx + ww - width - 8.0 * scale);
    let y = y.max(wy).min(wy + wh - height);
    (x, y)
}

/// Next to the tray icon, inside the primary monitor's work area (see `panel_position`).
fn place_near_tray(app: &AppHandle, window: &tauri::WebviewWindow) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let size = (PANEL_WIDTH * scale, PANEL_HEIGHT * scale);
    let work = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| {
            let area = m.work_area();
            (area.position.x as f64, area.position.y as f64, area.size.width as f64, area.size.height as f64)
        })
        .unwrap_or((0.0, 0.0, 1440.0 * scale, 900.0 * scale));
    let (x, y) = panel_position(shell::tray_rect(app), work, size, scale, cfg!(target_os = "macos"));
    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: u64 = 1_000;

    /// Ticks every 1.5 s from `from` to `to` (inclusive) with the same input: the
    /// last panel, and whether any tick said to stop.
    fn run(d: &mut Detector, from: u64, to: u64, on_mic: Option<&str>, recorder: Recorder) -> Output {
        let mut t = from;
        let mut last = d.tick(t, on_mic, recorder, true);
        let mut stopped = last.stop;
        while t + 1_500 <= to {
            t += 1_500;
            last = d.tick(t, on_mic, recorder, true);
            stopped |= last.stop;
        }
        Output { panel: last.panel, stop: stopped }
    }

    fn offer() -> Panel {
        Panel::Offer { app: "Teams".into() }
    }

    #[test]
    fn matches_watched_apps_by_bundle_prefix() {
        let on = vec!["com.brave.Browser.helper".to_string(), "com.microsoft.teams2.helper".to_string()];
        let mac = ProcessIds::Bundle;
        assert_eq!(watched_on_mic(&on, &["teams".into()], mac), Some("Teams"));
        assert_eq!(watched_on_mic(&on, &["browsers".into()], mac), Some("Brave"));
        // Catalog order: Teams before browsers.
        assert_eq!(watched_on_mic(&on, &["browsers".into(), "teams".into()], mac), Some("Teams"));
        assert_eq!(watched_on_mic(&on, &["zoom".into()], mac), None);
        assert_eq!(watched_on_mic(&["app.nokoe".into()], &["teams".into()], mac), None);
        assert_eq!(watched_processes(&on, &["teams".into()], mac), ["com.microsoft.teams2.helper"]);
        assert!(watched_processes(&on, &["zoom".into()], mac).is_empty());
    }

    fn all_apps() -> Vec<String> {
        MEETING_APPS.iter().map(|a| a.id.to_string()).collect()
    }

    #[test]
    fn matches_watched_apps_by_executable_on_windows() {
        let win = ProcessIds::Exe;
        let on = vec!["ms-teams.exe".to_string(), "chrome.exe".to_string()];
        assert_eq!(watched_on_mic(&on, &["teams".into()], win), Some("Teams"));
        assert_eq!(watched_on_mic(&on, &["browsers".into()], win), Some("Chrome"));
        // Classic Teams.
        assert_eq!(watched_on_mic(&["teams.exe".into()], &["teams".into()], win), Some("Teams"));
        // `msedge.exe` is the whole name: WebView2 is not Edge.
        assert_eq!(watched_on_mic(&["msedgewebview2.exe".into()], &["browsers".into()], win), None);
        // Nokoe's own microphone never counts.
        assert_eq!(watched_on_mic(&["nokoe.exe".into()], &all_apps(), win), None);
        assert_eq!(
            watched_processes(&["ms-teams.exe".into(), "zoom.exe".into()], &["teams".into()], win),
            ["ms-teams.exe"]
        );
        // Each system uses only its own list.
        assert_eq!(watched_on_mic(&["com.microsoft.teams2".into()], &["teams".into()], ProcessIds::Exe), None);
        assert_eq!(watched_on_mic(&["ms-teams.exe".into()], &["teams".into()], ProcessIds::Bundle), None);
    }

    fn ids(apps: Vec<MeetingAppInfo>) -> Vec<&'static str> {
        apps.into_iter().map(|a| a.id).collect()
    }

    #[test]
    fn windows_offers_every_app_but_facetime() {
        assert_eq!(ids(catalog_for(Some(ProcessIds::Exe))), ["teams", "zoom", "slack", "webex", "browsers"]);
        assert_eq!(ids(catalog_for(Some(ProcessIds::Bundle))), ["teams", "zoom", "slack", "webex", "facetime", "browsers"]);
        assert!(catalog_for(None).is_empty());
    }

    #[test]
    fn this_system_offers_its_catalog() {
        let ids = |apps: Vec<MeetingAppInfo>| apps.into_iter().map(|a| a.id).collect::<Vec<_>>();
        assert_eq!(ids(meeting_apps()), ids(catalog_for(THIS_SYSTEM)));
        #[cfg(target_os = "macos")]
        assert_eq!(THIS_SYSTEM, Some(ProcessIds::Bundle));
        #[cfg(target_os = "windows")]
        assert_eq!(THIS_SYSTEM, Some(ProcessIds::Exe));
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        assert_eq!(THIS_SYSTEM, None);
    }

    #[test]
    fn windows_identifiers_are_lowercase() {
        for app in MEETING_APPS {
            for (prefix, _) in app.exes {
                assert_eq!(*prefix, prefix.to_lowercase(), "{}: {prefix}", app.id);
            }
        }
    }

    #[test]
    fn a_webview2_process_counts_as_the_app_that_started_it() {
        let entry = |exe: &str, parent: u32| ProcessEntry { exe: exe.into(), parent };
        let processes: HashMap<u32, ProcessEntry> = [
            (1, entry("explorer.exe", 0)),
            (10, entry("ms-teams.exe", 1)),
            (20, entry("msedgewebview2.exe", 10)),
            (30, entry("msedgewebview2.exe", 20)),
            (40, entry("chrome.exe", 1)),
            // Its parent is gone.
            (50, entry("msedgewebview2.exe", 99)),
            // Reused process ids that are each other's parent.
            (60, entry("msedgewebview2.exe", 61)),
            (61, entry("msedgewebview2.exe", 60)),
            // ToolHelp lists the system process as id 0; an orphan's parent id is 0 too.
            (0, entry("[system process]", 0)),
            (70, entry("msedgewebview2.exe", 0)),
        ]
        .into_iter()
        .collect();
        assert_eq!(owner_exe(30, &processes).as_deref(), Some("ms-teams.exe"));
        // Only WebView2 climbs: an app is never counted as its parent (`explorer.exe`).
        assert_eq!(owner_exe(10, &processes).as_deref(), Some("ms-teams.exe"));
        assert_eq!(owner_exe(40, &processes).as_deref(), Some("chrome.exe"));
        assert_eq!(owner_exe(50, &processes).as_deref(), Some("msedgewebview2.exe"));
        // Returns, no hang.
        assert_eq!(owner_exe(60, &processes).as_deref(), Some("msedgewebview2.exe"));
        // Parent id 0 is not a parent: never the system process.
        assert_eq!(owner_exe(70, &processes).as_deref(), Some("msedgewebview2.exe"));
        // Gone.
        assert_eq!(owner_exe(7, &processes), None);
    }

    #[test]
    fn executable_names_are_read_up_to_the_first_nul() {
        let wide: Vec<u16> = "Ms-Teams.exe\0junk".encode_utf16().collect();
        assert_eq!(exe_name_from_wide(&wide), "ms-teams.exe");
        let wide: Vec<u16> = "Zoom.EXE".encode_utf16().collect();
        assert_eq!(exe_name_from_wide(&wide), "zoom.exe");
    }

    #[test]
    fn the_panel_goes_under_a_menu_bar_icon_and_over_a_taskbar_icon() {
        // macOS-like: the menu bar at the top, scale 2.
        assert_eq!(
            panel_position(Some((2000.0, 0.0, 44.0, 48.0)), (0.0, 50.0, 2880.0, 1750.0), (680.0, 208.0), 2.0, true),
            (1682.0, 60.0)
        );
        // Windows, the taskbar at the bottom: over the icon, 6 px away.
        assert_eq!(
            panel_position(Some((1500.0, 1036.0, 24.0, 40.0)), (0.0, 0.0, 1920.0, 1032.0), (340.0, 104.0), 1.0, false),
            (1342.0, 926.0)
        );
        // Windows, the taskbar at the top: the icon's position decides, not `top`.
        assert_eq!(
            panel_position(Some((1500.0, 0.0, 24.0, 40.0)), (0.0, 40.0, 1920.0, 1040.0), (340.0, 104.0), 1.0, false),
            (1342.0, 46.0)
        );
    }

    #[test]
    fn the_panel_stays_inside_the_work_area() {
        // An icon near the right edge, under the work area.
        assert_eq!(
            panel_position(Some((1800.0, 1040.0, 24.0, 40.0)), (0.0, 0.0, 1920.0, 1032.0), (340.0, 104.0), 1.0, false),
            (1572.0, 928.0)
        );
        // Without the icon: top right corner (macOS) or bottom right corner.
        let work = (0.0, 0.0, 1920.0, 1032.0);
        assert_eq!(panel_position(None, work, (340.0, 104.0), 1.0, true), (1568.0, 8.0));
        assert_eq!(panel_position(None, work, (340.0, 104.0), 1.0, false), (1568.0, 920.0));
        // The margins scale.
        assert_eq!(panel_position(None, (0.0, 50.0, 2880.0, 1750.0), (680.0, 208.0), 2.0, true), (2176.0, 66.0));
    }

    #[test]
    fn the_panel_does_not_panic_on_a_tiny_screen() {
        // The right and bottom edges stay inside; `f64::clamp` would panic here.
        assert_eq!(panel_position(None, (0.0, 0.0, 100.0, 50.0), (340.0, 104.0), 1.0, false), (-248.0, -54.0));
    }

    #[test]
    fn offers_after_the_microphone_is_held_for_a_few_seconds() {
        let mut d = Detector::default();
        assert_eq!(d.tick(0, Some("Teams"), Recorder::Idle, true).panel, Panel::Hidden);
        assert_eq!(d.tick(1_500, Some("Teams"), Recorder::Idle, true).panel, Panel::Hidden);
        assert_eq!(d.tick(3_000, Some("Teams"), Recorder::Idle, true).panel, offer());
    }

    #[test]
    fn a_short_grab_of_the_microphone_is_not_a_call() {
        let mut d = Detector::default();
        d.tick(0, Some("Teams"), Recorder::Idle, true);
        d.tick(1_500, None, Recorder::Idle, true);
        assert_eq!(run(&mut d, 3_000, 4_000, Some("Teams"), Recorder::Idle).panel, Panel::Hidden);
        // It has to hold it again from the start.
        assert_eq!(d.tick(6_000, Some("Teams"), Recorder::Idle, true).panel, offer());
    }

    #[test]
    fn no_offer_when_the_engine_cannot_record() {
        let mut d = Detector::default();
        d.tick(0, Some("Teams"), Recorder::Idle, false);
        assert_eq!(d.tick(4_500, Some("Teams"), Recorder::Idle, false).panel, Panel::Hidden);
    }

    #[test]
    fn not_now_lasts_until_the_call_is_over() {
        let mut d = Detector::default();
        run(&mut d, 0, 4_500, Some("Teams"), Recorder::Idle);
        d.dismiss();
        assert_eq!(run(&mut d, 6_000, 30 * S, Some("Teams"), Recorder::Idle).panel, Panel::Hidden);
        // A cut shorter than the grace period is the same call.
        run(&mut d, 31_500, 40 * S, None, Recorder::Idle);
        assert_eq!(run(&mut d, 42 * S, 50 * S, Some("Teams"), Recorder::Idle).panel, Panel::Hidden);
        // Over, and a new call: offered again.
        assert_eq!(run(&mut d, 51_500, 75 * S, None, Recorder::Idle).panel, Panel::Hidden);
        assert_eq!(run(&mut d, 76_500, 81 * S, Some("Teams"), Recorder::Idle).panel, offer());
    }

    #[test]
    fn the_offer_hides_on_its_own_after_a_while() {
        let mut d = Detector::default();
        assert_eq!(run(&mut d, 0, 4_500, Some("Teams"), Recorder::Idle).panel, offer());
        assert_eq!(run(&mut d, 6_000, 4_500 + OFFER_TIMEOUT_MS, Some("Teams"), Recorder::Idle).panel, Panel::Hidden);
        assert_eq!(run(&mut d, 66 * S, 90 * S, Some("Teams"), Recorder::Idle).panel, Panel::Hidden);
    }

    #[test]
    fn stops_the_recording_after_the_grace_period() {
        let mut d = Detector::default();
        run(&mut d, 0, 4_500, Some("Teams"), Recorder::Idle);
        // Record: the offer goes away.
        assert_eq!(run(&mut d, 6_000, 60 * S, Some("Teams"), Recorder::Meeting).panel, Panel::Hidden);
        // Teams hangs up at 60 s: the panel counts down to 80 s.
        let ending = d.tick(61_500, None, Recorder::Meeting, true);
        assert_eq!(ending.panel, Panel::Ending { app: "Teams".into(), stop_at: 60 * S + END_GRACE_MS });
        assert!(!ending.stop);
        assert!(!run(&mut d, 63 * S, 79_500, None, Recorder::Meeting).stop);
        let last = d.tick(81 * S, None, Recorder::Meeting, true);
        assert!(last.stop);
        assert_eq!(last.panel, Panel::Hidden);
        // Only once.
        assert!(!d.tick(82_500, None, Recorder::Meeting, true).stop);
    }

    #[test]
    fn a_short_cut_does_not_stop_the_recording() {
        let mut d = Detector::default();
        run(&mut d, 0, 30 * S, Some("Teams"), Recorder::Meeting);
        assert!(matches!(run(&mut d, 31_500, 40 * S, None, Recorder::Meeting).panel, Panel::Ending { .. }));
        // Teams takes the microphone back: no countdown, no stop.
        assert_eq!(d.tick(42 * S, Some("Teams"), Recorder::Meeting, true).panel, Panel::Hidden);
        assert!(!run(&mut d, 43_500, 70 * S, Some("Teams"), Recorder::Meeting).stop);
    }

    #[test]
    fn keep_recording_cancels_the_stop() {
        let mut d = Detector::default();
        run(&mut d, 0, 30 * S, Some("Teams"), Recorder::Meeting);
        run(&mut d, 31_500, 35 * S, None, Recorder::Meeting);
        d.keep_recording();
        let after = run(&mut d, 36 * S, 60 * S, None, Recorder::Meeting);
        assert!(!after.stop);
        assert_eq!(after.panel, Panel::Hidden);
    }

    #[test]
    fn a_recording_started_by_hand_also_stops_when_the_call_ends() {
        let mut d = Detector::default();
        // Recording first, then Teams joins.
        run(&mut d, 0, 10 * S, None, Recorder::Meeting);
        run(&mut d, 11_500, 40 * S, Some("Teams"), Recorder::Meeting);
        assert!(run(&mut d, 41_500, 65 * S, None, Recorder::Meeting).stop);
    }

    #[test]
    fn a_recording_without_a_call_never_stops_on_its_own() {
        let mut d = Detector::default();
        let out = run(&mut d, 0, 120 * S, None, Recorder::Meeting);
        assert!(!out.stop);
        assert_eq!(out.panel, Panel::Hidden);
        // Nor does one that only saw a grab shorter than a call.
        run(&mut d, 121_500, 123 * S, Some("Teams"), Recorder::Meeting);
        assert!(!run(&mut d, 124_500, 160 * S, None, Recorder::Meeting).stop);
    }

    #[test]
    fn stopping_by_hand_during_the_call_brings_no_new_offer() {
        let mut d = Detector::default();
        run(&mut d, 0, 4_500, Some("Teams"), Recorder::Idle);
        run(&mut d, 6_000, 20 * S, Some("Teams"), Recorder::Meeting);
        assert_eq!(run(&mut d, 21_500, 40 * S, Some("Teams"), Recorder::Idle).panel, Panel::Hidden);
    }

    #[test]
    fn quick_notes_and_saving_are_left_alone() {
        let mut d = Detector::default();
        let out = run(&mut d, 0, 10 * S, Some("Teams"), Recorder::Busy);
        assert_eq!(out.panel, Panel::Hidden);
        assert!(!run(&mut d, 11_500, 40 * S, None, Recorder::Busy).stop);
    }

    #[test]
    fn the_panel_is_sent_with_its_kind() {
        let json = serde_json::to_value(Panel::Ending { app: "Teams".into(), stop_at: 5 }).unwrap();
        assert_eq!(json, serde_json::json!({ "kind": "ending", "app": "Teams", "stopAt": 5 }));
        assert_eq!(serde_json::to_value(Panel::Hidden).unwrap(), serde_json::json!({ "kind": "hidden" }));
    }
}
