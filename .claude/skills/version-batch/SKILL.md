---
name: version-batch
description: Close a batch of changes on main with a new version (D27, D56) - CHANGELOG section, `npm run version:set`, rebuild the .app, commit, push and tell the user the version. Use after merging a PR into main, or when the user asks to bump the version, close the batch, rebuild the app or "sube la versión". Not on a feature branch - there, the version waits for the merge.
argument-hint: "[X.Y.Z]"
---

# Close a batch with a new version

Every batch of changes bumps the version, even if it is not released (D27), so the version at the bottom of the app window tells the user which build they have open. With parallel branches (D56), the version and its CHANGELOG section are set only when merging into `main`. Background: `docs/releasing.md` ("Versions during development").

## 1. Make sure you are on main

- `git rev-parse --abbrev-ref HEAD`. On a feature branch, **stop**: do not touch the version files or `CHANGELOG.md`. Write the proposed CHANGELOG entry in the PR description instead (see the `feature-branch` skill), and run this skill after the merge.
- Start from the latest `main`: `git fetch origin`, then `git switch main && git pull --ff-only`. If `main` is checked out in another worktree (`git worktree list`), either work there or use `git switch --detach origin/main` here and push with `git push origin HEAD:main` at the end.
- If more than one PR was merged since the last checks ran, run the `checks` skill first.

## 2. Pick the version

- Current version: `node scripts/version.mjs`.
- What changed since the last bump: `git log --oneline "$(git log -1 --format=%H --grep='^chore(release):')"..HEAD`, plus the merged PRs' descriptions (`gh pr list --state merged --limit 5`), which carry a proposed CHANGELOG entry.
- New features or visible changes → bump the second number (0.10.1 → 0.11.0). Fixes only, or any other change to the built app (logs, refactors) → bump the third (0.10.1 → 0.10.2).
- Changes that do not touch the app at all (docs, skills, CI workflows) do not need a version: they go out with the next batch. Skip this skill for them.
- If the user gave a version (for example as this skill's argument), use it, but say so if it does not follow this rule.

## 3. Write the CHANGELOG section

Add it at the top of `CHANGELOG.md`, above the previous version, in English ([Keep a Changelog](https://keepachangelog.com/en/1.1.0/)):

```markdown
## [X.Y.Z] - YYYY-MM-DD

### Added

- What someone using the app can now do, in one sentence.

### Changed

### Fixed

### Removed
```

- Keep only the groups that have entries. Date: `date +%F`.
- Write for people who use the app, not for developers. Mention the decision (`D51`) when there is one.
- Quote UI labels in English, as in `src/i18n/locales/en.json` (D57). Versions before the UI was translated quote the Spanish label in parentheses.

## 4. Set the version

```bash
npm run version:set -- X.Y.Z
```

It changes `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json` and the badge in the three READMEs. Then `node scripts/version.mjs check X.Y.Z` must say the version is correct in every file and in the CHANGELOG.

## 5. Rebuild the app

```bash
CI=true npm run tauri build -- --bundles app
```

- It takes several minutes (much longer in a fresh worktree, which has its own `target/`): run it in the background. It needs `cmake` (D40).
- The app ends up in `src-tauri/target/release/bundle/macos/Nokoe.app`.
- If it fails, fix it before committing: `main` must always build (D56).

## 6. Commit and push

```bash
git add CHANGELOG.md package.json package-lock.json src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/tauri.conf.json README.md README.es.md README.ca.md
git commit
git push origin main
```

Commit message in English, Conventional Commits, with a body that says why, for example:

```
chore(release): 0.11.0

Version bump after merging the AI connectors (D51), as D56 sets the
version on merge.
```

## 7. Tell the user

In the user's language: the new version, the path of the built `.app`, and that rebuilding does not change an app that is already open. They have to quit it from the menu bar icon with Quit ("Salir") and open it again; the version at the bottom of the window confirms which build is running.

Publishing the version on GitHub is a separate step, the `release` skill: pushing the tag `vX.Y.Z` builds every system and creates a draft (D75). Not every version is released.
