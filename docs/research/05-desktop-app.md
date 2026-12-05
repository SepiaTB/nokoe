# 5. The desktop app

> Research from December 4, 2026.

## Pattern: one core, several ways to use it

The app is a thin layer that triggers actions and shows the state; underneath sits the core, which records, transcribes and generates the notes. That way the CLI and the app can coexist using the same engine. The only rule is that **the logic lives in the core, not in the UI**.

### Case study: lightnovel-crawler (lncrawl)

[lncrawl](https://github.com/lncrawl/lightnovel-crawler) went from being a CLI to having a "desktop app". According to its code, it works like this:

- The same Python engine, plus a **FastAPI** server.
- `lncrawl app` starts that server in the background on a free port of the machine, and opens the web UI in Chrome/Chromium in **"app mode"** (a window without an address bar). If it cannot find Chromium, it uses the regular browser (`server/webview.py`).
- The UI is a website that lives in another repository (lncrawl-web) and is built into the package.
- It is packaged into a single executable with **PyInstaller** (`setup_pyi.py`), and on Windows they add an installer with Inno Setup (`installer/installer.iss`).

In other words: a local web application inside a window. We **ruled it out** because it does not integrate well with the system: no menu bar icon, no global shortcuts, no permissions of its own.

## UI options

| Approach | How it works | Pros | Cons | Examples |
|---|---|---|---|---|
| **Local server + web window** | The core exposes an HTTP API and the UI is a website | Reuses web skills; everything in Python | No native integration | lncrawl |
| **Tauri** ✅ | A Rust layer with a web UI, using the system's own web engine | Lightweight; menu bar icon, global shortcuts, notifications, auto-update, external binaries ("sidecar") | Requires learning some Rust | Handy, Meetily |
| **Electron** | Like Tauri, but with Node and its own Chromium | Everything in JavaScript | Heavy (over 150 MB, lots of RAM) | VS Code, Slack |
| **Native SwiftUI** | Menu bar app in Swift | The best macOS integration | Mac only, another language | — |

**Why Tauri:**

- The UI is built with the web technology we already know.
- Handy has exactly the size and shape we are after (global shortcut, menu bar icon, settings window) and is MIT: it works as a template.
- It allows moving the whole core to Rust, as Handy and Meetily have done.

## Where the core lives

| | **A. Rust inside Tauri** ✅ | **B. Swift helper** | **C. Python helper or server** |
|---|---|---|---|
| **Pieces** | `cidre` (taps) + `cpal` (mic) + `silero_rs` (VAD) + `transcribe-rs` (Parakeet). As implemented: `cpal` for both sources (D12) and the `transcribe-rs` VAD | SpeechAnalyzer or FluidAudio, sending JSON events to Tauri | `audiotee`/`catap` + Silero + parakeet-mlx, or WhisperLiveKit |
| **Live** | Level 2.5 | Level 3 out of the box | Level 3 |
| **Single binary** | ✅ | ❌ (Rust + Swift) | ❌ (plus a heavy Python) |
| **Windows in the future** | ✅ | ❌ | Depends |
| **Effort** | Medium-high, with Meetily as an MIT template | Medium | The fastest prototype |
| **Risk** | More Rust (audio threads, async) | Two languages, Mac only | Packaging and resource usage |

We chose **A**. B remains a possible engine "plugin" in the future (for example, to use Apple SpeechAnalyzer).

## Contract between the UI and the core

It is defined before writing code, so that the UI does not depend on the engine underneath.

**Commands (UI → core):**

- `start_recording` / `stop_recording`
- `transcribe_file(path)`
- `summarize(meeting, template)`
- `list_meetings` / `get_meeting(id)`

**Events (core → UI):**

- `recording_started` / `recording_stopped`
- `audio_level` (mic and system)
- `segment` (draft or final, with channel and timestamps)
- `progress`
- `notes_updated` / `summary_ready`
- `error`

In Tauri, these commands are Tauri *commands* (called with `invoke` from the frontend) and events are emitted with `emit`. The transcription engine sits behind a Rust trait so it can be swapped (Parakeet, Whisper, Apple SpeechAnalyzer, Voxtral…).

## Permissions, signing and packaging

- The app requests the permissions. Its `Info.plist` must declare microphone and system audio usage.
- During development, macOS may ask for the permissions again after each rebuild.
- With a native Rust core there is no Python to package: it is a single binary. The models (Parakeet v3 int8, a few hundred MB) are downloaded on first launch, as Handy does.

## AI configuration for the notes

A settings screen with three provider types:

- **Local model:** Ollama or another OpenAI-compatible server.
- **API key:** for example a Claude one, stored in the macOS Keychain and not in a file.
- **Claude session:** call Claude Code in non-interactive mode (`claude -p`), which uses the user's signed-in session.
