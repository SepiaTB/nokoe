# Building and testing on Windows

A guide to building Nokoe on a Windows PC and testing it (D41). The code is already prepared ([research/08-windows.md](research/08-windows.md)); it still has to be checked on a real Windows machine. For now there is no Windows build in GitHub Actions and no signed installer. For the Mac, see [building-macos.md](building-macos.md).

## What you need

Windows 10 (version 1809 or later) or 11, 64-bit, and:

| What | How |
|---|---|
| **Visual Studio C++ build tools** | Install [Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/) and select the **"Desktop development with C++"** workload. Full Visual Studio is not needed |
| **Rust** | With [rustup](https://rustup.rs) (`rustup-init.exe`), using the default options. It uses the Microsoft compiler (`x86_64-pc-windows-msvc`) |
| **CMake** | `winget install Kitware.CMake`. It builds whisper.cpp for the Whisper models (D40) |
| **LLVM** | `winget install LLVM.LLVM`. Whisper's Rust bindings need its `libclang`. If it is not in `C:\Program Files\LLVM`, set `LIBCLANG_PATH` to its `bin` folder |
| **Node.js 22** or later | From [nodejs.org](https://nodejs.org) |
| **Git** | From [git-scm.com](https://git-scm.com), to clone the repository |
| WebView2 | Comes with Windows 11 and with an up-to-date Windows 10. If it is missing, the app installer downloads it |

After installing Rust, Node, CMake or LLVM, **open a new terminal** so they are found.

## Build

In PowerShell:

```powershell
git clone https://github.com/SepiaTB/nokoe.git
cd nokoe
node scripts/build-windows.mjs
```

The script:

1. checks the requirements and says how to install anything that is missing;
2. installs the UI dependencies (`npm ci`);
3. builds the installer with `npm run tauri build -- --bundles nsis`, with the compiler flags whisper.cpp needs to be fast (see "Known issues").

The first build takes a while (it downloads and compiles all the Rust dependencies, and ONNX Runtime). When it finishes, it says where the installer is: `src-tauri\target\release\bundle\nsis\Nokoe_<version>_x64-setup.exe`.

Options:

- `--check`: only check the requirements.
- `--with-tests`: also run the UI and core tests before building.

To develop with the window open and hot reload, as on the Mac: `npm run tauri dev`.

## Install

Double-click the `-setup.exe`. Since the installer is not signed, **Windows SmartScreen** warns you the first time: "More info" → "Run anyway".

The app shows up in the **system tray** (next to the clock; it may be hidden behind the arrow for hidden icons), with the app icon in color.

## Test

Follow [manual-testing.md](manual-testing.md), with these differences:

- **Permissions.** There is no system recording permission like on macOS. The microphone does have one: Settings → Privacy & security → Microphone → "Let desktop apps access your microphone" must be on.
- **System audio.** It is recorded with WASAPI *loopback* on the default output. Check that "Others" ("Otros") is transcribed with Teams, with a video and with Bluetooth headphones.
- **Echo without headphones.** With speakers, what the others say must not show up as "Me" ("Yo").
- **Teams still hears you** while recording (Windows shares the microphone).
- **Whisper (Catalan).** It runs on the CPU and is slow: about 30 seconds per sentence with Large v3 Turbo on a laptop. Test it with a short video, or with the Small model, and expect the "runs on the CPU" note in Models and in Re-transcribe. There is no automatic test with a real Whisper model on Windows.
- **Notes with Claude Code.** It is launched with `cmd /C claude`. If Claude Code is installed and logged in in that terminal, Test connection ("Probar conexión") should say it is installed.
- **API keys.** They are stored in the Windows Credential Manager (Windows Credentials → "app.nokoe").
- **Copying the notes** from the tray icon menu ("Copiar las notas de la última reunión").
- **Meeting detection.** Off by default: turn it on in Settings and follow section 11a of [manual-testing.md](manual-testing.md#11a-meeting-detection-windows) in a real Teams call. Build with `node scripts/build-windows.mjs --with-tests`, so the core tests also run on Windows.

### Where the data is

| What | Folder |
|---|---|
| Meetings (audio, transcript, notes) | `%APPDATA%\app.nokoe\meetings` |
| Models | `%APPDATA%\app.nokoe\models` |
| Settings | `%APPDATA%\app.nokoe\settings.json` |
| Logs | `%LOCALAPPDATA%\app.nokoe\logs` |

If something fails, the log is the most useful thing: note the version (it shows in the icon menu) and what you were doing, and attach the log.

## Known issues

- **Build from a short path.** If the repository is in a deeply nested folder, the build can fail with `LINK : fatal error LNK1104: cannot open file '...\build_script_build.exe'`: Windows' 260-character path limit is exceeded inside `src-tauri\target`. Clone it somewhere short, such as `C:\dev\Nokoe`.

- **Whisper (Catalan) runs on the CPU.** It works as on the Mac, but without the GPU it is slow: the app gives Whisper every sentence as its own 30-second window, and with Large v3 Turbo that took about 30 s per sentence on a laptop (Core i7-1355U), so a 13-minute video would take about 40 minutes. Small transcribed the same video in about 13 minutes, with a worse Catalan. Parakeet is still the default and is much faster in Spanish and English.

- **Build with `node scripts/build-windows.mjs`, not with a plain `npm run tauri build`.** With the Visual Studio generator, `cmake-rs` drops `/O2` and whisper.cpp is built with no optimization, about ten times slower. The script defines the flags and, when they change, cleans the cached whisper.cpp build (Cargo does not notice them). If you built with `npm run tauri build` before, run the script once: it rebuilds whisper.cpp, which takes several minutes.

- **Building for Windows from the Mac** (`cargo check --target x86_64-pc-windows-msvc`) stops when compiling the Windows resources: it needs `llvm-rc` or `rc.exe`. You have to build on Windows.
