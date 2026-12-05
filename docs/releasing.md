# Releasing

How versions work during development, what the GitHub workflows do, and the steps to publish a release from your Mac or with GitHub Actions. The decisions behind this are D23, D24 and D27 in [decisions.md](decisions.md). To build the app, see [building.md](building.md).

## Versions during development

**Every batch of changes bumps the version, even if it is not released** (D27). That way the version the app shows (at the bottom of the window) tells you which build you have open.

- Versions follow [SemVer](https://semver.org/) and stay at `0.x` while the app is experimental:
  - **New features or visible changes:** bump the second number (0.2.0 → 0.3.0).
  - **Fixes only:** bump the third (0.3.0 → 0.3.1).
- For each batch:
  1. Add a `## [0.3.0] - YYYY-MM-DD` section at the top of [CHANGELOG.md](../CHANGELOG.md) with what changes for people who use the app.
  2. Change the version in the five files where it appears (`package.json`, `package-lock.json`, `Cargo.toml`, `Cargo.lock` and `tauri.conf.json`) and in the badge of the three READMEs:

     ```bash
     npm run version:set -- 0.3.0
     ```

  3. Rebuild the app ([building-macos.md](building-macos.md#development-builds)), commit, and announce the new version.
- When features are developed in parallel branches (D56), the version and its CHANGELOG section are set when merging into `main`, not on the branch.

To see the version in each file, or check that they all match:

```bash
node scripts/version.mjs
```

```bash
node scripts/version.mjs check 0.2.0
```

## GitHub workflows

They live in `.github/workflows/`. Building publishes nothing; the release workflow builds and creates a draft. Build and Release cover macOS, Windows and Linux (D65), but **they are not run while the repository is private**: there, Actions minutes cost money, and macOS minutes count ×10 and Windows ×2. Once it is public, minutes are free, and running them is one of the first things to do (see [When the repository is public](#when-the-repository-is-public)).

| Workflow | When it runs | What it does | Runner |
|---|---|---|---|
| **Tests** (`tests.yml`) | On every push to `main` and every pull request, **only if enabled** (see below). Always when started by hand or from the other two | UI: `tsc`, `npm test` and `npm run build`. Core: `cargo test` with warnings as errors | Linux (UI) and macOS (core) |
| **Build** (`build.yml`) | By hand | Tests, then, one job per system: the `.dmg` and a zipped `.app` (macOS, Apple Silicon), the `-setup.exe` installer (Windows x64), and the `.deb` and the AppImage (Linux x64, built on Ubuntu 24.04). Artifacts `meeting-notes-macos`, `-windows` and `-linux`, kept 14 days. One system failing does not stop the others | macOS, Windows and Linux |
| **Release** (`release.yml`) | By hand, with the version | Checks the version and the CHANGELOG, builds with the previous workflow **without the Rust cache** (no stale library in a published file) and creates a **draft release** tagged `vX.Y.Z` with every system's files | Linux, macOS and Windows |

> [!WARNING]
> GitHub's macOS arm64 runners may not be available. In the first test (December 4, 2026), the core job waited 15 minutes twice and GitHub cancelled it before it even started. That is why, for now, releases are made from the Mac (D24).

### Running the tests on every push

They are off for now so as not to spend Actions quota; macOS runners use it up much faster than Linux ones. To turn them on, create the repository variable `CI_ON_PUSH` with the value `true`:

```bash
gh variable set CI_ON_PUSH --body true
```

Or on GitHub: Settings → Secrets and variables → Actions → Variables. To turn them off, delete it or give it another value. No commit is needed.

With the tests off, every push creates a run whose jobs are "skipped", which uses no minutes.

### Building on GitHub

In the Actions tab → Build (`build.yml`) → Run workflow. Or from the terminal:

```bash
gh workflow run build.yml
```

Then download the files from the run, one system or all of them:

```bash
gh run download --name meeting-notes-windows
gh run download --pattern 'meeting-notes-*'
```

### When the repository is public

The three-system build is ready but has never run (D65). The first time:

1. Run Build by hand (`gh workflow run build.yml`) and follow it in the Actions tab.
2. Fix what fails, system by system. Linux has been built and bundled in Docker on Ubuntu 24.04 with the job's own packages and command (a 14 MB `.deb` and an 86 MB AppImage, on arm64; the workflow builds x64). On 22.04 the link fails: the ONNX Runtime that `ort` downloads needs a newer C++ runtime; Windows has been built by hand on a PC before (D41) but never on GitHub, and GitHub's macOS runners did not start on December 4 (D24).
3. Install each file on its system and go through [manual-testing.md](manual-testing.md). On Linux, check first that system audio is captured at all (D55).
4. Then a release can come from Actions (Release workflow) instead of the Mac.

Signing is not set up yet (macOS is signed ad hoc and Windows is unsigned): `build.yml` says which secrets each system would need.

## Publishing a release

There are two ways to make a release, with the same result: a **draft release** on GitHub with the `.dmg` and the zipped `.app`, which is published by hand after testing it.

- **From your Mac** with `npm run release` (the one we use for now): it does not depend on GitHub having free macOS runners and does not spend Actions quota.
- **With GitHub Actions** (Release workflow): it does not need your Mac, but the macOS runners can take a while to become available.

Publishing a release is not the same as bumping the version: it uploads to GitHub a version that already exists, once it is decided that it is worth distributing. The steps below use the current version; make sure everything is on `main` and pushed.

### Release from your Mac

```bash
npm run release -- 0.2.0
```

The script (`scripts/release.mjs`):

1. **Checks** that the version matches in every file (and in the README badges) and has its section in the CHANGELOG, that `gh` is logged in, that there are no uncommitted changes, that you are on `main` and in sync with GitHub, and that neither the tag nor the release exists yet.
2. **Runs the tests** for the UI and the core.
3. **Builds** the `.app` and the `.dmg`.
4. **Uploads the draft release** with both files and the notes from the CHANGELOG. It also leaves them in `src-tauri/target/release/bundle/publicar/`.

To try the whole process without uploading anything:

```bash
npm run release -- 0.2.0 --dry-run
```

In this dry run, failing checks warn instead of stopping, so it works even with uncommitted changes.

### Release with GitHub Actions

In Actions → Release → Run workflow, with the version `0.2.0`. Or:

```bash
gh workflow run release.yml -f version=0.2.0
```

## Testing and publishing the draft

1. **Test the draft.** It shows up in Releases as a draft (only people with write access can see it). Install the `.dmg` and go through [manual-testing.md](manual-testing.md).
2. **If it works, publish it.** Publishing creates the `v0.2.0` tag on the commit that was built:

   ```bash
   gh release edit v0.2.0 --draft=false
   ```

   Or on GitHub: Releases → Edit → Publish release.
3. **If not, delete it**, fix what fails (with its own version bump, like any change) and start again:

   ```bash
   gh release delete v0.2.0 --yes
   ```
