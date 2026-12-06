---
name: feature-branch
description: Work on a feature in its own branch and worktree with a PR to main (D56) - start the branch from the latest main, keep the version and CHANGELOG out of it, open the PR with `gh pr create` (English body, proposed CHANGELOG entry, test plan), and after the merge set the version on main. Use when starting a roadmap track or any feature or fix that can run in parallel, when opening a PR, or when the user says a PR was merged.
---

# Feature branch and PR

Each feature goes in its own branch and worktree, usually one Claude session per track, with its own PR on GitHub. The version is set when merging, so `main` always builds and each version says what it contains (D56). The repository is `SepiaTB/nokoe` and its main branch is `main`.

## 1. Start the branch

- Read the item in `docs/roadmap.md` and the decisions it cites. Look at open PRs (`gh pr list`) for work that touches the same files.
- Branch name: a short kebab-case name for the item (`rename`, `updater`, `fix-echo-threshold`).
- From the latest `main`:
  - in a Claude desktop session, which already runs in its own worktree: `git fetch origin && git switch -c <branch> origin/main`;
  - otherwise, a worktree outside the repository: `git fetch origin && git worktree add ../nokoe-<branch> -b <branch> origin/main`.
- A new worktree has no `node_modules` or `target/`: run `npm install`, and expect the first Rust build to take several minutes.

## 2. While working

- Stay within the track's files. Touching a file another open track owns means a merge conflict; if it cannot be avoided, keep the change small and additive.
- **Do not** bump the version or edit `CHANGELOG.md` on the branch (`version-batch` does that on `main`).
- Atomic commits in English, Conventional Commits (`type(scope): summary`, with `feat`, `fix`, `docs`, `chore`, `refactor`, `test`), and a body that explains why.
- Update the docs as you go (`docs-update` skill), including the item's status in the roadmap.
- Run the `checks` skill before opening the PR.
- If `main` moves and the branch needs it: `git fetch origin && git merge origin/main`. Do not rebase or force-push a branch that already has a PR under review.

## 3. Open the PR

```bash
git push -u origin <branch>
gh pr create --base main --title "<what it does, with its decision number>" --body-file <file>
```

The body, in English:

```markdown
## Summary

What changes and why, with the decision numbers (D51).

### Deliberately unchanged

What a reviewer might expect but is left for later, and why. (Optional.)

## Proposed CHANGELOG entry

Suggested bump: minor (new feature) / patch (fixes only).

### Added

- One line per change, for people who use the app.

## Test plan

- [x] `cargo test`: N passed, no warnings
- [x] `npx tsc --noEmit`, `npm test` (N passed), `npm run build`
- [ ] Whatever still needs a manual or real-audio test
- [ ] On merge: set the version and CHANGELOG section (D56)
```

Give the user the PR link. **Do not merge it**: the user reviews it.

## 4. After the merge

Only when the user merges it, or tells you to, after a review (the `review-pr` skill). Merge the latest `main` into the branch first and let CI pass; with several open pull requests, merge in the order that keeps conflicts small. `gh pr merge <number> --merge` keeps the branch's commits under a merge commit; `--squash` makes one commit of work-in-progress ones (D74).

1. Do what the description lists under "On merge": the roadmap line (remove it or mark it done), the status columns in `docs/research/`, a decision without a reserved number.
2. Run the `version-batch` skill on `main`, taking the CHANGELOG entry from the PR, in the same commit as step 1.
3. Delete the branch if the user wants (`git push origin --delete <branch>`), and remove its worktree when nothing else is using it: `git worktree remove ../nokoe-<branch>` (in the Claude desktop app, archiving the session does it).
