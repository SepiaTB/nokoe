Closes #

## Summary

<!-- What changes and why, in a few sentences, with the decisions (D51) it follows. One change per pull request. See CONTRIBUTING.md. -->

## Deviations from the plan

<!-- For a backlog task: "None", or each difference from the issue's plan and why (an improved text counts too). Otherwise delete this section. -->

## Overlaps with open pull requests

<!-- "None", or each open pull request that touches the same files, and how to combine them, checked by merging them locally and running the checks (a merge with no conflict can still break). -->

## On merge

<!-- What the maintainer does when merging: the version, the roadmap line, status columns in docs/research/, a decision without a reserved number. "Nothing else" if that is all. -->

- [ ] Set the version and the CHANGELOG section (D27, D56)

## Proposed CHANGELOG entry

<!-- For people who use the app, under its heading, with the suggested bump. Or "None" for changes that do not touch the app (docs, CI). -->

Suggested bump: minor (new or changed behaviour) / patch (fixes only)

### Added / Changed / Fixed / Security

- 

## Test plan

<!-- Keep every line: tick what you did, leave the rest unticked and say why (or "N/A"). Then add the plan's own checks. A check done with throwaway code is marked "ad hoc, not committed", with its command. -->

- [ ] `npx tsc --noEmit`, `npm test` and `npm run build` pass
- [ ] `cd src-tauri && cargo test` passes with no warnings
- [ ] If `.github/` changed: `node --test ".github/scripts/*.test.mjs"` passes
- [ ] If the audio pipeline or an engine changed: `cargo test --test real_model -- --ignored`
- [ ] If `landing/` changed: `npm run landing:build`
- [ ] New texts are in every file in `src/i18n/locales/`
- [ ] New commands or events are in `src/api.ts`, `src/types.ts`, `src/dev/mockCore.ts` and `docs/architecture.md`; new commands also in `src-tauri/build.rs` and the window's capability
- [ ] Each new test fails against a broken version (say which mutation you tried)
- [ ] Docs updated as the plan says; manual steps added to `docs/manual-testing.md` if there is something to try by hand
- [ ] No typographic quotes, and `npm run pr-check` passes
- [ ] Tried in the app: <!-- what you checked, and what is left for a person -->

## Written by

<!-- A person, or the agent and model (for example "Codex, gpt-5.5"). -->
