# Requirements and roadmap

## Functional requirements

| # | Requirement | Status |
|---|---|---|
| 1 | **Capture:** microphone and system audio separately (Me / Others). The app asks macOS for its own permissions | ✅ |
| 2 | **Safety recording:** both WAVs written to disk for the whole meeting | ✅ |
| 3 | **Sentence splitting:** Silero VAD, with smart splitting of long sentences (D26) | ✅ Tested with a 12-min podcast |
| 4 | **Local transcription:** Parakeet v3, with a live draft and final text | ✅ Tested with a WAV (≈30× real time) |
| 5 | **Echo:** remove duplicates when no headphones are used | ✅ AEC3 echo cancellation (D25), tested live with a podcast, also talking over it · ⏳ still needs a real call |
| 6 | **AI notes:** final and live, with a toggle, connectors (D60: Claude Code, Codex, Antigravity, Claude API, local model, other OpenAI-compatible ones) and "Test connection" (D21) | ✅ Tested with Claude Code; Codex and Antigravity connect (December 5) · ⏳ API key, Ollama and Gemini untested |
| 7 | **Saving:** one folder per meeting with `transcript.jsonl`, `notes.md` and the audio | ✅ |
| 8 | **Voice separation** within "Others" at the end of each meeting (D31) | ✅ Tested with synthetic voices and three podcasts |
| 9 | **Later:** automatic meeting detection, calendar, asking past meetings, Windows | ⬜ |

## Roadmap

| Phase | Goal | Status |
|---|---|---|
| **0. Skeleton** | Tauri app in the menu bar, window, global shortcut | ✅ |
| **1. Capture** | Microphone + system to two WAVs, Start/Stop, meters | ✅ |
| **2. Sentence transcription** | VAD + Parakeet, sentences in the window and in `transcript.jsonl` | ✅ |
| **3. Live draft and echo** | Drafts every 700 ms; echo detection | ✅ · ⏳ real echo test |
| **4. AI notes** | Final and live notes, providers, API key in the Keychain, vocabulary | ✅ |
| **5. History** | List, detail, rename, open folder, search, delete, export (item 7 of the backlog) and ask a meeting (D33) | ✅ |
| **Quality and release** | Component tests (D22), test workflows, build and release (D23), landing-style README, custom icon | ✅ · tests on every push turned off for now |
| **Later** | See the backlog | ⬜ |

## Improvements from real-world tests

From the podcast test ([research/06-podcast-test.md](research/06-podcast-test.md)) and the user's feedback, not yet prioritized:

- ✅ **Echo cancellation** with WebRTC's AEC3 (D25), instead of detecting it by level.
- ✅ **Smart sentence splitting** (D26).
- ✅ **Phantom sentences:** the microphone ones disappear with echo cancellation; short English ones from the system are discarded in Spanish meetings (D30).
- ✅ **Engine load:** drafts spaced further apart in long sentences, 42% less work (D29).
- ✅ **Logs:** local time and a summary of each recording (engine, drafts, echo, notes).
- ✅ **Live transcript scrolling:** it doesn't jump to the bottom if you've scrolled up; a "Jump to latest" button, like in Slack.
- ✅ **Settings:** no shortcuts card, vocabulary as tags and instructions with suggestions.
- ✅ **Menu bar icon menu:** version, status with the recording time, recent meetings, copy notes, folder and settings, using Handy's as a reference.
- ✅ **Participants per meeting** and **your name** for the notes (D28). Next: **diarization** of "Others" with `pyannote-rs`.
- ✅ **Notes prompt:** fixes transcription errors without commenting on them.
- **Meeting language:** dropped for now, because Parakeet doesn't support it (see the research).

From a longer test, with no big decisions:

- ✅ **Phantom sentences' channel in the log**, to know whether they come from the microphone or the system.
- ✅ **Shorter answers in "Ask"**, unless the question asks for detail.

## Backlog

From the user's notes of December 4 (evening) and what was still pending. First, what doesn't need big decisions, in the order it's tackled:

1. ✅ **Voice separation within "Others"** in pure Rust, without `cmake` (D31): at the end of each meeting, "Speaker 1, 2…" with an editable name.
2. ✅ **Note templates** per meeting type (D32), as a default in Settings and per meeting.
3. ✅ **Ask a meeting** (D33): an "Ask" tab with the configured AI; the conversation is saved.
4. ✅ **Disk space** (D34): see how much space it takes and send the audio to the Trash, for one meeting or for those older than N days.
5. ✅ **Windows portability in the code:** Claude Code with `cmd /C`, Tauri's clipboard and a color tray icon (see [08-windows.md](research/08-windows.md)).
6. ✅ **Warn if the transcription engine fails** mid-recording: a warning in the window, at most once a minute.
7. ✅ **Export** a meeting to Markdown (YAML header, notes and transcript) with the save dialog. Automatic export to a folder: decided (D38).
8. 🟡 **Test with real calls**, following [manual-testing.md](manual-testing.md). Includes checking that Teams keeps using the microphone while recording.

## Decided on December 5

The open topics, discussed in an interview with the user (D35–D46), together with their notes from the same day. Proposed order, from what improves every meeting right away to the biggest items:

| # | What | Decision | Version |
|---|---|---|---|
| 1 | ✅ **First release** | 0.6.2 as a draft; the user tests the `.dmg` and it's published as a prerelease (D42). Same for 0.10.0 | 0.6.2 |
| 2 | ✅ **License** | MIT in SepiaTB's name; the repository stays private (D43) | — |
| 3 | ✅ **Voice names** | The AI suggests them in "People" and they're confirmed with one click (D35) | 0.7.0 |
| 4 | ✅ **Template based on the meeting** | "Automatic" template by default: the AI picks the structure (D36) | 0.7.0 |
| 5 | ✅ **Custom templates** | Duplicate and edit in Settings (D37) | 0.7.0 |
| 6 | ✅ **Export to a folder** | Automatic when the notes are generated, if a folder is set in Settings (D38) | 0.7.0 |
| 7 | ✅ **Windows** | Guide and script to build on a PC ([building-windows.md](building-windows.md)); someone with Windows still has to test it (D41) | — |
| 8 | ✅ **Redesign** | Sidebar, settings in rows and its own accent color, like Handy; a mockup first (D46) | 0.8.0 |
| 9 | ✅ **Local download page** | In `landing/` (`npm run landing`); it will be published on GitHub Pages when the repository is public (D45) | — |
| 10 | ✅ **Mobile** | "Import audio" on the Mac (D39) | 0.9.0 |
| 11 | ✅ **Catalan and models** | A models section like Handy's, Whisper with whisper.cpp and Metal, live, and "Re-transcribe with…" (D40). Needs `cmake` | 0.10.0 |
| — | **Old audio** | Stays manual; review it after a couple of months of use (D34) | — |

## Next stage: from 0.10.0

From the user's notes of December 5 (afternoon), discussed in another interview (D47–D56). Each track goes in its own branch and worktree, with its own PR, and the version is set on merge (D56). Meanwhile, the user tries the app, and whatever comes up is fixed in short branches.

```mermaid
flowchart LR
  E["0.1 Everything in English<br>D47 · D54"] --> S["0.2 Workflow skills<br>D53"]
  E --> I["0.3 UI in English and Spanish<br>D48"]
  E --> SEC["Security review"]
  I --> A["A · AI connectors<br>D51"]
  I --> B["B · Quick notes<br>D50"]
  I --> C["C · Import from a URL<br>D52"]
  A --> N["New name<br>D49"]
  B --> N
  C --> N
  N --> P["Public repository<br>D45"]
  SEC --> P
```

| Step | What | Depends on | In parallel with | Branch |
|---|---|---|---|---|
| **0.1** | ✅ **Everything in English** (D47): documentation (with English file names), code comments, CLAUDE.md and commit convention. `README.md` in English and `README.es.md`. `building.md` becomes an index with one guide per OS (D54) | — | Nothing: it touches almost every file, so it goes alone and first | `english` |
| **0.2** | ✅ **Workflow skills** (D53): new version and CHANGELOG, build, tests, release, documentation and screenshots | 0.1 (they're written in English and with the new conventions) | 0.3 and the security review: it only touches `.claude/skills/` | `skills` |
| **0.3** | ✅ **UI in English and Spanish** (D48, D57): i18next with one JSON file per language, shared with the core (menu bar menu, messages, default titles); "App language" in Settings, the system's by default; "Meetings" becomes "Transcripts"; the AI writes in the app language | 0.1 | 0.2 and the security review | `i18n` |
| **A** | ✅ **AI connectors** (D51, D60), 0.14.0: declarative connectors, Codex CLI and Antigravity (agy), model and reasoning per connector, Sonnet with low reasoning by default in Claude Code. Tried by the user on December 5: Codex and Antigravity connect; Codex lists its models since 0.16.0 | 0.3, so their texts are translated from the start. The core part can start earlier | B and C | `connectors` |
| **B** | ✅ **Quick notes** (D50, D59), 0.13.0: button, shortcut and menu entry; own list "Notes"; AI title and bullet points; a fragment of the recording in progress. Tried by the user on December 5 | 0.3 | A and C | `quick-notes` |
| **C** | ✅ **Import from a URL** (D52, D58), 0.12.0: yt-dlp downloaded and verified by the app, then the "Import audio" flow. Tried by the user on the Mac on December 5: YouTube and a direct mp3 link work; TED failed and was fixed in 0.15.1. Still to try on Windows | 0.3 | A and B | `url-import` |
| — | ✅ **Security review**: CSP, permissions, `cargo audit` and `npm audit`, secrets in the history, no meeting data (see "Later"). Findings and what remains in [15-security-review.md](research/15-security-review.md) | 0.1 | 0.2, 0.3, A, B and C | `security` |
| — | **New name** (D49) and migration of the data folder | A, B and C (once it's clear what the app is used for) | — | `rename` |

**Files shared by tracks A, B and C:** `src/types.ts`, `src/api.ts`, `src/dev/mockCore.ts`, `src/App.tsx`, `src/App.css`, the translations (`src/i18n/locales/`) and the CHANGELOG. The changes are additive, so merge conflicts are small; the version and the CHANGELOG are set on merge. New texts go into every translation file, in the window (`t("…")`) and in the core (`tr!("…")`).

**Left from 0.3** (D57), to do once A and B have added their prompts:

- ~~**Prompts and templates in English**~~ Done (D62): the prompts are in English and the built-in structures live in the locale files, one per language, so the notes come out with their titles in the app language and "New from" copies the structure in it.
- **Exported Markdown and the transcript sent to the AI:** the YAML keys (`titulo`, `fecha`…), "## Transcripción" and the "Yo", "Otros" and "Persona N" labels. They are a file format, and reading the AI's voice names depends on "Persona N", so it is better decided with the rename (D49).
- ~~**More languages:** Catalan is the obvious next one; it only needs `ca.json` and a line in `src-tauri/src/i18n.rs`.~~ Catalan done (0.19.0): the UI, the menu bar menu, the core's messages and the built-in templates, so the notes come out in Catalan too.

## Meeting detection (0.17.0)

🟡 Built, ⏳ pending a real Teams call. Decided with the user on December 5 (D64, [research](research/16-meeting-detection.md)): when Teams (or another ticked app) opens the microphone, a small panel under the menu bar icon offers to record; when the call ends, the recording stops on its own after about 20 seconds. Off by default, macOS only, no calendar. Built in its own branch and PR (D56), `meeting-detection`. To check in the real call (section 11 of [manual-testing.md](manual-testing.md)): which Teams process opens the microphone, whether the pre-join screen already counts, and that the panel neither takes the focus nor shows up in screen sharing.

## From the user's notes of December 5 (evening)

Ideas and problems the user found while testing, with the research in [17-ideas-from-handy-and-forks.md](research/17-ideas-from-handy-and-forks.md). Proposed order: first what fixes or improves what is already used every day, then what prepares the public repository. "Decide" means it is talked over with the user first.

| # | What | Why | Size | Decide | Depends on |
|---|---|---|---|---|---|
| 1 | ✅ **Notes "in progress" when a transcript opens** (done). Before: After a URL import, the detail view opens while the notes are already being generated, but the button says "Generate notes", as if nothing had started: the view only learns from the `notes-status` event, which came before it opened. The core already knows (`notes_jobs`): send it with the transcript (`MeetingDetail`) | The user clicked thinking it had not started | S | No | — |
| 2 | 🟡 **Notes for any kind of transcript.** First part done (D66): the prompts say what the transcript is and "Automatic" decides the kind of content first; a YouTube explainer now gets "Talk, class or podcast". Still to decide: the new templates. Before: The prompts call everything a meeting ("You are an assistant that writes the notes of a meeting", "Meeting: <title>"), and the transcript of a YouTube video looks like a call ("Otros: …"). So "Automatic" gave a YouTube class the Meeting structure, with decisions and tasks, although "Talk, class or podcast" exists. Tell the AI what the transcript is (a call, an imported file, a video with its title and site, a quick note). Have "Automatic" first decide what kind of content it is, then the structure. Add templates for content that is not a meeting: a class or training, a podcast or interview with guests, a talk, a tutorial | The notes of imports fit badly | M | Yes: the list of templates and their sections | — |
| 3 | ⬜ **Clearer actions in a transcript.** The ↻ icon at the top is "Re-transcribe" (the transcript, from the audio), and "Regenerate notes" with the template is a button further down: it is not clear what each one redoes. A distinct icon with its label, and each action next to what it changes (transcript or notes). A mockup first, as with the redesign (D46) | Confusing | S–M | Yes: the mockup | — |
| 4 | ✅ **macOS, Windows and Linux built in GitHub Actions** (D65, ready, not run yet), like Handy: a matrix in the Build and Release workflows (`tauri-action`; no cmake on Windows and Linux because Whisper is Mac-only, D40), and every installer in the draft release. Started by hand and **not run while the repository is private**; running and fixing them is one of the first things to do when it is public. Done: the matrix is written and linted (`actionlint`), and Linux builds and bundles its `.deb` and AppImage in Docker on Ubuntu 24.04 (22.04 is too old for ONNX Runtime) | Build every system without other computers | M | Decided (D65) | — |
| 5 | ~~**Laughter, and the jokes it explains.**~~ Dropped by the user (D65): it would complicate the core. The research stays in the note | — | — | — | — |
| 6 | 🟡 **Open source presentation** (drafted in a pull request: CONTRIBUTING, SECURITY, code of conduct, issue and pull request templates; the GitHub About and topics are proposed there), before opening the repository (D45): the GitHub About and topics; README structure, CONTRIBUTING, SECURITY, CODE_OF_CONDUCT and issue and PR templates, after looking at how well-known projects do it (Handy, Meetily…). The license is already there (MIT, D43) | First impression of the public repository | M | Yes: what to include | The new name (D49) for the texts |
| 7 | ⬜ **A nicer logo**: app icon, menu bar icon and landing, with proposals to choose from | The current one is provisional | M | Yes | Better with the new name (D49) |
| 8 | ⬜ **Ideas from Handy's forks**, to discuss one by one: custom words fixed in the transcript itself (fuzzy find and replace), choosing the microphone, starting and stopping from Shortcuts or Raycast (a URL scheme or CLI), subtitles (SRT/VTT) for imported videos, hiding personal data before it reaches a cloud AI. Cloud transcription is not pursued (the audio would leave the Mac) | Ideas other users wanted | S each | Yes | — |

From before: the yt-dlp signature, built in a pull request (proposal 3 below). Done: the notes name each person the same way (D66), and the UI in Catalan (0.19.0).

## Pull requests waiting for the user's review

Built on December 5 (evening) while the user was away, each in its own branch, **not merged**: merging is the user's decision. Each one has its proposed CHANGELOG entry and test plan; the version is set on merge (D56).

| PR | What | From |
|---|---|---|
| #14 | Transcript view: each action next to what it changes (option A of proposal 2 below) | Item 3 |
| #15 | Templates for classes, talks, podcasts and voice memos (proposal 1 below) | Item 2 |
| #16 | Check the signature of yt-dlp's checksums, without the `pgp` crate (proposal 3 below) | Security review |
| #17 | Choose the microphone in Settings | Item 8 |
| #18 | Export a transcript as subtitles (.srt or .vtt) | Item 8 |
| #19 | Drive the app from Shortcuts, Raycast or a script (command-line actions; no URL scheme, so no web page can start a recording) | Item 8 |
| #20 | Community files: CONTRIBUTING, SECURITY, code of conduct, issue and pull request templates (no app change) | Item 6 |
| #21 | Find CLI connectors installed with npm under nvm (found while setting up Codex) | Testing, December 5 |
| #22 | Corrections (`wrong = right`) that fix the transcript itself, not only the notes | Item 8 |

**They combine.** A trial merge of all nine on a local branch (December 5) gave conflicts only where two PRs add lines at the same spot (#16 in this roadmap, #18 with #14 in the transcript header and the mock core, #22 with #17 in the settings fields); with both sides kept, 214 core tests, 109 UI tests and the build pass.

## Proposals waiting for the user's decision

Prepared on December 5 (evening) while the user was away, so each one is a quick choice.

**1. Templates for content that is not a meeting** (item 2). Today there are seven: Automatic, Meeting, Daily or check-in, 1:1, Interview (a candidate, client or user), Talk, class or podcast, and FAQ. Proposal, keeping the ids so custom settings keep working:

| Template | For | Sections |
|---|---|---|
| **Class or training** (new, `clase`) | Courses, classes, tutorials, explainer videos | Summary · Key concepts (each one explained) · Examples · Steps (for a tutorial) · Tips and common mistakes · To review (a few questions to check what you learned) · Resources mentioned |
| **Podcast or conversation** (new, `podcast`) | Podcasts and conversations with guests | Summary · Who takes part · Topics, with what each person says · Notable quotes · Points of agreement and disagreement · Resources mentioned |
| **Talk or presentation** (narrows `charla`) | Talks, keynotes, webinars | Summary · Main message · Key ideas · Data and examples · Conclusions or call to action · Questions from the audience |
| **Voice memo** (new, `nota-de-voz`) | Your own recordings imported from the phone | Summary · Ideas · To do |

**2. Clearer actions in a transcript** (item 3). Option A, each action next to what it changes: the header keeps Copy, Export, Folder and Delete; the Notes tab gets its toolbar with the template and "Regenerate notes"; the Transcript tab gets "Re-transcribe…" with the model. Option B, minimal: the same layout, with the ↻ icon swapped for an audio icon with its label "Re-transcribe", and the notes button saying "Regenerate notes only".

**3. yt-dlp's signature** (from the security review). The `SHA2-256SUMS.sig` of each release is an OpenPGP signature (RSA 4096, SHA-512) by yt-dlp's signing key; it verified with `gpg` on December 5. Checking it in the app needs a new crypto dependency, since the project has none today:
- `pgp` (rPGP, pure Rust): a complete, maintained implementation, but about forty more crates.
- A minimal check of this one format with the `rsa` crate: much less code pulled in, but parsing that we write and must get right.
- Leave it as it is: the checksum from the same release, over HTTPS from GitHub. It catches corrupt downloads, not a compromised release.

Either library makes `cargo audit` report RUSTSEC-2023-0071 for `rsa`, which concerns private-key operations, not checking signatures. Recommendation: `pgp`, before going public.

  **Update (waiting for review):** built with the minimal option instead. `pgp` 0.21.1 pulls in `rsa` 0.9, `crypto-bigint` 0.5 and `curve25519-dalek` 4, with three advisories in `cargo audit` and no release that fixes them, while `rsa` 0.10 already fixes RUSTSEC-2023-0071. The minimal check adds 10 crates instead of about 90, keeps `cargo audit` at 0 vulnerabilities, and verifies yt-dlp's real signature in the tests and when installing it.

**4. The new name (D49).** Candidates, with a quick check on December 5 that no well-known GitHub project already uses them (domains and stores not checked yet). Short, easy to say in English, Spanish and Catalan, and about writing down what is said:

| Name | Why | Check |
|---|---|---|
| **Acta** | The minutes of a meeting, in Spanish and Catalan ("levantar acta"); Latin for "things done" | Free on GitHub: no repository with that name and any stars |
| **Minuta** | Minutes, a draft record | Free: one 6-star repository, also a minutes generator |
| **Escriba** | Scribe, someone who writes down what is said | A small Sketch plugin (32 stars) |
| **Relata** | "It tells", from relate or report | Unrelated libraries |
| **Apunte** | A note taken in a hurry | Generic "apuntes" (study notes) repositories |
| **Notario** | Notary: a faithful record | A small Python library (9 stars) |

Ruled out: **Quill** (a WYSIWYG editor with 47k stars), **Murmur** (*murmure*, a local speech-to-text app with 1k stars), **Parlo** (*parlor*, on-device AI with 2k stars). Recommendation: **Acta**. Whatever the choice, the rename changes the identifier and the data folder, which need a migration (D49), and goes together with the logo (item 7) and the GitHub About.

## Waiting for the user

**Tried on December 5** with 0.15.0, following [manual-testing.md](manual-testing.md): a recording re-transcribed with Parakeet (the same voices and names suggested by the AI), a quick note, Ask, the native Export dialog, Codex and Antigravity connecting, and importing from YouTube and from a direct mp3 link. What came up was fixed the same day: TED could not be imported (0.15.1), Codex had no model list, and a direct link was titled with its file name (0.16.0).

**Still to try:**

- TED again, with 0.15.1 or later.
- Notes generated with Codex CLI, and a quick note during a real call.
- Whisper in Catalan: left aside by the user for now.
- The whole app on Windows, URL import included: someone with Windows, with [building-windows.md](building-windows.md).
- Meeting detection in a real Teams call (0.17.0, section 11 of [manual-testing.md](manual-testing.md)).

Decided on December 5 (D63): the command line connectors run without tools; Antigravity stays as it is, with its remaining risk accepted; the quick-note shortcut stays Ctrl+⌥+K; URL imports are dated when imported (0.14.1); the README gets a Notes screenshot.

## Later

**Make the repository public** (D45), once the app is more advanced and tested, with the code in English (D47) and the new name (D49):

- ✅ **Security review** before opening it ([15-security-review.md](research/15-security-review.md)): a strict CSP, the window's permissions narrowed, `cargo audit` and `npm audit` clean, no secrets or meeting data in the history, and `claude -p` without tools. The model downloads are pinned to a commit and checked against their SHA-256, and the export dialog is opened by the core (D61). Still to do before opening it:
  - decide about the authors' email addresses in the history;
  - run `cargo audit`, `npm audit` and `gitleaks` again right before (last run on December 5, evening: 0 vulnerabilities, no leaks).
- **In-app updates** with Tauri's `updater` plugin: our own signing key, `latest.json` in the release script and an "Update available" notice in the bottom bar.
- **Open source presentation and a new logo** (items 6 and 7 of December 5, evening), and running the builds for every system in GitHub Actions (item 4, D65), which are ready but not run while the repository is private.
- **Download page** on GitHub Pages: the one in `landing/` (item 9), with a workflow that runs `npm run landing:build` and publishes `landing/dist`.
- **Email addresses in the git history** (security review S12): both contributors' personal addresses become public with the repository. Removing them means rewriting the history (`git filter-repo --mailmap`), and the other contributor should agree.
- **yt-dlp signature:** besides its checksum, check the `SHA2-256SUMS.sig` GPG signature of each yt-dlp release (D58). Built in a pull request, waiting for review.
- **Per-app audio** (D44): record only some apps, or all but some. See [12-per-app-audio.md](research/12-per-app-audio.md).
- **Whisper on Windows**: building whisper.cpp there also needs LLVM (D40). Once the Windows version has been tested.

- **Linux** (D55): build guide and checking that `cpal` captures system audio (PipeWire or PulseAudio).
- ~~**Automatic detection** of meetings (microphone in use by another app) and calendar.~~ Detection decided (D64) and next, see above; the calendar was turned down by the user.
- **Meeting detection on Windows**, with WASAPI audio sessions (D64), once the Windows version has been tested.
- **Signing and notarization** to distribute the app without warnings.
