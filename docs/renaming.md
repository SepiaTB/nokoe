# Renaming the app

Every place the app's name lives, what changes when it is renamed and what moves on the user's computer. It is written for any name: `<Name>` is the name people see (for example `Nekoe`), `<name>` the lowercase one for files and packages (`nekoe`) and `<identifier>` the app identifier (`app.nekoe`). The old ones are `meeting-notes` and `com.meetingnotes.desktop`.

Status (December 5, 2026): the name chosen for now is Nekoe (D70), but the user may still change it, so nothing is switched on `main`. The `rename` branch has the code part done for Nekoe, with the migration and its tests; another name means replacing those three words there.

## 1. What the user's computer keeps under the old name

The identifier names the folders the system gives the app, the Keychain entry and the permissions. On the first launch after the rename, `src-tauri/src/rename.rs` moves what it can:

| What | macOS | Windows | Linux | On the first launch |
|---|---|---|---|---|
| Transcripts, notes, audio, models and settings | `~/Library/Application Support/<identifier>/` | `%APPDATA%\<identifier>\` | `~/.local/share/<identifier>/` and `~/.config/<identifier>/` | Moved, entry by entry, never overwriting |
| Logs | `~/Library/Logs/<identifier>/` | `%LOCALAPPDATA%\<identifier>\logs\` | `~/.local/share/<identifier>/logs/` | Moved the same way |
| API keys | Keychain, service `<identifier>` | Credential Manager | Secret Service | Copied to the new entry, then the old one deleted; macOS may ask once to allow it |
| Open at login | `~/Library/LaunchAgents/<Name>.plist` | `Run` key in the registry | `~/.config/autostart/` | Turned off for the old app and on for the new one, if it was on |
| Microphone and system audio permissions | Tied to the identifier | — | — | Cannot be moved: macOS asks again once |
| The old app | `/Applications/meeting-notes.app` | Installed as meeting-notes | The old package | The user removes it |

Moving the models (about 670 MB, more with Whisper) is instant on the same disk. The Keychain is only touched on the launch that moved a folder, so later launches never ask for it.

## 2. Code and configuration (done on the `rename` branch)

| Where | What changes |
|---|---|
| `src-tauri/tauri.conf.json` | `productName` (`<Name>`), `identifier` (`<identifier>`), the window title |
| `src-tauri/Cargo.toml`, `Cargo.lock` | Package `<name>` (also the executable: `<Name>.app/Contents/MacOS/<name>`), library `<name>_lib`, and `auto-launch` to find the old "Open at login" |
| `package.json`, `package-lock.json` | Package name |
| `src-tauri/src/settings.rs` | The Keychain service, now `<identifier>` |
| `src-tauri/src/rename.rs` (new) | The migration of section 1, with tests |
| `src-tauri/src/lib.rs` | Runs the migration before anything reads the data |
| `src-tauri/src/shell.rs` | Menu bar tooltip and version line, command-line examples |
| `src-tauri/src/detection/mod.rs` | The meeting panel's title |
| `src-tauri/Info.plist` | The permission texts macOS shows |
| `src-tauri/src/notes/providers.rs`, `ytdlp.rs` | Temporary folder names |
| `src-tauri/examples/*.rs`, `src-tauri/tests/*.rs` | The library name and the models folder |
| `index.html`, `panel.html`, `src/App.tsx`, `src/components/AboutView.tsx` | Window title, sidebar and About |
| `src/i18n/locales/*.json` | "Open meeting-notes" in the menu, in the three languages |
| `src/dev/mockCore.ts`, `src/App.test.tsx` | Simulated name and folders |
| `scripts/version.mjs` | The package name it looks for in `Cargo.toml` and `Cargo.lock` |
| `scripts/release.mjs`, `scripts/build-windows.mjs` | File names of the `.dmg` and the zipped `.app` (`<Name>_<version>_aarch64…`), release title |
| `.github/workflows/build.yml`, `release.yml` | Artifact names, the `.app` path, release title |

## 3. Texts and documentation (still to do)

| Where | What changes |
|---|---|
| `README.md`, `README.es.md`, `README.ca.md` | Title, the data folder, the command-line path, the version badge text |
| `landing/index.html`, `landing/es/`, `landing/ca/` | Brand, page titles, image descriptions |
| `PRIVACY.md`, `THIRD_PARTY.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md` | The project's name and its data folder |
| `CLAUDE.md` | Title and description |
| `docs/architecture.md` | Data folders, Keychain service, logs |
| `docs/building-macos.md`, `building-windows.md`, `building.md` | The `.app` and install paths, the Credential Manager entry |
| `docs/manual-testing.md`, `to-test.md`, `faq.md`, `releasing.md`, `development.md`, `README.md` | The app's name, paths and file names |
| `.claude/skills/checks`, `release`, `version-batch`, `feature-branch` | Models folder, file names, the `.app` path |
| `CHANGELOG.md` | A section for the version with the rename, saying what moves and that macOS asks for the permissions again |
| README screenshots (`node scripts/screenshots.mjs`) | The sidebar shows the name |
| `docs/decisions.md`, `docs/research/`, older CHANGELOG sections | Left as they are: they are history |

## 4. GitHub and outside the repository (on the day)

| What | What changes |
|---|---|
| The repository | `SepiaTB/meeting-notes` becomes `SepiaTB/<name>` (`github.com/<name>` may be someone's account), renamed or published as a new repository (D68). GitHub redirects the old address after a rename |
| Repository addresses in files | `landing/*.html`, `landing/download.js` (`REPO`), `.github/ISSUE_TEMPLATE/config.yml`, `docs/building-windows.md`, the `feature-branch` skill |
| GitHub Pages | The landing page moves to `sepiatb.github.io/<name>` |
| About, topics, social preview image | With the new name and the logo |
| Domains | `<name>.app` (and `.dev` or `.io`), registered by the user |
| The local folder | Can keep its name. If it is renamed, Claude Code's memory for the project (kept under the folder's path) has to be moved too |
| Other clones | Cloned again after the history rewrite (D68) |

## 5. Open questions for the user

- The name itself (D70 is "for now").
- Whether to rename the repository now (GitHub redirects the old address) or publish a new one on the day (D68).
- Whether the names inside each transcript's folder (`preguntas.json`, `diarizacion/`) and the export format (`titulo`, "Yo", "Otros", "Persona N") change to English with the rename, as D49 and D57 suggested, or later. They are a file format, so they need their own migration.
- The permission texts in `Info.plist` are in Spanish; with the rename they could become English with Spanish and Catalan translations.
