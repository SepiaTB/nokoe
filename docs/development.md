# Development

Everything you need to work on the code. To build the app, see [building.md](building.md) ([building-macos.md](building-macos.md) on macOS, [building-windows.md](building-windows.md) on Windows); to publish releases, [releasing.md](releasing.md).

## Requirements

- macOS 14.6 or later on Apple Silicon.
- Rust (stable), Node.js 22, the Xcode Command Line Tools and `cmake` (`brew install cmake`), which builds whisper.cpp for the Whisper models (D40). Full Xcode is not needed.
- For the examples and the real-model test: the models downloaded from the app (in `~/Library/Application Support/app.nokoe/models/`).

## Commands

| Command | What it does |
|---|---|
| `npm install` | UI and Tauri dependencies |
| `npm run tauri dev` | The full app in development mode. macOS asks for permissions for the terminal it is launched from, not for the app. Quit the installed or built app first (tray menu → Quit): the app is single instance, so a second launch exits silently and only shows the window of the one that is already running |
| `npm run dev` and open http://localhost:1420 | The UI only, with a **mock core** that simulates a recording: no mic, no permissions and no Rust build (D17). Add `?setup` for a first run (the setup, then no transcripts or notes) or `?empty` for no transcripts or notes (D92) |
| `npm test` | UI component tests (Vitest) |
| `node --test ".github/scripts/*.test.mjs"` | Tests of the scripts the issue workflows run (triage, D89; draft plans, D90), with Node's own test runner, and of the rules every workflow follows: written plainly enough for the checks to read it (no keys in quotes, steps in braces or anchors), only the triggers allowed (never `pull_request_target`), actions pinned by commit and none in a folder of the repository, read-only permissions at the top, checkouts without the token, no untrusted value in a script (`run:`, or `script:` of github-script). The Tests workflow runs them too |
| `npx tsc --noEmit` | Type checking |
| `cd src-tauri && cargo test` | Core tests, including the recording pipeline integration test. It must pass with no warnings |
| `cd src-tauri && cargo test --test real_model -- --ignored` | Voice generated with `say` → Silero → Parakeet, with the real models |
| `cd src-tauri && cargo test --test voice_separation -- --ignored` | End-to-end voice separation with two `say` voices (needs the voice models) |
| `cd src-tauri && cargo run --release --example diarize_wav -- <meeting folder>` | Separates the voices of a meeting and shows who says each sentence (`--threshold`, `--speakers`, `--turns` for diagnostics) |
| `cd src-tauri && cargo run --release --example transcribe_wav -- audio.wav [--notes claude-cli]` | The real pipeline on a WAV and, optionally, the notes. Useful to reproduce problems with a meeting's WAV files |
| `cd src-tauri && cargo test --lib detection::macos -- --ignored --nocapture` | Meeting detection against the real system: lists Core Audio's audio processes and which use the microphone (D64) |
| `cd src-tauri && cargo test --lib detection::wasapi -- --ignored --nocapture` | Meeting detection on Windows against the real system: the capture sessions, their processes and which apps use the microphone (D64) |
| `cd src-tauri && cargo build`, then `npx @modelcontextprotocol/inspector target/debug/nokoe --mcp` | Tries the MCP server for your own AI (D85) without an AI app: lists its tools and calls them. Without the inspector, `printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}' \| target/debug/nokoe --mcp` prints its answer to `initialize` |
| `npm run dev` and open http://localhost:1420/panel.html | The meeting detection panel with the mock core: the offer, or the countdown with `?panel=ending` |
| `node scripts/screenshots.mjs [--lang en\|es\|ca]` | Regenerates the screenshots of the READMEs and the landing page in English (`docs/images/`), Spanish (`docs/images/es/`) and Catalan (`docs/images/ca/`), with `npm run dev` running and Chrome installed |
| `node scripts/logo/render.mjs`, then `npx tauri icon src-tauri/icons/app-icon.png` (and delete the `android/` and `ios/` folders it creates) | Redraws the logo (D73) from `scripts/logo/logo.html` with headless Chrome: the app icon, the menu bar icon, the window's and the READMEs' icon, and the social preview; then every app icon size |
| `node scripts/version.mjs` | The app version in each file |
| `npm run pr-check` (or `-- --pr <n>`, `-- --issue <n> <n>…`) | The mechanical checks of a branch or a pull request: typographic quotes, the version, the CHANGELOG, roadmap edits, decision numbers, the description's sections and a conflict with `main` (D81); the PR check workflow runs it on every pull request. For backlog plans, also the files changed on `main` since "Planned against", and the other ready tasks that name the same files, the settings version or the same shared type (D88) |
| `git tag vX.Y.Z && git push origin vX.Y.Z` | Release: GitHub Actions builds every system and creates a draft (D75, see [releasing.md](releasing.md#publishing-a-release)) |
| `npm run release -- X.Y.Z [--dry-run]` | Fallback release from your Mac, if GitHub has no macOS runner (see [releasing.md](releasing.md#fallback-release-from-your-mac)) |
| `npm run landing` and open http://localhost:4321 | The download page (`landing/`), with the README screenshots: English in `index.html`, Spanish and Catalan in `es/` and `ca/` (keep the three in step). `npm run landing:build` writes it to `landing/dist` for GitHub Pages, once the repository is public (D45) |
| `node scripts/build-windows.mjs [--check] [--with-tests]` | On a Windows PC: checks the requirements and builds the `.exe` installer (see [building-windows.md](building-windows.md)) |

To generate Spanish test audio:

```bash
say -v "Eddy (Español (España))" -o test.aiff "Mañana revisamos el presupuesto."
afconvert -f WAVE -d LEI16@16000 -c 1 test.aiff test.wav
```

To take screenshots with another dev server, or in two runs at once, set the app's address and Chrome's port (9333 by default; with the same one, a run takes its pictures in the other's Chrome):

```bash
APP_URL=http://localhost:5320 DEVTOOLS_PORT=9444 node scripts/screenshots.mjs --lang en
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
scripts/              version, release, README screenshots, the logo (logo/) and Windows build
docs/                 documentation (in English)
.claude/skills/       Claude Code skills for the repeated workflows (D53)
```

## Tests

The strategy is in D22 in [decisions.md](decisions.md). In short:

- **Core:** unit tests in each module and an integration test of the recording pipeline with synthetic audio (`session.rs`).
- **UI:** component tests with Vitest and Testing Library. `src/test/core.ts` replaces Tauri's `invoke` and `listen`: each test declares the commands it needs with `core.on(...)` and fires events with `core.emit(...)`. They run in English (`src/test/setup.ts`), so they query the English labels.
- **Real model:** `tests/real_model.rs`, ignored by default because it needs the models.
- **Landing page and READMEs:** the `landing/*.test.js` files test the three landing pages and the three READMEs as they are, in Vitest's jsdom: for example which file of a release each system gets, the download menu's keyboard, and that every screenshot they show exists.
- **Manual:** permissions and real audio, with [manual-testing.md](manual-testing.md).
- **Issue workflows:** `.github/scripts/*.test.mjs`, with Node's own test runner (`node --test`), not Vitest: the triage script (D89), the draft-plan script and workflow (D90), the comparison of a plan with its page (against what GitHub's renderer answered, in `page-text.fixtures.json`), their Markdown helpers, and the rules every workflow in `.github/workflows/` follows (S15), read with `.github/scripts/workflow-text.mjs`.

## UI languages

The texts the user sees are in `src/i18n/locales/<code>.json`, one file per language (D48, D57). The window uses them with `t("section.key")` and the core with `tr!("section.key")` (`src-tauri/src/i18n.rs`), so a new text goes into every file. `npx vitest run` checks that every file has the same keys, variables and tags as `en.json`, and `cargo test` that the core lists every file.

To add a language: copy `en.json` to `<code>.json`, translate it (including `language.name` and the date formats in `core`) and add a line to `LOCALES` in `src-tauri/src/i18n.rs`. Add the macOS permission translations in `src-tauri/locales/macos/<code>.lproj/InfoPlist.strings` and register the file in `bundle.macOS.files` and the language in `CFBundleLocalizations`.

## Conventions

- Code, comments, documentation and commits in English (D47). What the user sees goes through the translation files (see above). `README.md` is in English, with a Spanish version in `README.es.md` and a Catalan one in `README.ca.md` (D68).
- Atomic commits with a prefix (`feat`, `fix`, `docs`, `test`, `ci`…) and the scope in parentheses: `fix(echo): …`.
- If you add a command or an event, add it to `src/api.ts`, `src/types.ts` and the mock core as well. A command also goes into `COMMANDS` in `src-tauri/build.rs` and, as `allow-<name-with-dashes>`, into the capability of each window that calls it (`src-tauri/capabilities/default.json` for the main window, `panel.json` for the detection panel); `cargo test` checks both.
- Every batch of changes bumps the version and gets its own section in `CHANGELOG.md`, even if it is not released (D27). See [releasing.md](releasing.md#versions-during-development).
- New decisions go to [decisions.md](decisions.md); if one changes, it is marked as superseded and the new one is added.
- `CLAUDE.md` has the context for working with Claude Code, and the repeated workflows are skills (see below).

## Claude Code skills

The workflows we repeat are Claude Code skills in `.claude/skills/` (D53), one folder per skill with its `SKILL.md`. Each one lists the steps and calls the existing scripts, so any session, on any computer, does them the same way without prior context. Claude picks a skill by its description; you can also run it with `/<name>`, for example `/release`.

| Skill | When | What it does |
|---|---|---|
| `checks` | Before committing, opening or merging a PR | `tsc`, Vitest, `npm run build` and `cargo test` with no warnings, plus the real-model tests when the audio pipeline or an engine changes (D22) |
| `docs-update` | When finishing a change | Decisions, research, roadmap, CHANGELOG, the three READMEs, screenshots, and new commands and events in the mock core |
| `feature-branch` | To start a feature or open its PR | One branch and worktree per feature, a PR to `main` with a proposed CHANGELOG entry and a test plan; the version is set on merge (D56) |
| `version-batch` | After merging into `main` | New CHANGELOG section, `npm run version:set`, rebuild the `.app`, commit, push and announce the version (D27) |
| `release` | To publish a version on GitHub | Push the tag `vX.Y.Z`: GitHub Actions builds every system and creates a draft; notes for every version since the last published release; published as the latest release once the files are tested (D75, D79) |
| `plan-task` | To turn an idea or a roadmap item into a backlog task | Study the code, settle the decisions with the maintainer and write a GitHub issue with a complete plan; once someone who did not write it has read it, label it `ready` (D77, D88). The Draft plan workflow runs it on an issue labelled `accepted` (D90) |
| `implement-task` | To take a backlog task | Claim it (label `in progress`, signed comment), check the plan against the code and the open pull requests, implement it word for word on a branch, test it (committed tests, a mutation that makes them fail) and open a pull request with every section of the template; for any agent (D77, D81, D88) |
| `review-pr` | Before merging a pull request | `pr-check`, the plan step by step, the code and its edge cases, the tests with a mutation, a dry merge with the other open pull requests, a report by severity, the fixes, and a rule for each problem so it does not happen again (D81) |

When a workflow changes, update its skill in the same commit as the script or the convention.

## Documentation

Every document, grouped by who it is for, is listed in [docs/README.md](README.md).
