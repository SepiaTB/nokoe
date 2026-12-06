---
name: plan-task
description: Turn an idea or a roadmap item into a backlog task with a complete plan (D77) - study the code, agree the decisions with the maintainer, and write a GitHub issue that someone else, or a smaller model or another AI (Codex, Antigravity), can implement without deciding anything new. Use when the user asks to plan a feature, "prepara la tarea", "déjalo en el backlog", "planifica X", or wants work written down for later or for others.
argument-hint: "[idea, roadmap item or issue number]"
---

# Plan a backlog task

A task in the backlog is a GitHub issue labelled `task` with a plan in it (D77). The plan is written by a strong model with the maintainer; the implementation can then be done by anyone with time and tokens, including a smaller model, Codex or Antigravity, with the `implement-task` skill. So the plan must leave nothing to decide.

## 1. Understand the request

- Read the roadmap item or the idea, and what the user said about it. If it is an existing issue: `gh issue view <number> --comments`.
- Read the decisions it touches in `docs/decisions.md` and any research in `docs/research/`.
- Look for an existing issue first: `gh issue list --label task --state all --search "<words>"`.

## 2. Study the code

- Find every place the change touches: commands and events (`src-tauri/src/commands.rs`, `events.rs`, `src/api.ts`, `src/types.ts`, `src/dev/mockCore.ts`), the core modules, the components, the locale files, the tests and the docs.
- Note how similar things are already done, so the plan can say "like `X` in `file.rs`".
- Check what can be tested automatically and what needs a person (real audio, permissions, a call).

## 3. Settle the decisions with the user

Design or technology choices are the maintainer's: propose them, with a recommendation, and wait for the answer. A plan with an open question is labelled `needs decision`, not `ready`. Record a real decision in `docs/decisions.md` (the `docs-update` skill) and reference it in the plan.

## 4. Write the issue

Use the "Task with a plan" form's sections (`.github/ISSUE_TEMPLATE/task.yml`), in English:

- **Goal:** what changes for someone who uses the app, and why; the decisions (D51).
- **Planned against:** `node -p "require('./package.json').version"` and `git rev-parse --short HEAD`.
- **Where it goes:** each file and function involved, with what it does today.
- **Steps:** in order, each naming its file. Concrete: names of new functions, commands, events, settings fields and locale keys, with the English, Spanish and Catalan texts written out. Say which existing code to follow as a model.
- **Tests and checks:** the tests to add (file and what each asserts), the commands to run (the `checks` skill), and what the user must try by hand.
- **Done when:** the conditions to merge.
- **Already decided, and out of scope.**
- **Size:** S, M or L. L for the core, the audio pipeline, the AI connectors, paths and files, the workflows or anything security-sensitive: those need a strong model and a careful review.

Keep each task small enough for one pull request; split a larger idea into several issues that say their order ("after #12").

Nothing from the user's real recordings or tests goes into an issue (D68): invented examples only.

## 5. Create it

```bash
gh issue create --title "<what it does>" --label task --label ready --body-file <file>
```

Use `needs plan` instead of `ready` if a part is still missing, and `needs decision` if the user has to choose something. Add `good first issue` to small, self-contained ones. Link the issue from the roadmap line it comes from (`docs/roadmap.md`), and give the user the link.
