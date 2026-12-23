# Nokoe: context for AI coding agents

These are the rules for any agent working on this repository: Claude Code (through `CLAUDE.md`, which imports this file), Codex, Antigravity or another. People follow the same rules, described for them in [CONTRIBUTING.md](CONTRIBUTING.md).

- **What it is:** a Tauri v2 menu-bar app that transcribes the microphone and the system audio locally and writes notes with AI. See `README.md`; every document is listed in `docs/README.md`; the code in `docs/architecture.md`; commands, structure and conventions in `docs/development.md`; building in `docs/building.md` (one guide per OS) and releasing in `docs/releasing.md`.
- **Language** (D47, D48): everything that lives in the repository is in English, with straight quotes and apostrophes (`'`, `"`), never typographic ones: code, comments, logs, docs, commit messages, CHANGELOG and release notes. `README.md` is English, with `README.es.md` in Spanish and `README.ca.md` in Catalan (D68); the landing page too (`landing/`, `landing/es/`, `landing/ca/`). Talk to the person you work with in their language.
  - The strings the user sees live in `src/i18n/locales/<lang>.json` (English, Spanish and Catalan, D57): `t("key")` in the window, `tr!("key")` in the core. Every new string goes into every file. A name from the system's own interface (Command Prompt, System Settings) is the one that system shows in that language, not a translation of another language's. The AI prompts are in English (D62); the export format and the transcript labels sent to the AI (`titulo`, "Yo", "Otros", "Persona N") are still Spanish, a follow-up in the roadmap. The macOS permission prompts are in `src-tauri/Info.plist` (English) and `src-tauri/locales/macos/<lang>.lproj/InfoPlist.strings`.
- **Before proposing architecture changes**, read `docs/decisions.md`. When a decision changes, mark it as replaced and add the new one; never delete it.
- **Workflows** (D53) are written as Claude Code skills in `.claude/skills/<name>/SKILL.md`. Any agent can follow them as plain instructions: `checks`, `docs-update`, `feature-branch`, `version-batch`, `release`, `plan-task` and `implement-task`.

## The backlog (D77, D88)

The work to do is in GitHub issues labelled `task`. Their labels say where each one is: `ready` (a complete plan, free to take), `in progress` (someone took it), `needs plan` (being planned, or an implementer stopped on it until the plan is updated) and `needs decision`. Implement a `ready` one with `.claude/skills/implement-task/SKILL.md`, which starts by claiming it and checking that the plan still matches the code. Writing a plan is `.claude/skills/plan-task/SKILL.md`. `gh issue list --label ready` lists the free ones; `gh issue view <number>` shows one; `npm run pr-check -- --issue <n> <n>…` checks plans against `main` and against each other.

- **Sign what you write on GitHub** ("Codex (gpt-5.5): taking this."): agents often use the maintainer's account, so an unsigned comment reads as the maintainer's.
- **Handing out several tasks at once** (to agents working in parallel): tasks that both raise the settings version, change the same shared type (`Settings`, `AppInfo`, `MeetingDetail`) or change the same function go to one agent, in order, each building on the previous one's branch. Tasks that only add to the same files (a command at the end of `commands.rs`, locale keys, a row in a table) can go to different agents: those conflicts are solved when merging, by keeping both sides. `pr-check --issue` shows both kinds.
- **Drafts from accepted issues** (D89, D90): issues from other people get `triage` until the maintainer decides. When the maintainer labels one `accepted`, a workflow has Claude draft its plan with `plan-task` (its "Automated run" section), as a new task labelled `needs decision` or `needs plan`. Treat it like any other plan that is not `ready`: it still needs the maintainer and a review.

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
- No paid code signing (D76).

## Architecture

- The UI and the core talk through commands (`src-tauri/src/commands.rs` ↔ `src/api.ts`) and events (`events.rs` ↔ `EVENTS`). Types are duplicated in `src/types.ts` and must match the Rust ones (serde camelCase). A new command is also listed in `COMMANDS` in `src-tauri/build.rs` and granted as `allow-<name-with-dashes>` in the capability of each window that calls it (`src-tauri/capabilities/`, S22); otherwise Tauri refuses it.
- The transcription engine sits behind the `SpeechEngine` trait.
- Microphone and system audio are processed as separate channels and two WAV files are always saved to disk.
- Session events go through the `EventSink` trait, so the session can be tested without Tauri.
- Every `unsafe` block has a `// SAFETY:` comment, in tests too. It names only the API's preconditions and why they hold, never call-site habits the code does not enforce ("called once, on the detection thread").

## How to check changes

- `cd src-tauri && cargo test`: must pass with no warnings.
- `npm test` (component tests with Vitest), `npx tsc --noEmit` and `npm run build`.
- If `.github/` changes: `node --test ".github/scripts/*.test.mjs"` (the issue workflows' scripts and the rules every workflow follows, D89).
- If the audio pipeline or an engine changes: `cd src-tauri && cargo test --test real_model -- --ignored` (needs the models downloaded). Run it in debug, not `--release`: the release profile uses `panic = "abort"`.
- Test strategy: D22. Component tests use the fake core in `src/test/core.ts`, not `mockCore.ts`, and take values of shared types (`Settings`, `AppInfo`, `MeetingDetail`) from `src/test/fixtures.ts` (add the value there if it is missing).
- UI: `npm run dev` opens the app with the simulated core (`src/dev/mockCore.ts`). When you add a command or an event, add it there too.
- Real pipeline without UI: `cargo run --release --example transcribe_wav -- file.wav`. Test audio can be generated with `say -v "Eddy (Español (España))" -o x.aiff "…"` and `afconvert`.
- An agent cannot try real audio, the system's permissions or a real call: say what has to be tried by hand, in the pull request's test plan.
- A Rust test never changes the core's language: other tests read its texts in English and run in parallel. Do not call `i18n::set_language` with anything but `"en"`, and test code that sets it (`AppState::new`) through a smaller function or with a settings file holding `"appLanguage": "en"`.

## Commits and pull requests

- English, Conventional Commits: `type(scope): summary` (`feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`), with a body that explains why. `feat` for anything the user sees change, `fix` only for a bug: the version bump follows from it. Old commits stay as they are.
- One change per pull request, from a branch (D74). The body follows `.github/PULL_REQUEST_TEMPLATE.md`, every section, with "Closes #N" for a backlog task. Implementing a task: `.claude/skills/implement-task/SKILL.md`; reviewing one: `.claude/skills/review-pr/SKILL.md` (D81).
- **What the maintainer sets when merging, never a pull request** (D27, D56, D81): the version, `CHANGELOG.md`, the status lines of `docs/roadmap.md` and the status columns of the review tables in `docs/research/`. Propose them in the description, under "Proposed CHANGELOG entry" and "On merge".
- **A new decision uses the number reserved for its issue** in `docs/decisions.md` (a stub "reserved for #N"), never the next free one: pull requests run in parallel (D81).
- Before opening a pull request: `npm run pr-check` (typographic quotes, forbidden files, decision numbers) and the checks.

## Code references

Meetily and Handy (MIT). To look at them, clone them into a temporary folder, never inside this repository. If code is copied, keep the MIT attribution.

## Document as you go

- New decisions go to `docs/decisions.md`.
- Research findings, to `docs/research/`.
- Phase status, to `docs/roadmap.md`.
- User-visible changes, to the proposed CHANGELOG entry (in a pull request) or the new version's section (the maintainer, on `main`).
- If the UI changes, regenerate the README screenshots with `node scripts/screenshots.mjs` (with `npm run dev` running). If what the app does changes, update the three READMEs (`README.md`, `README.es.md`, `README.ca.md`) and the landing pages.

## Privacy

Nothing from anyone's real recordings, meetings or tests goes into the repository, commits, issues or pull requests: no real names, quotes, titles or topics of what was imported, counts about real meetings or hardware details. Examples are invented (D68).

**Never commit** `archivo/` (conversation exports), models or recordings.
