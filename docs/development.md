# Development

Everything you need to work on the code. To build the app, see [building.md](building.md) ([building-macos.md](building-macos.md) on macOS, [building-windows.md](building-windows.md) on Windows); to publish releases, [releasing.md](releasing.md).

## Requirements

- macOS 14.6 or later on Apple Silicon.
- Rust (stable), Node.js 22, the Xcode Command Line Tools and `cmake` (`brew install cmake`), which builds whisper.cpp for the Whisper models (D40). Full Xcode is not needed.
- For the examples and the real-model test: the models downloaded from the app (in `~/Library/Application Support/com.meetingnotes.desktop/models/`).

## Commands

| Command | What it does |
|---|---|
| `npm install` | UI and Tauri dependencies |
| `npm run tauri dev` | The full app in development mode. macOS asks for permissions for the terminal it is launched from, not for the app |
| `npm run dev` and open http://localhost:1420 | The UI only, with a **mock core** that simulates a recording: no mic, no permissions and no Rust build (D17) |
| `npm test` | UI component tests (Vitest) |
| `npx tsc --noEmit` | Type checking |
| `cd src-tauri && cargo test` | Core tests, including the recording pipeline integration test. It must pass with no warnings |
| `cd src-tauri && cargo test --test real_model -- --ignored` | Voice generated with `say` → Silero → Parakeet, with the real models |
| `cd src-tauri && cargo test --test voice_separation -- --ignored` | End-to-end voice separation with two `say` voices (needs the voice models) |
| `cd src-tauri && cargo run --release --example diarize_wav -- <meeting folder>` | Separates the voices of a meeting and shows who says each sentence (`--threshold`, `--speakers`, `--turns` for diagnostics) |
| `cd src-tauri && cargo run --release --example transcribe_wav -- audio.wav [--notes claude-cli]` | The real pipeline on a WAV and, optionally, the notes. Useful to reproduce problems with a meeting's WAV files |
| `node scripts/screenshots.mjs [--lang en\|es]` | Regenerates the README screenshots in English (`docs/images/`) and Spanish (`docs/images/es/`), with `npm run dev` running and Chrome installed |
| `swift scripts/icon.swift src-tauri/icons/app-icon.png` and `npx tauri icon src-tauri/icons/app-icon.png` | Regenerates the app icon |
| `node scripts/version.mjs` | The app version in each file |
| `npm run release -- X.Y.Z [--dry-run]` | Release from your Mac: runs the checks and the tests, builds and uploads a draft to GitHub (see [releasing.md](releasing.md#release-from-your-mac)) |
| `npm run landing` and open http://localhost:4321 | The download page (`landing/`), with the README screenshots. `npm run landing:build` writes it to `landing/dist` for GitHub Pages, once the repository is public (D45) |
| `node scripts/build-windows.mjs [--check] [--with-tests]` | On a Windows PC: checks the requirements and builds the `.exe` installer (see [building-windows.md](building-windows.md)) |

To generate Spanish test audio:

```bash
say -v "Eddy (Español (España))" -o test.aiff "Mañana revisamos el presupuesto."
afconvert -f WAVE -d LEI16@16000 -c 1 test.aiff test.wav
```

## Structure

```
src-tauri/            Rust core (details in architecture.md)
  src/audio/          capture, resampling, WAV and levels
  src/transcription/  segmenter (VAD), Parakeet engine, transcription queue and echo
  src/notes/          prompts and AI providers
  src/session.rs      orchestration of a recording
  src/commands.rs     commands the UI calls
  tests/              real-model tests
  examples/           transcribe_wav
src/                  React + TypeScript window
  components/         views (recording, meetings, settings)
  i18n/               UI languages: i18next and one translation file per language (D57)
  api.ts, types.ts    contract with the core (types duplicated from Rust, in camelCase)
  dev/mockCore.ts     mock core for npm run dev
  test/               fake core and data for the component tests
scripts/              version, README screenshots and icon
docs/                 documentation (in English)
```

## Tests

The strategy is in D22 in [decisions.md](decisions.md). In short:

- **Core:** unit tests in each module and an integration test of the recording pipeline with synthetic audio (`session.rs`).
- **UI:** component tests with Vitest and Testing Library. `src/test/core.ts` replaces Tauri's `invoke` and `listen`: each test declares the commands it needs with `core.on(...)` and fires events with `core.emit(...)`. They run in English (`src/test/setup.ts`), so they query the English labels.
- **Real model:** `tests/real_model.rs`, ignored by default because it needs the models.
- **Manual:** permissions and real audio, with [manual-testing.md](manual-testing.md).

## UI languages

The texts the user sees are in `src/i18n/locales/<code>.json`, one file per language (D48, D57). The window uses them with `t("section.key")` and the core with `tr!("section.key")` (`src-tauri/src/i18n.rs`), so a new text goes into every file. `npx vitest run` checks that every file has the same keys, variables and tags as `en.json`, and `cargo test` that the core lists every file.

To add a language: copy `en.json` to `<code>.json`, translate it (including `language.name` and the date formats in `core`) and add a line to `LOCALES` in `src-tauri/src/i18n.rs`.

## Conventions

- Code, comments, documentation and commits in English (D47). What the user sees goes through the translation files (see above). `README.md` is in English, with a Spanish version in `README.es.md`.
- Atomic commits with a prefix (`feat`, `fix`, `docs`, `test`, `ci`…) and the scope in parentheses: `fix(echo): …`.
- If you add a command or an event, add it to `src/api.ts`, `src/types.ts` and the mock core as well.
- Every batch of changes bumps the version and gets its own section in `CHANGELOG.md`, even if it is not released (D27). See [releasing.md](releasing.md#versions-during-development).
- New decisions go to [decisions.md](decisions.md); if one changes, it is marked as superseded and the new one is added.
- `CLAUDE.md` has the context for working with Claude Code.

## Documentation

| Document | Contents |
|---|---|
| [decisions.md](decisions.md) | What was decided, why, and what was ruled out |
| [roadmap.md](roadmap.md) | Status of each requirement and phase, and what is pending |
| [architecture.md](architecture.md) | Modules, threads, the UI ↔ core contract and data on disk |
| [building.md](building.md) | Building on each system, with the [macOS](building-macos.md) and [Windows](building-windows.md) guides |
| [releasing.md](releasing.md) | Versions during development, GitHub workflows and publishing releases |
| [manual-testing.md](manual-testing.md) | Checklist for testing with real audio |
| [research/01-how-it-works.md](research/01-how-it-works.md) | How note takers work, the flow and the costs |
| [research/02-audio-capture.md](research/02-audio-capture.md) | System and mic capture on macOS, Windows and Linux |
| [research/03-existing-solutions.md](research/03-existing-solutions.md) | Meetily, ownscribe and friends: a comparison |
| [research/04-live-transcription.md](research/04-live-transcription.md) | Levels of "live" and transcription engines |
| [research/05-desktop-app.md](research/05-desktop-app.md) | Tauri, where the core lives and the contract |
| [research/06-podcast-test.md](research/06-podcast-test.md) | A podcast test: cuts, echo, language, voice separation and notes |
| [research/07-mobile.md](research/07-mobile.md) | A mobile app: what it would take, and the alternative of importing audio |
| [research/08-windows.md](research/08-windows.md) | What is missing for the Windows version |
| [research/09-catalan-and-other-models.md](research/09-catalan-and-other-models.md) | Catalan and the transcription model picker |
| [research/10-disk-space.md](research/10-disk-space.md) | How much space meetings take and cleanup options |
| [faq.md](faq.md) | Mic shared with Teams, headphones, privacy, languages |
| [references.md](references.md) | All the links |
