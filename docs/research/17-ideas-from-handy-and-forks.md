# Ideas from Handy and its forks

Research for the roadmap (December 5, 2026), from the user's notes: how Handy builds and publishes for every system, and which features its forks add that could fit this app. Handy (MIT, 41k stars, 3.9k forks) is the reference already used for the look (D46).

## How Handy builds and publishes

- **`release.yml`, run by hand.** A first job reads the version from `tauri.conf.json` and creates a **draft release** `vX.Y.Z` with generated notes. A matrix then calls a reusable `build.yml` once per target, and each one uploads its files to that draft.
- **Seven targets:** macOS Apple Silicon (`macos-26`) and Intel, Linux `.deb` (Ubuntu 22.04), AppImage and `.rpm` (24.04), Linux ARM64, Windows x64 and Windows ARM64.
- **`build.yml`** installs the dependencies per system:
  - Linux: GTK/WebKit, ALSA and AppIndicator packages.
  - Vulkan SDK: for whisper.cpp on the GPU on Windows and Linux.
  - Windows ARM64: LLVM.
- **Builds with `tauri-apps/tauri-action`**, which compiles, bundles and uploads in one step.
- **Signing:**
  - Apple certificate and notarization (`APPLE_CERTIFICATE`, `APPLE_ID`, `APPLE_TEAM_ID`…).
  - Windows with Azure Trusted Signing (`trusted-signing-cli`).
  - The updater key (`TAURI_SIGNING_PRIVATE_KEY`) for in-app updates.
- **Caching:** `rust-cache` on normal builds but **never on releases**, so a stale cached native library cannot end up in a published file.

**What applies here:**

- We already have `build.yml` (macOS only) and `release.yml` (D23). Releases are made from the Mac because GitHub's macOS runners did not start on December 4 (D24).
- Windows is built by hand on a PC, by someone with Windows (D41).
- The step that removes that dependency is a Windows job in the same matrix. Whisper is not built on Windows (D40), so it needs neither cmake nor LLVM: a plain `windows-latest` with Node and Rust.
- **Cost:** the repository is private, and private repositories spend Actions minutes with a multiplier (macOS ×10, Windows ×2 over Linux). Public repositories do not spend minutes. So Windows in Actions is cheap now; macOS can wait for the public repository (D45), or stay on the Mac.

## Features in the forks

The most-starred forks: Parler (240 stars), klava-nevinovata (71), AIVORelay (63), and one by Wordcab with a PII layer. Most are dictation tools (speak into any text field), which is not this app's job, but some ideas carry over:

| Idea | Seen in | Fit here |
|---|---|---|
| **Custom words fixed in the transcript itself**, with fuzzy matching and find-and-replace (with regular expressions) | AIVORelay | Good. The vocabulary already goes to the AI (D18), but Parakeet keeps writing the same names wrong in the transcript and the export (in the December 5 daily, several names came out spelled as heard) |
| **Choosing the microphone** (a preferred one when several are connected) | AIVORelay | Good: today the app uses the system's default input |
| **Start and stop from outside the app** (command-line flags, a recording CLI) | Handy, AIVORelay | Good: Shortcuts, Raycast, a calendar script. On macOS a URL scheme (`meeting-notes://record`) is the usual way |
| **Subtitles (SRT/VTT)** with timestamps | AIVORelay (through ElevenLabs) | Good for imported videos: the segments already have times |
| **Hiding personal data (PII)** before the text leaves the computer | Wordcab's fork | Worth looking at for the cloud AI connectors |
| **Fewer Whisper hallucinations** on silence | klava-nevinovata | Partly done: `WHISPER_HALLUCINATIONS` drops the subtitle credits. To check when Catalan is tested |
| **Sound tags such as "(laughter)"** | AIVORelay, with ElevenLabs Scribe | See below |
| **Cloud transcription** (Deepgram, Soniox, ElevenLabs) | AIVORelay | Not pursued: the audio would leave the Mac, against local transcription (D1, D4) and the README's promise ("audio never leaves your Mac") |
| Profiles per app, text-to-speech, sending a screenshot to ChatGPT, voice commands | AIVORelay | Dictation features, out of scope |

## Laughter

The user's idea: people laugh, the transcript does not show it, and the AI takes a joke literally. If the transcript marked laughter, the prompt could tell the AI that laughter usually means the previous sentence was a joke or ironic.

- **Parakeet never marks it.** No transcript on the user's Mac has a laughter tag. Whisper sometimes writes "(risas)", but not reliably.
- **An audio event model can detect it.** For example YAMNet (Apache-2.0, trained on AudioSet, with a "Laughter" class among its 521), which takes 16 kHz mono audio in windows of about a second. That is the format the app already keeps. It would run with `ort`, which the app already uses, on both channels after the recording (as voice separation does, D31), and mark `[risas]` on the sentence it falls on or right after.
- **To find out before deciding:**
  - whether there is a reliable ONNX version and how big it is;
  - how often it gets it right on real recordings (many laughs are short and overlap with speech);
  - whether it is better live or only at the end.

  Cloud models (ElevenLabs Scribe) tag laughter, but they are ruled out like cloud transcription.

## Sources

- Handy: `github.com/cjpais/Handy`, `.github/workflows/release.yml` and `build.yml`.
- Forks: `github.com/MaxITService/AIVORelay`, `github.com/Melvynx/Parler`, `github.com/egsok/klava-nevinovata`, `github.com/info-wordcab/Handy` (READMEs read on December 5, 2026).
- YAMNet: the AudioSet classifier published by Google (TensorFlow models), Apache-2.0.
