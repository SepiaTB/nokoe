# Releasing

How versions work during development, what the GitHub workflows do, and how a release is published: from a version tag, built on GitHub Actions (D75), with a fallback from your Mac. The decisions behind this are D23, D27, D75 and D79 in [decisions.md](decisions.md). To build the app, see [building.md](building.md).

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

They live in `.github/workflows/`. When each one runs is D75; in a public repository the minutes are free. Building publishes nothing; the release workflow builds and creates a draft. Build and Release cover macOS, Windows and Linux (D65).

| Workflow | When it runs | What it does | Runner |
|---|---|---|---|
| **Tests** (`tests.yml`) | On every push to `main` and every pull request, by hand, and from the other two | UI: `tsc`, `npm test` and `npm run build`. Core: `cargo test` with warnings as errors | Linux (UI) and macOS (core) |
| **Build** (`build.yml`) | On every pull request and every push to `main` that touches more than the docs or the landing page, and by hand. Not required to merge | Tests, then, one job per system: the `.dmg` and a zipped `.app` (macOS, Apple Silicon), the `-setup.exe` installer (Windows x64), and the `.deb` and the AppImage (Linux x64, built on Ubuntu 24.04). Artifacts `Nokoe-macos`, `-windows` and `-linux`, kept 14 days. One system failing does not stop the others | macOS, Windows and Linux |
| **Release** (`release.yml`) | When a tag `vX.Y.Z` is pushed | Checks that the tag is on `main` and matches the version and the CHANGELOG, builds with the previous workflow **without the Rust cache** (no stale library in a published file) and creates a **draft release** for the tag with every system's files and the version's CHANGELOG section | Linux, macOS and Windows |
| **PR check** (`pr-check.yml`) | On every pull request, and when its description is edited. Not required to merge | Runs `scripts/pr-check.mjs --pr` from the pull request's base (D88): typographic quotes, version, CHANGELOG or roadmap edits, decision numbers, core texts missing from `en.json` and the description's sections. It never runs the pull request's code | Linux |
| **Pages** (`pages.yml`) | When the landing page or its screenshots change on `main`, and by hand | Builds `landing/` and publishes it on GitHub Pages (D45) | Linux |

> [!NOTE]
> GitHub's macOS arm64 runners were not available on the private repository's first try (December 4, 2026: the job waited 15 minutes twice and was cancelled). If that happens to a release, there is a fallback from the Mac (below).

### The tests on every push

They run on every push to `main` and on every pull request, including the ones from forks (D23, D74). On a first-time contributor's pull request they wait until a maintainer approves the run (Actions → the run → Approve and run). Branch protection requires both jobs, "UI (types, Vitest and build)" and "Core (cargo test)", to pass before merging.

When a new push to a pull request starts Tests or Build again, it cancels that workflow's run of the previous commit, which shows as cancelled, not failed. Do not re-run one of those: it would cancel the newest commit's run. Runs on `main`, by hand and from a release are never cancelled this way.

### Building on GitHub

In the Actions tab → Build (`build.yml`) → Run workflow. Or from the terminal:

```bash
gh workflow run build.yml
```

Then download the files from the run, one system or all of them:

```bash
gh run download --name nokoe-windows
gh run download --pattern 'nokoe-*'
```

### The first build on GitHub

The first run of Build in the public repository (December 6, 2026) took about 10 minutes: the tests, then macOS and Linux in about 9 minutes each, both fine. Windows failed: ONNX Runtime's build script (`ort-sys`) copies `DirectML.dll` into an `examples/` folder three levels above its output folder (`target/release/build/examples/` with cargo's newer layout), and on a fresh runner that folder does not exist yet. A PC that had built the app before already had it. The workflow and `scripts/build-windows.mjs` now create the folders first.

Still to do with the files: install each one on its system and go through [manual-testing.md](manual-testing.md). On Linux, check first that system audio is captured at all (D55).

There is no paid signing (D76): macOS is signed ad hoc and Windows is unsigned. If that ever changes, `build.yml` says which secrets each system would need.

## Publishing a release

Publishing a release is not the same as bumping the version (D27): it puts on GitHub a version that already exists on `main`, once it is decided that it is worth distributing. Pushing its tag is that decision (D75):

```bash
git tag v0.2.0            # on the version's commit on main
git push origin v0.2.0
```

The Release workflow starts by itself. It checks that the tag is on `main`, that the version matches in every file and has its CHANGELOG section, and that the release does not exist yet; runs the tests; builds macOS, Windows and Linux from scratch; and creates a **draft release** with every installer and the CHANGELOG section as notes. Follow it in the Actions tab, or with `gh run watch`.

If it fails, delete the tag (`git push --delete origin v0.2.0 && git tag -d v0.2.0`), fix the problem with its own version bump, and tag the new version.

### Fallback: release from your Mac

Only if GitHub has no macOS runner for a long time. A local build carries the project's folder path in the binary (S24), so the Actions build is the normal way.

```bash
npm run release -- 0.2.0 --dry-run   # everything except uploading
npm run release -- 0.2.0
```

The script (`scripts/release.mjs`) checks the version, `gh`, a clean `main` in sync with GitHub, and that neither the tag nor the release exists; runs the tests; builds the `.app` and the `.dmg`, mapping the home folder out of the binary's paths; and uploads a draft with both files. They also stay in `src-tauri/target/release/bundle/publicar/`.

## Testing and publishing the draft

1. **Test the draft.** It shows up in Releases as a draft (only people with write access can see it). Download the files (`gh release download v0.2.0 --dir <folder>`), install them and go through [manual-testing.md](manual-testing.md).
2. **If it works, publish it** as a regular release, marked as the latest (D79): GitHub's "latest" link and the in-app updates skip prereleases.

   ```bash
   gh release edit v0.2.0 --draft=false --latest
   ```

   Or on GitHub: Releases → Edit → Publish release.
3. **If not, delete it**, fix what fails (with its own version bump, like any change) and start again:

   ```bash
   gh release delete v0.2.0 --yes
   git push --delete origin v0.2.0 && git tag -d v0.2.0
   ```
