---
name: docs-update
description: Keep the documentation in step with a change - decisions in docs/decisions.md (superseded, never deleted), research in docs/research/, status in docs/roadmap.md, user-visible changes for the CHANGELOG, the three READMEs and landing pages in sync, new documents in the docs/README.md index, README screenshots regenerated, and new commands or events in the mock core. Use when finishing any change, before committing or opening a PR, or when the user asks to document something or "actualiza la documentación".
---

# Update the documentation

Document as you go, in the same branch as the change. Everything in the repository is in English (D47), and the UI is in English and Spanish (D48, D57): quote UI labels in English, as they appear in `src/i18n/locales/en.json`.

Go through this list and do the items that apply to the change.

## Where each thing goes

| What | Where |
|---|---|
| A decision agreed with the user | `docs/decisions.md` |
| A research finding, comparison or test with real data | `docs/research/NN-kebab-title.md` |
| Something that changes status, or a new item for later | `docs/roadmap.md` |
| A new document | A row in the index, `docs/README.md` |
| A change people who use the app will notice | The CHANGELOG, through the `version-batch` skill |
| What the app does, how to install it or use it | `README.md`, `README.es.md` and `README.ca.md`, and the landing pages (`landing/index.html`, `landing/es/`, `landing/ca/`) |
| What the UI looks like | The README screenshots in `docs/images/` (English), `docs/images/es/` (Spanish) and `docs/images/ca/` (Catalan) |
| A text the user sees | Every file in `src/i18n/locales/` (`t("…")` in the window, `tr!("…")` in the core) |
| A command or an event between the UI and the core | `src/api.ts`, `src/types.ts`, `src/dev/mockCore.ts` and `docs/architecture.md`; `src-tauri/build.rs` and `src-tauri/capabilities/` (commands) |
| A developer command, script or test | The commands table in `docs/development.md` |
| Building or releasing | `docs/building-macos.md`, `docs/building-windows.md`, `docs/releasing.md` |
| A question users will ask (mic shared with Teams, privacy…) | `docs/faq.md` |

## Decisions (`docs/decisions.md`)

- Record only what the user agreed to. Propose design or technology decisions first and wait for their answer.
- Add a `## DNN · Title` section with the next free number, using the same fields as the rest: **Date**, **Context** (if needed), **Decision**, **Why**, **Rejected**, and a link to the research file if there is one.
- When a decision changes, **never delete or rewrite it**: mark it as replaced (for example `**Replaced by D57.**` at the top of its body, or a note such as "Pending (replaced by D25)" on the affected line) and add the new decision, whose title says what it changes, as in `(changes D23 and D24)` or `(extends D5)`.
- Reference decisions by number elsewhere (roadmap, CHANGELOG, comments): `D51`.

## Research (`docs/research/`)

- One file per topic, numbered after the last one (`ls docs/research`), with what was measured or compared, the numbers and the sources.
- Add a row for it to the research table in `docs/README.md`, and link it from the decision it supports.

## Roadmap (`docs/roadmap.md`)

- It says where the app stands and where it is going, not what happened day by day (D69): what shipped goes to the CHANGELOG, and the roadmap only updates its status.
- Use the markers already in use: ✅ done, 🟡 partial, ⏳ built but waiting for a real test, ⬜ not started.
- When something is finished, update its row in "Where it stands" and take it out of "Now", "Next" or "Later". Something ruled out goes to "Not planned", with its decision.

## CHANGELOG

- On `main`, the section is written when the version is set (`version-batch` skill).
- On a feature branch, do not edit `CHANGELOG.md` (D56): write the proposed entry in the PR description, so it can be copied at merge time.

## READMEs

- `README.md` (English), `README.es.md` (Spanish) and `README.ca.md` (Catalan) have the same sections and the same facts (D68). When one changes, change the others in the same commit.
- The landing page is the same in three files, `landing/index.html`, `landing/es/index.html` and `landing/ca/index.html`: keep them in step too.
- The version badge is updated by `npm run version:set`, not by hand.

## Screenshots, when the UI changes

1. Start the UI with the simulated core: `npm run dev` on http://localhost:1420 (in the Claude desktop app, `preview_start` with the `interfaz` configuration in `.claude/launch.json`).
2. In another shell: `node scripts/screenshots.mjs`. It needs Google Chrome and writes `docs/images/<view>-<light|dark>.png` in English (`README.md`) and `docs/images/es/` in Spanish (`README.es.md`); `--lang en` or `--lang es` does only one.
3. If a view's buttons changed, update the steps in `shots()` inside the script (they click buttons by their text, read from the translation files).
4. Look at the new images before committing them.

## Commands and events

A new or changed command (`src-tauri/src/commands.rs`) or event (`src-tauri/src/events.rs`) also goes into:

- `src/api.ts` and `src/types.ts`, whose types must match the Rust ones (serde camelCase);
- `src/dev/mockCore.ts`, so `npm run dev` keeps working without the core;
- the commands or events table in `docs/architecture.md`;
- for a command, `COMMANDS` in `src-tauri/build.rs` and `allow-<name>` in the capability of each window that calls it.

Component tests declare what they need through the fake core in `src/test/core.ts`, not `mockCore.ts`.
