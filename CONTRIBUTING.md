# Contributing to meeting-notes

Thanks for wanting to help. meeting-notes is a menu bar app that transcribes the microphone and the computer's audio locally and writes notes with the AI you choose. These are the few things worth knowing before you open an issue or a pull request.

## What the app tries to be

- **Local first.** Audio never leaves the computer: transcription, voice separation and echo cancellation run on it. Only the text goes to the notes AI, and only if the user turns notes on. Changes that send audio somewhere are out of scope.
- **Simple to use.** It lives in the menu bar and works with any call app, with no bots and no setup. New options should earn their place.
- **Documented decisions.** Why things are the way they are is in [docs/decisions.md](docs/decisions.md), numbered (D1, D2…). Read the ones that touch your change before proposing to undo one; if a decision changes, it is marked as replaced, never deleted.

## Getting started

- How to build it on each system: [docs/building.md](docs/building.md).
- Commands, code structure, tests and conventions: [docs/development.md](docs/development.md).
- How the code fits together (modules, threads, the UI ↔ core contract): [docs/architecture.md](docs/architecture.md).
- `npm run dev` opens the window in a browser with a simulated core, which is enough for most UI work.

## Reporting a bug

Search the existing issues first. Then open one with the bug template, and include:

- the app version (bottom right of the window, or About);
- your system and computer (for example macOS 15.2 on an M2, or Windows 11);
- the transcription model and the notes connector you use, if it matters;
- what you did, what you expected and what happened;
- the logs, from About → Logs: they have no meeting content, but read them before attaching.

Never attach recordings, transcripts or notes of real meetings: other people's voices and words are in them.

For a security problem, do not open an issue: see [SECURITY.md](SECURITY.md).

## Proposing a change

- **One change per pull request**, small enough to review. For anything larger than a fix, open an issue first so we can agree on the approach.
- **Everything in the repository is in English**: code, comments, docs and commit messages. Commits follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat(scope): summary`), with a body that explains why.
- **Texts the user sees** go into every file in `src/i18n/locales/` (English, Spanish and Catalan today): `t("key")` in the window, `tr!("key")` in the core.
- **Commands and events** between the window and the core are a contract: a change goes into `src-tauri/src/commands.rs` or `events.rs`, `src/api.ts`, `src/types.ts`, the simulated core in `src/dev/mockCore.ts` and the tables in `docs/architecture.md`.
- **Tests.** Before opening the pull request, these must pass, with no warnings:

  ```bash
  npx tsc --noEmit
  npm test
  npm run build
  cd src-tauri && cargo test
  ```

  If you touched the audio pipeline or an engine, also run `cargo test --test real_model -- --ignored` (it needs the models downloaded).
- **Docs.** Update what your change makes outdated: the READMEs (English, Spanish and Catalan), the docs, and the manual tests in [docs/manual-testing.md](docs/manual-testing.md) if there is something to try by hand.
- **No version bump** in a pull request: the version and the CHANGELOG section are set when it is merged. Write the CHANGELOG entry you propose in the pull request's description.

Code written with AI tools is welcome, as long as you have read it, tested it, and can explain it in the review.

## Translating

A new language is one file: copy `src/i18n/locales/en.json` to `src/i18n/locales/<code>.json`, translate the values (not the keys, and keep `{{placeholders}}` and tags as they are), and add a line for it in `src-tauri/src/i18n.rs`. The tests check that every file has the same keys. The built-in note templates are in the same file, so the notes come out in the new language too.

## Code of conduct

Everyone taking part is expected to follow the [code of conduct](CODE_OF_CONDUCT.md).
