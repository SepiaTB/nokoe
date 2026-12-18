---
name: release
description: Publish an existing version of the app as a GitHub release (D75, D79) - push the tag vX.Y.Z, the Release workflow builds macOS, Windows and Linux and creates a draft, the notes cover every version since the last published release, and once the user has tested the files it is published as the latest release. Use when the user asks to release, publish or distribute a version, make installers for others, or "saca una release".
argument-hint: "[X.Y.Z]"
---

# Release a version on GitHub

Releasing is not bumping the version: it publishes a version that already exists on `main` (made with the `version-batch` skill) once it is worth distributing. Pushing the tag is that decision; the draft separates "it builds and passes the tests" from "we consider it good" (D23, D75). Background: `docs/releasing.md`.

## 1. Check the starting point

- The version to release is the current one: `node -p "require('./package.json').version"`. It must have its CHANGELOG section: `node scripts/version.mjs check X.Y.Z`. If the work is not versioned yet, run `version-batch` first.
- `main` is pushed and in sync (`git fetch origin && git status -sb`), and the tag does not exist yet: `git ls-remote --tags origin vX.Y.Z` prints nothing.
- Last published release: `gh release list --exclude-drafts --limit 1`.

## 2. Push the tag

On the version's commit on `main` (usually its `chore(release): X.Y.Z` commit, or `main` itself if nothing came after):

```bash
git tag vX.Y.Z <commit>
git push origin vX.Y.Z
```

The Release workflow starts by itself: it checks that the tag is on `main` and matches the version and the CHANGELOG, runs the tests, builds macOS, Windows and Linux without the Rust cache, and creates a **draft** release `vX.Y.Z` with every installer and the version's CHANGELOG section. It takes a while: follow it in the background with `gh run watch <id> --exit-status` (`gh run list --workflow release.yml --limit 1` gives the id).

If it fails, read the failing job's log (`gh run view <id> --log-failed`). To start again after a fix: delete the draft if one was made (ask first), delete the tag (`git push --delete origin vX.Y.Z && git tag -d vX.Y.Z`), fix it with its own version bump (`version-batch`), and tag the new version.

**Fallback, only if GitHub has no macOS runner for a long time:** `npm run release -- X.Y.Z` builds the Mac files locally and uploads the draft (`--dry-run` first). Say so to the user: a local build carries the project's folder path in the binary (S24).

## 3. Notes for every version since the last published release

The draft's notes only have the `X.Y.Z` section, but someone updating from the last published release needs every version in between. Rebuild them:

```bash
bash .claude/skills/release/release-notes.sh X.Y.Z > /tmp/notes-all.md
```

`release-notes.sh` reads the last published release from GitHub (or takes it as a second argument), combines the CHANGELOG sections with `node scripts/version.mjs notes`, newest first, and starts with a line listing the versions it includes. With only one version it prints that section unchanged. Release notes are in English (D47). For a first release there is no previous one: write a short introduction instead of every section since 0.1.0.

Read the file, then replace the draft's notes with it:

```bash
gh release edit vX.Y.Z --notes-file /tmp/notes-all.md
```

## 4. The user tests the files

Tell the user, in their language:

- the draft's link: `gh release view vX.Y.Z --json url -q .url` (drafts are visible only to people with write access);
- how to get the files: `gh release download vX.Y.Z --pattern '*.dmg' --dir <folder>`, or from the draft's page;
- that they should install it and go through `docs/manual-testing.md`. The app is not signed by Apple, so macOS asks for "Open Anyway" the first time; Windows SmartScreen warns too.

Then wait. **Do not publish until the user says the files work.**

## 5. Publish it

With the user's explicit go-ahead:

```bash
gh release edit vX.Y.Z --draft=false --latest
```

It is a regular release, marked as the latest (D79): GitHub's "latest" link and the in-app updates skip prereleases. The notes say how early the app is. Give the user the release link. The landing page's download button reads the latest release: it offers the visitor's system, and its menu lists every file the release has.

If the files do not work: ask before deleting the draft (`gh release delete vX.Y.Z --yes`) and the tag, fix the problem with its own version bump (`version-batch`), and start this skill again with the new version.
