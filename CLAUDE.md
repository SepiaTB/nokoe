# meeting-notes: context for Claude

- **Language** (D47, D48): everything that lives in the repository is in English: code, comments, logs, docs, commit messages, CHANGELOG and release notes. `README.md` is English, with `README.es.md` in Spanish and `README.ca.md` in Catalan (D68); the landing page too (`landing/`, `landing/es/`, `landing/ca/`). Talk to the user in whatever language they use (usually Spanish).
  - The strings the user sees live in `src/i18n/locales/<lang>.json` (English, Spanish and Catalan, D57): `t("key")` in the window, `tr!("key")` in the core. Every new string goes into every file. The AI prompts are in English (D62); the export format and the transcript labels sent to the AI (`titulo`, "Yo", "Otros", "Persona N") are still Spanish, a follow-up in the roadmap.
- **What it is:** a Tauri v2 menu-bar app that transcribes the microphone and the system audio locally and writes notes with AI. See `README.md`; every document is listed in `docs/README.md`; the code in `docs/architecture.md`; commands, structure and conventions in `docs/development.md`; building in `docs/building.md` (one guide per OS) and releasing in `docs/releasing.md`.
- **Before proposing architecture changes**, read `docs/decisions.md`. When a decision changes, mark it as superseded and add the new one; never delete it.
- **Workflows are skills** (D53) in `.claude/skills/`: `checks`, `docs-update`, `feature-branch`, `version-batch` and `release`. Use them instead of doing those steps from memory; the sections below are the short version.

## Settled decisions

- The core is native Rust, no Python.
- Capture uses `cpal` 0.18: the microphone, and the system audio by opening an input stream on the output device (D12). Do not use `cidre`: it needs full Xcode.
- Parakeet v3 int8 through `transcribe-rs` is the default engine and is already validated: do not propose preliminary tests.
- Whisper (Catalan and other languages) runs with whisper.cpp: with Metal on macOS and on the CPU on Windows (D40, D71); building needs `cmake`, and on Windows LLVM too (`scripts/build-windows.mjs` sets the compiler flags it needs). Voice separation stays pure Rust.
- `ort` is pinned to `=2.0.0-rc.12` because `transcribe-rs` 0.3.12 does not build with later versions (D13).
- The window is React + TypeScript (D11).
- The voices in "Otros" (others) are separated after the meeting with the pyannote models in pure Rust (D31). The CAM++ model only gives reliable embeddings with exactly 2 s windows.
- Echo is cancelled with WebRTC's AEC3 (`sonora` crate, pure Rust) using the system audio as reference (D25). `mic.wav` is saved unprocessed.
- ownscribe is ruled out as the core.

## Architecture

- The UI and the core talk through commands (`src-tauri/src/commands.rs` ↔ `src/api.ts`) and events (`events.rs` ↔ `EVENTS`). Types are duplicated in `src/types.ts` and must match the Rust ones (serde camelCase).
- The transcription engine sits behind the `SpeechEngine` trait.
- Microphone and system audio are processed as separate channels and two WAV files are always saved to disk.
- Session events go through the `EventSink` trait, so the session can be tested without Tauri.

## How to check changes

- `cd src-tauri && cargo test`: must pass with no warnings.
- `npm test` (component tests with Vitest), `npx tsc --noEmit` and `npm run build`.
- If the audio pipeline or an engine changes: `cd src-tauri && cargo test --test real_model -- --ignored` (needs the models downloaded). Run it in debug, not `--release`: the release profile uses `panic = "abort"`.
- Test strategy: D22. Component tests use the fake core in `src/test/core.ts`, not `mockCore.ts`.
- UI: `npm run dev` opens the app with the simulated core (`src/dev/mockCore.ts`). When you add a command or an event, add it there too.
- Real pipeline without UI: `cargo run --release --example transcribe_wav -- file.wav`. Test audio can be generated with `say -v "Eddy (Español (España))" -o x.aiff "…"` and `afconvert`.

## Commits

- English, Conventional Commits: `type(scope): summary` (`feat`, `fix`, `docs`, `chore`, `refactor`, `test`), with a body that explains why. Old commits stay as they are.

## Code references

Meetily and Handy (MIT). To look at them, clone them into a temporary folder, never inside this repository. If code is copied, keep the MIT attribution.

## Versions

- **Every batch of changes bumps the version, even if it is not released** (D27): features or visible changes → 0.X.0; fixes only → 0.x.Y.
- For each batch: a new section in `CHANGELOG.md`, `npm run version:set -- X.Y.Z`, rebuild the app (`CI=true npm run tauri build -- --bundles app`), commit, and **tell the user the new version** so they know whether they have the right build open.
- If the user has the app open, rebuilding does not change it: they have to quit with "Salir" (Quit) and open it again.
- **Features in parallel** (D56): each one in its own branch and worktree, with its PR. The version and the CHANGELOG section are set when merging into `main`, not on the branch, so they do not clash.

## Document as you go

- New decisions go to `docs/decisions.md`.
- Research findings, to `docs/research/`.
- Phase status, to `docs/roadmap.md`.
- User-visible changes, to the new version's section in `CHANGELOG.md`.
- If the UI changes, regenerate the README screenshots with `node scripts/screenshots.mjs` (with `npm run dev` running). If what the app does changes, update the three READMEs (`README.md`, `README.es.md`, `README.ca.md`) and the landing pages.

**Never commit** `archivo/` (conversation exports), models or recordings.
