# Roadmap

Where the app stands and where it is going. What it does is in the [README](../README.md), what changed in each version in the [CHANGELOG](../CHANGELOG.md), and why things are the way they are in [decisions.md](decisions.md). Earlier versions of this page, with the day-by-day plan, are in the git history (D69).

Markers: ✅ done and used, ⏳ built but waiting for a real test, 🟡 partly done, ⬜ not started.

## Where it stands

Version 0.20.0, unpublished. It is used every day on macOS with Apple Silicon. What still needs a real try is listed, with its steps, in [to-test.md](to-test.md).

| Area | Status |
|---|---|
| **Capture:** microphone and system audio as two channels, two WAV files always on disk (D12) | ✅ |
| **Echo cancellation** without headphones, with AEC3 (D25) | ✅ · ⏳ in a real call |
| **Live transcription:** Parakeet v3 in 25 European languages; Whisper for Catalan and almost 100 more, macOS only (D40) | ✅ · ⏳ Whisper in Catalan with a real meeting |
| **Voices in "Others"** separated after the meeting, with names suggested by the AI (D31, D35, D66) | ✅ |
| **AI notes:** templates for each kind of content, live notes, connectors for Claude, Codex, Antigravity, API keys and local models (D51, D60, D66, D67) | ✅ with Claude Code · ⏳ Codex notes, API keys, Ollama and Gemini |
| **Ask, export, subtitles and transcript corrections** (D33, D38, D67) | ✅ · ⏳ subtitles in a video player |
| **Quick notes** (D50) | ✅ · ⏳ during a real call |
| **Import** audio files and links (D39, D52) | ✅ · ⏳ TED after its fix |
| **Meeting detection** for Teams and other chosen apps (D64) | ⏳ a real Teams call |
| **Shortcuts and Raycast** through command-line actions (D67) | ⏳ |
| **Interface** in English, Spanish and Catalan (D48, D57) | ✅ |
| **Windows** (D41) | ⏳ builds; someone has to run it |
| **Linux** (D55) | ⏳ builds in Docker; system audio capture untested |

## Now: going public

The plan, with the legal notes and the steps on the day, is in [going-public.md](going-public.md) (D45, D68). Left before the day:

- ⬜ **The name** (D49), in English or an old language (D68). Candidates below. The rename changes the identifier and the data folder, which needs a migration.
- ⬜ **The logo**, once the name is chosen: app icon, menu bar icon and landing page, with proposals to choose from.
- ⬜ **The history rewrite:** the authors' email addresses (D68).
- 🟡 **Presentation:** community files, three READMEs and the landing page are done (D67, D68); the GitHub About, the topics and a social preview image wait for the name.

Then, on the day: make it public, run the Build workflow for every system and fix what fails (D65), publish the first release, put the landing page on GitHub Pages, and turn on the tests on every push (D23).

### The name

Checked on GitHub on December 5 (domains and app stores not checked yet). The first list was all Spanish words (Acta, Minuta, Escriba, Relata, Apunte, Notario), which D68 rules out.

| Name | Meaning | On GitHub |
|---|---|---|
| **Notarius** | Latin: the Roman shorthand writer who took down speeches as they were given | Free: two logging libraries with a handful of stars |
| **Muninn** | Old Norse: Odin's raven of memory, who flies out and comes back to tell what he heard | A database and an HTML parser (a few hundred stars), nothing about notes |
| **Auris** | Latin: ear | Small unrelated projects |
| **Scriba** | Latin: scribe | A few tiny note apps already use it, and `scriban` (4k stars) is close |
| **Mneme** | Greek: the muse of memory | Free in this field, but hard to say and spell |
| **Verbatim** | Latin, used in English: word for word | A common word, hard to stand out in searches |

Ruled out: **Scripta** (a small local meeting transcriber for macOS already has the name), **Overheard** (so does a Mac menu bar meeting recorder), **Hearsay** (it means rumour), **Verba**, **Tabula** and **Stylus** (big projects with those names), **Earmark**, **Marginalia**, **Scribe**, **Kalamos**, **Volant**, **Lector** and **Mnemo**. Recommendation: **Notarius**, then **Muninn**.

## Next

- ⬜ **In-app updates** with Tauri's `updater` plugin: our own signing key, `latest.json` from the release script and an "Update available" notice in the bottom bar ([research](research/13-updates-and-downloads.md)).
- ⬜ **Signing and notarization**, so macOS opens the app without warnings.
- ⬜ **Windows, tested:** a full pass with [manual-testing.md](manual-testing.md); then Whisper there (building whisper.cpp needs LLVM, D40) and meeting detection with WASAPI audio sessions (D64).
- ⬜ **The export format and the transcript sent to the AI in English:** the YAML keys (`titulo`, `fecha`…), "## Transcripción" and the "Yo", "Otros" and "Persona N" labels are still Spanish. They are a file format, and reading the voice names the AI suggests depends on "Persona N", so it goes with the rename (D57).
- ⬜ **Whisper crashes when the process exits:** after the real-model tests pass, whisper.cpp's Metal backend aborts while it is freed (`ggml_metal_device_free` → `ggml_abort`). Check whether quitting the app after using Whisper crashes too, and free the Whisper context before exit.
- ⬜ **Hiding personal data before a cloud AI**, an idea from Handy's forks ([research](research/17-ideas-from-handy-and-forks.md)): to discuss.

## Later

- ⬜ **Per-app audio** (D44): record only some apps, or all but some ([research](research/12-per-app-audio.md)).
- ⬜ **Linux** (D55): a build guide and checking that `cpal` captures system audio with PipeWire or PulseAudio.
- ⬜ **Old audio:** cleanup stays manual; review it after a few months of use (D34, [research](research/10-disk-space.md)).

## Not planned

- **Bots that join the call** or **cloud transcription:** the audio would leave the computer.
- **A calendar** for meeting detection: turned down by the user (D64).
- **A mobile app:** importing the phone's recordings does the job (D39, [research](research/07-mobile.md)).
- **Detecting laughter:** it would complicate the core (D65).
