---
name: checks
description: Run the project's checks the way CI and the release script do - TypeScript types, Vitest component tests, the UI build and `cargo test` with no warnings, plus the real-model tests when the audio pipeline or an engine changed. Use before committing a batch, before opening or merging a PR, after merging into main, or when the user asks to run the tests or "pasa los tests".
---

# Run the checks

Everything must pass before a commit is pushed to `main` or a PR is opened. The test strategy is D22 in `docs/decisions.md`; the commands are in `docs/development.md`. Run them from the repository root, in this order. The core build takes minutes the first time in a worktree (it has its own `target/`): run it in the background.

## 1. UI

```bash
npx tsc --noEmit
npm test
npm run build
```

- `npm test` runs `vitest run` (component tests with the fake core in `src/test/core.ts`).
- `npm run build` also writes `dist/`, which the core embeds: run it before `cargo test`.
- In a new worktree, run `npm install` first.

## 2. Core

```bash
cd src-tauri
mkdir -p target && cargo test > target/cargo-test.log 2>&1; echo "exit $?"
grep -E '^(warning|error|test result)' target/cargo-test.log
```

- It must exit 0 **with no warnings**: every line printed is `test result: ok`, and none starts with `warning`. CI uses `RUSTFLAGS=-D warnings`; do not set it locally, because it rebuilds every dependency. Cargo replays warnings from cached builds, so the log is complete.
- It includes the recording pipeline integration test with synthetic audio (`session.rs`).

## 3. Real models, when the audio pipeline or an engine changed

If the change touches `src-tauri/src/audio/`, `src-tauri/src/transcription/`, `session.rs` or an engine (Parakeet, Whisper):

```bash
cd src-tauri && cargo test --test real_model -- --ignored
```

If it touches voice separation (`src-tauri/src/diarization/`):

```bash
cd src-tauri && cargo test --test voice_separation -- --ignored
```

- Run them in **debug**, never with `--release`: the release profile has `panic = "abort"`.
- They need the models downloaded from the app, in `~/Library/Application Support/app.nokoe/models/`. If they are missing, say so; do not skip the test silently.
- The run must end with exit code 0. Since 0.25.0 (#5) the engines are freed before the process exits; an abort at exit after the tests passed (whisper.cpp's Metal backend, macOS 15 or later) is a regression to report.

## 4. Other parts, only if they changed

- Before a pull request: `npm run pr-check` (on the branch) or `npm run pr-check -- --pr <n>`: typographic quotes, the version, the CHANGELOG, roadmap edits, decision numbers and the description's sections (D81).

- `landing/`: `npm run landing:build`.
- A script in `scripts/`: run it (most have a dry or read-only mode, such as `npm run release -- X.Y.Z --dry-run` or `node scripts/version.mjs`).
- `.github/` (workflows, their scripts): `node --test ".github/scripts/*.test.mjs"`. It runs Node's own test runner over the issue workflows' scripts and checks every workflow's rules (plain YAML that the checks can read, triggers, actions pinned by commit, permissions, checkouts, no untrusted values in `run:`, D89).

## 5. Report

Tell the user, per suite, how many tests passed and failed and whether there were warnings, with the output of any failure. If a test fails only sometimes, run it again and say it is flaky instead of hiding it. Never call the checks green if one was skipped: say which one and why.
