---
name: release
description: Publish an existing version of the app as a GitHub release (D24, D42) - `npm run release` uploads a draft with the .dmg and the zipped .app, the notes cover every version since the last published release, and once the user has tested the .dmg it is published as a prerelease. Use when the user asks to release, publish or distribute a version, make a .dmg for others, or "saca una release".
argument-hint: "[X.Y.Z]"
---

# Release a version on GitHub

Releasing is not bumping the version: it uploads a version that already exists on `main` (made with the `version-batch` skill) once it is worth distributing. The draft separates "it builds and passes the tests" from "we consider it good" (D23). Background: `docs/releasing.md`.

## 1. Check the starting point

- The version to release is the current one: `node -p "require('./package.json').version"`. It must have its CHANGELOG section: `node scripts/version.mjs check X.Y.Z`. If the work is not versioned yet, run `version-batch` first.
- `scripts/release.mjs` requires: a Mac with Apple Silicon, `gh` logged in, a clean working tree, the branch `main` itself (not a detached HEAD) in sync with `origin/main`, and no tag or release `vX.Y.Z` yet. If `main` is checked out in another worktree (`git worktree list`), run the release from that checkout.
- Last published release: `gh release list --exclude-drafts --limit 1`.

## 2. Dry run, if unsure

When anything is in doubt (first release from this computer, the scripts changed, uncommitted changes), try it first. It does everything except upload, and failing checks only warn:

```bash
npm run release -- X.Y.Z --dry-run
```

## 3. Upload the draft

```bash
npm run release -- X.Y.Z
```

It checks the version and the repository, runs the UI and core tests, builds the `.app` and the `.dmg`, and creates a **draft** release `vX.Y.Z` with `meeting-notes_X.Y.Z_aarch64.dmg` and `meeting-notes_X.Y.Z_aarch64.app.zip`. The files also stay in `src-tauri/target/release/bundle/publicar/`. It takes several minutes: run it in the background.

## 4. Notes for every version since the last published release

The script's notes only have the `X.Y.Z` section, but someone updating from the last published release needs every version in between. Rebuild them:

```bash
bash .claude/skills/release/release-notes.sh X.Y.Z > src-tauri/target/release/bundle/publicar/notes-all.md
```

`release-notes.sh` reads the last published release from GitHub (or takes it as a second argument), combines the CHANGELOG sections with `node scripts/version.mjs notes`, newest first, and starts with a line listing the versions it includes. With only one version it prints that section unchanged. Release notes are in English (D47).

Read the file, then replace the draft's notes with it:

```bash
gh release edit vX.Y.Z --notes-file src-tauri/target/release/bundle/publicar/notes-all.md
```

## 5. The user tests the .dmg

Tell the user, in their language:

- the draft's link: `gh release view vX.Y.Z --json url -q .url` (drafts are visible only to people with write access);
- the local `.dmg`: `src-tauri/target/release/bundle/publicar/meeting-notes_X.Y.Z_aarch64.dmg`;
- that they should install it and go through `docs/manual-testing.md`. The app is signed ad hoc, so macOS asks for "Open Anyway" the first time.

Then wait. **Do not publish until the user says the `.dmg` works.**

## 6. Publish it

With the user's explicit go-ahead:

```bash
gh release edit vX.Y.Z --draft=false --prerelease
```

Publishing creates the `vX.Y.Z` tag on the commit that was built. It stays a prerelease while the app is experimental (D42). Give the user the release link.

If the `.dmg` does not work: ask before deleting the draft (`gh release delete vX.Y.Z --yes`), fix the problem with its own version bump (`version-batch`), and start this skill again with the new version.
