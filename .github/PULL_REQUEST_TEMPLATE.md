## Summary

<!-- What changes and why, in a few sentences. Link the issue ("Closes #12"), and the decisions (D51) it touches or adds. One change per pull request. See CONTRIBUTING.md. -->

## Proposed CHANGELOG entry

<!-- For people who use the app. Or "None" for changes that do not touch it (docs, CI). The version is set when this is merged. -->

## Test plan

- [ ] `npx tsc --noEmit`, `npm test` and `npm run build` pass
- [ ] `cd src-tauri && cargo test` passes with no warnings
- [ ] If the audio pipeline or an engine changed: `cargo test --test real_model -- --ignored`
- [ ] New texts are in every file in `src/i18n/locales/`
- [ ] New commands or events are in `src/api.ts`, `src/types.ts`, `src/dev/mockCore.ts` and `docs/architecture.md`. New commands also appear in `src-tauri/build.rs` and each calling window’s capability.
- [ ] Docs and READMEs updated; manual steps added to `docs/manual-testing.md` if there is something to try by hand
- [ ] Tried in the app: <!-- what you checked -->
