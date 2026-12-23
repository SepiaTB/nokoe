# Releasing

How versions work during development, what the GitHub workflows do, including the triage of new issues and Claude's draft plans, and how a release is published: from a version tag, built on GitHub Actions (D75), with a fallback from your Mac. The decisions behind this are D23, D27, D75, D79, D89 and D90 in [decisions.md](decisions.md). To build the app, see [building.md](building.md).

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

They live in `.github/workflows/`. When each one runs is D75, D89 for Triage and D90 for Draft plan; in a public repository the minutes are free. Building publishes nothing; the release workflow builds and creates a draft. Build and Release cover macOS, Windows and Linux (D65).

| Workflow | When it runs | What it does | Runner |
|---|---|---|---|
| **Tests** (`tests.yml`) | On every push to `main` and every pull request, by hand, and from the other two | UI: `tsc`, `npm test`, `npm run build`, and the tests of the issue workflows' scripts and of the rules every workflow follows (`node --test`). Core: `cargo test` with warnings as errors | Linux (UI) and macOS (core) |
| **Build** (`build.yml`) | On every pull request and every push to `main` that touches more than the docs or the landing page, and by hand. Not required to merge | Tests, then, one job per system: the `.dmg` and a zipped `.app` (macOS, Apple Silicon), the `-setup.exe` installer (Windows x64), and the `.deb` and the AppImage (Linux x64, built on Ubuntu 24.04). Artifacts `Nokoe-macos`, `-windows` and `-linux`, kept 14 days. One system failing does not stop the others | macOS, Windows and Linux |
| **Release** (`release.yml`) | When a tag `vX.Y.Z` is pushed | Checks that the tag is on `main` and matches the version and the CHANGELOG, builds with the previous workflow **without the Rust cache** (no stale library in a published file) and creates a **draft release** for the tag with every system's files and the version's CHANGELOG section | Linux, macOS and Windows |
| **PR check** (`pr-check.yml`) | On every pull request, and when its description is edited. Not required to merge | Runs `scripts/pr-check.mjs --pr` from the pull request's base (D88): typographic quotes, version, CHANGELOG or roadmap edits, decision numbers, core texts missing from `en.json` and the description's sections. It never runs the pull request's code | Linux |
| **Pages** (`pages.yml`) | When the landing page or its screenshots change on `main`, and by hand | Builds `landing/` and publishes it on GitHub Pages (D45) | Linux |
| **Triage** (`triage.yml`) | When an issue is opened, when an issue is labelled `accepted` or `wontfix`, and by hand for one issue | Labels `triage` each issue opened by someone who is not the repository's owner, a member or a collaborator (not a bot), and POSTs a JSON notice to the address in the `TRIAGE_WEBHOOK_URL` secret; on `accepted` or `wontfix` takes `triage` off, and on `wontfix` thanks the author and closes the issue as not planned (D89). No AI | Linux |
| **Draft plan** (`draft-plan.yml`) | When an open issue that is not a backlog task is labelled `accepted` | A step without Claude checks who added the label and the issue; Claude runs the `plan-task` skill on it with the maintainer's subscription (`CLAUDE_CODE_OAUTH_TOKEN`), and can only read; a second job without Claude creates the task (`needs decision` or `needs plan`, never `ready`) and links it from the issue (D90) | Linux |

> [!NOTE]
> GitHub's macOS arm64 runners were not available on the private repository's first try (December 4, 2026: the job waited 15 minutes twice and was cancelled). If that happens to a release, there is a fallback from the Mac (below).

### The tests on every push

They run on every push to `main` and on every pull request, including the ones from forks (D23, D74). On a first-time contributor's pull request they wait until a maintainer approves the run (Actions → the run → Approve and run). Branch protection requires both jobs, "UI (types, Vitest and build)" and "Core (cargo test)", to pass before merging. The UI job also runs `node --test ".github/scripts/*.test.mjs"`: the issue workflows' scripts and the rules every workflow follows (D89).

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

### Triage of new issues (D89)

The Triage workflow labels `triage` each issue opened by someone who is not the repository's owner, a member or a collaborator, and not a bot, whatever its labels, and sends the maintainer a notice. Then the maintainer decides on each issue labelled `triage`:

- **Accept it:** label it `accepted`. `triage` comes off, and Claude drafts its plan as a backlog task (below, D90).
- **Turn it down:** label it `wontfix`. `triage` comes off, and the workflow thanks the author in a comment marked as an automated message and closes the issue as not planned. If GitHub refuses one of the two, the run fails and the issue keeps `triage`: take `wontfix` off and add it again.
- **Adapt it:** answer in a comment. The issue keeps `triage` until one of the two labels.

`wontfix` on an issue without `triage` (a backlog task, or an issue opened before the workflow) does nothing more than the label. `accepted` on one takes nothing off, but still has Claude draft a plan (below), unless the issue is a backlog task, closed or labelled `wontfix`. The issues still to decide: `gh issue list --label triage`.

**The notice** is a `POST` of this JSON to the address in the repository secret `TRIAGE_WEBHOOK_URL`:

```json
{
  "event": "issue_opened",
  "repository": "SepiaTB/nokoe",
  "number": 42,
  "title": "Copy the whole transcript",
  "kind": "idea",
  "author": "someone",
  "url": "https://github.com/SepiaTB/nokoe/issues/42",
  "excerpt": "A button that copies the whole transcript.",
  "hidden": false
}
```

- `kind` is `bug` (the bug form), `idea` (the idea form) or `other`.
- `excerpt` is plain text of at most 300 characters: "What happened" for a bug, "What you would like" for an idea ("The problem" if that is empty), otherwise the start of the body. Code blocks (the logs), HTML comments, link definitions, images and HTML tags are left out.
- `hidden` is `true` when the issue has text that GitHub does not show and an ordinary issue does not have: an HTML comment, a link definition with a title (`[//]: # (text)`) or invisible characters. Read it raw (`gh issue view <n>`) before deciding on it. It stays `false` for what ordinary issues carry too: an image's alt text (GitHub writes one for every pasted screenshot), a title shown on hover, an HTML attribute or a plain link definition.
- The title and the excerpt are written by whoever opened the issue: show them as text, never as HTML.
- Any `2xx` answer counts as delivered. The request gives up after 10 seconds, follows no redirect and is not sent again; a failure is a warning in the run, and the issue keeps its `triage` label. If the label cannot be added, the run fails.

**Setting it up** (the maintainer, once):

1. Create the two labels, before the workflow is on `main`:

   ```bash
   gh label create triage --color FBCA04 --description "From someone else: the maintainer decides (D89)"
   gh label create accepted --color 0E8A16 --description "Accepted by the maintainer: it goes on to be planned (D89)"
   ```

2. Build the endpoint: anything that takes a JSON `POST` over `https`, for example a Home Assistant automation with a webhook trigger or a page of your own. Whoever has the address can send fake notices, so put an unguessable part in it (a long random path or token).
3. Save it as a repository secret: `gh secret set TRIAGE_WEBHOOK_URL` (it asks for the value). Without it, the workflow only labels. Like every repository secret, anyone with write access can read it through a workflow of their own on a branch; today that is only the maintainer (D74).
4. Try it: Actions → Triage → Run workflow, with the number of an open issue (one of your own works too). It labels the issue `triage` and sends its notice. Then label it `wontfix`: the comment and the closing follow; reopen it and take the labels off. For the whole path, open an issue from a second GitHub account.

### Claude drafts the plan of an accepted issue (D90)

When the maintainer labels an open issue `accepted`, the Draft plan workflow has Claude run the `plan-task` skill on it (its "Automated run" section) with the maintainer's Claude subscription, and turns the result into a new backlog task: labelled `task`, `bug` or `enhancement` like the issue, and `needs decision` if the plan lists open questions or `needs plan` otherwise, never `ready`. A comment on the accepted issue, signed "Claude (automated run, D90)", links to it. Then the maintainer settles the open questions, reserves the decision number if the plan needs one, runs `npm run pr-check -- --issue <n>` and has someone who did not write the plan read it (`plan-task`, section 6) before labelling it `ready`. The pull request that implements it also closes the issue it comes from.

- **Before Claude,** a step without Claude checks that whoever added the label has write access (otherwise the run fails), that the issue has no open draft, and that its title and text are the ones it had when it was labelled and hide nothing (HTML comments, titled link definitions, invisible characters, the source of a formula or a diagram, a `<rp>` tag, which browsers do not display). If they changed or hide something, the run stops before Claude and says so on the issue: read it again (raw: `gh issue view <n>`), edit the hidden text out, then take `accepted` off and add it again. The step writes the issue as its page shows it, in plain text and with only the maintainer's comments, and the backlog's tasks from the repository's own accounts, with the drafts you have reviewed (`ready` or `in progress`), into `draft-plan-input/`: that is all Claude reads of GitHub. Of a draft you have not reviewed it gets only the number. It gets no image, alt text or link address, but it does get what is inside a collapsed section or past the edge of a wide code block: open and scroll those before you accept. If the plan needs what a screenshot or a link says, put it in a comment first.
- **What Claude can do:** read the checkout of `main` (its file tools cannot leave it); no shell, not even read-only commands, so no `gh`, no network, no writing; nothing else (`--permission-mode default`). With no command to run, nothing isolates one: do not give Claude a shell, a hook or an MCP server there without reading D90. It works for at most 80 turns and 30 minutes, on Opus. A second job, without Claude, checks the draft (the form's headings, at most 60,000 characters, straight quotes), puts every @mention outside code in backticks (if GitHub's renderer still finds one, it publishes nothing), creates the task and comments. If no draft came back, or it is not usable, the run fails and says so on the issue. The same if the task's page would not show all the draft says (a comment, a link's title, a tag, a list's number that is another on the page, text after a long gap in a line of code...), or if the draft has a control character, a letter that English, Spanish and Catalan do not use, or a symbol in an address's host, which can pass for others (a Cyrillic letter in `github.com`): you review the page, and the agent that implements the plan reads its source. The address of a plain link goes in backticks after its text, where you see it. The run's log says why, and quotes the place; the run's page (its summary) keeps the draft as text, so you can also fix it and create the task yourself. An honest draft can fail this way, with a list that skips a number or a language's own name in Chinese, so take `accepted` off and add it again; if it happens twice, the issue's text may be what asks for it. When you review the task, scroll its wide code blocks and tables to the end: that text is on the page, but out of sight. Whoever reads the plan after you (`plan-task`, section 6) gets its raw text.
- **Once per issue.** An open task drafted from the issue counts: adding `accepted` again does nothing (the run says so), except to finish a draft that a failed run left without its labels or without the comment on the issue; running the failed job again does the same. It never touches a task you have changed: if that one has no `task` label, the log says so, and you label it yourself. To draft it again, close that task, then take the label off and add it again. Taking the label off does nothing, and a run already going finishes. On a backlog task, a closed issue or one labelled `wontfix`, the workflow does not run; to have someone else's task-form issue drafted, take `task` off first.
- **The issue's text goes to Anthropic.** Once accepted, Claude reads it under the maintainer's subscription. If a draft looks wrong (instructions, links or text the idea did not need), close it, make a new token (below) and revoke the old one in your Claude account.
- **Each run uses the subscription,** like a session of Claude Code.

**Setting it up** (the maintainer, once, before the workflow is on `main`):

1. On your computer: `claude setup-token`. It opens the browser and prints a token for your subscription, valid for a year.
2. Save it as a repository secret: `gh secret set CLAUDE_CODE_OAUTH_TOKEN` (it asks for the value). A year later, or after revoking it, make a new one the same way. Like every repository secret, anyone with write access can read it through a workflow of their own on a branch; today that is only the maintainer (D74).
3. Try it: label an open issue `accepted` (one of your own works too) and follow Actions → Draft plan. The new task appears with its labels, and the issue gets the comment.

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
