# Contributing to Nokoe

Thanks for wanting to help. Nokoe is a menu bar app that transcribes the microphone and the computer's audio locally and writes notes with the AI you choose. These are the few things worth knowing before you open an issue or a pull request.

## What the app tries to be

- **Local first.** Audio never leaves the computer: transcription, voice separation and echo cancellation run on it. Only the text goes to the notes AI, and only if the user turns notes on. Changes that send audio somewhere are out of scope.
- **Simple to use.** It lives in the menu bar and works with any call app, with no bots and no setup. New options should earn their place.
- **Documented decisions.** Why things are the way they are is in [docs/decisions.md](docs/decisions.md), numbered (D1, D2…). Read the ones that touch your change before proposing to undo one; if a decision changes, it is marked as replaced, never deleted.

## Getting started

- How to build it on each system: [docs/building.md](docs/building.md).
- Commands, code structure, tests and conventions: [docs/development.md](docs/development.md).
- How the code fits together (modules, threads, the UI ↔ core contract): [docs/architecture.md](docs/architecture.md).
- `npm run dev` opens the window in a browser with a simulated core, which is enough for most UI work.

## How a contribution works

Anyone can contribute the same way: from a fork, with a pull request. Nobody needs to be added to the repository.

1. **Open an issue first** for anything larger than a fix, so we agree on the approach before you write the code. Small fixes and translations can go straight to a pull request. Issues labelled `good first issue` are a good place to start, and those labelled `ready` are backlog tasks with a complete plan: what to change, where, and how to test it (D77). They are written so that an AI coding agent can implement them too; [AGENTS.md](AGENTS.md) has the rules for agents. Comment on one before you start; one labelled `in progress` is already taken.
2. **Fork** the repository on GitHub (the Fork button) and clone your fork:

   ```bash
   git clone https://github.com/<you>/nokoe.git
   cd nokoe
   git remote add upstream https://github.com/SepiaTB/nokoe.git
   ```

3. **Work on a branch** of your fork, started from the latest `main`:

   ```bash
   git fetch upstream
   git switch -c fix-echo-threshold upstream/main
   ```

4. **Push it and open a pull request** against `main` of this repository, with the template filled in. `npm run pr-check` catches the usual slips first (typographic quotes, a version or CHANGELOG change), and the PR check workflow runs it again on the pull request. Leave "Allow edits by maintainers" ticked, so small fixes can be made on your branch.
5. **The tests run on GitHub.** On your first pull request a maintainer approves the run first; that is GitHub's protection for public repositories.
6. **Review.** A maintainer reads it, may ask for changes (push them to the same branch), and merges it when it is ready, or explains why it does not fit.
7. **After the merge**, the maintainer sets the version and the CHANGELOG section on `main`, from the entry you proposed.

If `main` moves while you work and your branch needs it, bring it in with `git fetch upstream && git merge upstream/main`. Once a pull request has comments, prefer adding commits over rewriting the branch, so the review can follow what changed.

**How it is merged.** By default with a merge commit, so your commits stay in the history as you wrote them. A pull request whose commits are work in progress ("wip", "fix typo") is squashed into one commit, which is still yours.

**Your email in the commits.** Every commit carries the name and email set in your git configuration, and they become public when the pull request is merged. To keep your email private, use the no-reply address GitHub gives you (Settings → Emails, "Keep my email addresses private") in `git config user.email`.

### Who maintains it

Nokoe is maintained by SepiaTB, in their spare time: answers can take a few days. The maintainer reviews and merges pull requests and decides on the larger changes, with the reasons written down in [docs/decisions.md](docs/decisions.md).

## Reporting a bug

Search the existing issues first. The quickest way is About → Report a problem… in the app: it fills in the version, the system, the setup and the end of the log, after showing them to you. Then open one with the bug template, and include:

- the app version (bottom right of the window, or About);
- your system and computer (for example macOS 15.2 on an M2, or Windows 11);
- the transcription model and the notes connector you use, if it matters;
- what you did, what you expected and what happened;
- the logs, from About → Logs: they have no meeting content, but read them before attaching.

Never attach recordings, transcripts or notes of real meetings: other people's voices and words are in them.

For a security problem, do not open an issue: see [SECURITY.md](SECURITY.md).

## What happens to an issue

An issue from anyone but the people who run the repository gets the `triage` label, and the maintainer is notified (D89). They may ask about it in a comment, then decide with a label: `accepted` means Claude (Anthropic's AI, on the maintainer's account) reads it and drafts a plan for it as a backlog task, linked from your issue, which the maintainer reviews before anyone implements it (D90); `wontfix` closes it as not planned, with an automated thank-you. Either way, `triage` comes off.

## Proposing a change

- **One change per pull request**, small enough to review.
- **Everything in the repository is in English**: code, comments, docs and commit messages. Commits follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat(scope): summary`), with a body that explains why.
- **Texts the user sees** go into every file in `src/i18n/locales/` (English, Spanish and Catalan today): `t("key")` in the window, `tr!("key")` in the core.
- **Commands and events** between the window and the core are a contract: a change goes into `src-tauri/src/commands.rs` or `events.rs`, `src/api.ts`, `src/types.ts`, the simulated core in `src/dev/mockCore.ts` and the tables in `docs/architecture.md`.
- **Tests.** Before opening the pull request, these must pass, with no warnings:

  ```bash
  npx tsc --noEmit
  npm test
  npm run build
  node --test ".github/scripts/*.test.mjs"
  cd src-tauri && cargo test
  ```

  If you touched the audio pipeline or an engine, also run `cargo test --test real_model -- --ignored` (it needs the models downloaded).
- **Docs.** Update what your change makes outdated: the READMEs (English, Spanish and Catalan), the docs, and the manual tests in [docs/manual-testing.md](docs/manual-testing.md) if there is something to try by hand.
- **No version bump** in a pull request: the version and the CHANGELOG section are set when it is merged. Write the CHANGELOG entry you propose in the pull request's description.

Code written with AI tools is welcome, as long as you have read it, tested it, and can explain it in the review. Agents such as Claude Code, Codex or Antigravity read [AGENTS.md](AGENTS.md), and the workflows in `.claude/skills/` (for example `implement-task`) are plain instructions any of them can follow.

## Translating

A new language is one file: copy `src/i18n/locales/en.json` to `src/i18n/locales/<code>.json`, translate the values (not the keys, and keep `{{placeholders}}` and tags as they are), and add a line for it in `src-tauri/src/i18n.rs`. The tests check that every file has the same keys. The built-in note templates are in the same file, so the notes come out in the new language too.

## Code of conduct

Everyone taking part is expected to follow the [code of conduct](CODE_OF_CONDUCT.md).
