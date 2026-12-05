# Windows version

Analysis for a decision (December 4, 2026). Question: how far are we from building it for Windows, for people who do not use a Mac?

## Short answer

Close. It is not a change of direction: every piece of the core works on Windows and there are only a handful of macOS details in our code. What is really missing is **building on Windows** (with a GitHub Actions runner or a PC) and **testing it on a real Windows machine**.

## The pieces, one by one

| Piece | Windows |
|---|---|
| Tauri (window, tray icon, shortcuts) | ✅ Official. The icon goes in the system tray instead of the menu bar |
| Capture with `cpal` | ✅ WASAPI. System audio is captured the same way as on Mac: by opening an input on the output device ("loopback"). In shared mode, so it does not lock the microphone away from Teams |
| Echo cancellation (`sonora`) | ✅ Pure Rust, with SSE2/AVX2 |
| Parakeet (`transcribe-rs` + ONNX Runtime) | ✅ `ort` ships a prebuilt ONNX Runtime for Windows |
| API keys (`keyring`) | ✅ Windows Credential Manager |
| Trash (`trash`) | ✅ |
| Notes with Claude Code | ✅ Done: on Windows it is launched with `cmd /C` (which finds `claude.cmd`); on macOS, with a login shell |
| Copy notes from the tray icon menu | ✅ Done: Tauri's clipboard plugin instead of `pbcopy` |
| Tray icon | ✅ Done: outside macOS the app icon is used, in color (the black template would get lost on a dark taskbar) |
| Signing | ⚠️ Without a certificate, Windows SmartScreen warns the first time ("Run anyway") |

## What it would take

1. **Code:** done (December 5). Checking that it builds from the Mac (`cargo check --target x86_64-pc-windows-msvc`) gets through the dependencies, but stops at the Tauri script that compiles the Windows resources (icon and manifest with `tauri-winres`), because it needs `llvm-rc` or `rc.exe`. To really check it, it has to be built on Windows or on a GitHub runner.
2. **Build:** a `windows-latest` job in the Build workflow that produces the `.msi` or `.exe` installer. Windows runners use up quota faster than Linux ones (less than macOS ones). Building from the Mac is possible (cargo-xwin), but fragile.
3. **Real test:** someone with Windows installs it and goes through [manual-testing.md](../manual-testing.md): microphone permissions, system audio, echo and notes.

**To decide:**
- Do we add Windows to the Build workflow?
- Who tests it?
- Do we sign the installer or accept the SmartScreen warning?

**Decided (December 5, D41):** a guide and a script to build on a Windows PC. Someone with a Windows PC tests it. For now, no workflow and no signing: SmartScreen will warn the first time.

**Done (December 5):** guide and script in [building-windows.md](../building-windows.md). It still has to be built and tested on a PC.
