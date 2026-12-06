---
name: implement-task
description: Implement a backlog task from its plan (D77) - read the GitHub issue, check that the plan still matches the code, implement it step by step on a branch, run the checks and open a pull request that closes the issue. For any agent, including smaller models, Codex or Antigravity. Use when the user says "implementa la tarea #N", "coge una tarea del backlog", or points to an issue labelled ready.
argument-hint: "[issue number]"
---

# Implement a backlog task

The plan in the issue was written so that implementing it needs no new decisions (D77). Follow it; when reality does not match it, stop and say so instead of improvising.

## 1. Pick the task

- `gh issue list --label ready` lists the tasks with a plan. Take the one the user names, or ask.
- `gh issue view <N> --comments`: the plan and anything said since. A task someone already took (assigned, or a comment saying so, or an open pull request that mentions it) is not free.
- Say you take it with a comment on the issue, if you can comment there.

## 2. Check the plan against the code

Before writing anything:

- Compare "Planned against" with the current code: `git log --oneline <commit>..origin/main -- <files in the plan>`.
- Open every file and function the plan names, and check they still exist and do what the plan says.
- If something no longer matches (a function moved, a decision changed, a step is impossible), **stop**: comment on the issue with what does not match, tell the user, and do not guess. The plan gets updated first (the `plan-task` skill).

## 3. Implement

- A branch from the latest `main` (the `feature-branch` skill; from a fork if you have no write access, as in `CONTRIBUTING.md`).
- The steps in order. Do only what the plan says; anything else that comes up goes in the pull request description as a note, not in the code.
- The conventions in `AGENTS.md`: English, the three locale files, the commands and events contract, commits with a body that says why.
- No version bump and no `CHANGELOG.md` edit (D56).

## 4. Check

- Run what "Tests and checks" says, and the `checks` skill: `npx tsc --noEmit`, `npm test`, `npm run build`, `cd src-tauri && cargo test` with no warnings.
- Report honestly: every suite's result, and what you could not run or try (real audio, permissions, another system).

## 5. Open the pull request

- The body follows `.github/PULL_REQUEST_TEMPLATE.md`, starting with "Closes #<N>", with the proposed CHANGELOG entry and a test plan that marks what is still to try by hand.
- Give the user the link. Do not merge it: the maintainer reviews it. Tasks of size L, or anything in the AI connectors, paths, workflows or the audio pipeline, deserve a careful review by a strong model or the maintainer.
