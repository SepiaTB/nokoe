# Nokoe: context for Claude

@AGENTS.md

## Claude Code only

- **The workflows are skills** (D53) in `.claude/skills/`. Use them instead of doing those steps from memory.
- **Working with the maintainer on `main`**, every batch of changes bumps the version, even if it is not released (D27): features or visible changes → 0.X.0; fixes only → 0.x.Y. For each batch: a new section in `CHANGELOG.md`, `npm run version:set -- X.Y.Z`, rebuild the app (`CI=true npm run tauri build -- --bundles app`), commit, and **tell the user the new version** so they know whether they have the right build open (the `version-batch` skill).
- If the user has the app open, rebuilding does not change it: they have to quit with "Salir" (Quit) and open it again.
- **Features in parallel** (D56): each one in its own branch and worktree, with its PR. The version and the CHANGELOG section are set when merging into `main`, not on the branch, so they do not clash.
- A release is a tag `vX.Y.Z`: GitHub Actions builds every system and creates a draft (D75, the `release` skill).
