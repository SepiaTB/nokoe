# Roadmap

Where the app stands and where it is going. What it does is in the [README](../README.md), what changed in each version in the [CHANGELOG](../CHANGELOG.md), and why things are the way they are in [decisions.md](decisions.md). Earlier versions of this page, with the day-by-day plan, are in the git history (D69).

Markers: ✅ done and used, ⏳ built but waiting for a real test, 🟡 partly done, ⬜ not started.

## Where it stands

Version 0.24.0, in a public repository since December 6, 2026, with no release yet. It is used every day on macOS with Apple Silicon. What still needs a real try is listed, with its steps, in [to-test.md](to-test.md).

| Area | Status |
|---|---|
| **Capture:** microphone and system audio as two channels, two WAV files always on disk (D12) | ✅ |
| **Echo cancellation** without headphones, with AEC3 (D25) | ✅ · ⏳ in a real call |
| **Live transcription:** Parakeet v3 in 25 European languages; Whisper for Catalan and almost 100 more, with Metal on the Mac and on the CPU on Windows (D40, D71) | ✅ · ⏳ Whisper in Catalan with a real meeting |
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

- ✅ **The name: Nokoe** (D72), renamed in 0.21.0, with the user's data moved on the first launch. The repository is `SepiaTB/nokoe`.
- ✅ **The logo** (D73): a brush ensō with 声 and a red seal with 残, in 0.22.0. The social preview image for GitHub is `docs/images/social.png`.
- ✅ **The history rewrite:** the authors' email addresses, and the history published as a new repository (D68).
- 🟡 **Presentation:** community files, the contributing flow (D74), three READMEs, the landing page, the description and the topics are done; the social preview image is uploaded by hand.

✅ **Public** since December 6, 2026, with the tests on every push and pull request and the repository settings of D74. Left, step by step ([going-public.md](going-public.md)): when each workflow runs and the Build workflow for every system (D65), the first release, and the landing page on GitHub Pages with nokoe.app.

### The name

✅ **Nokoe** (D72): Japanese *noko(su)* (keep) + *koe* (voice), the voice that is kept; *no koe* is also "the voice of…". How it was chosen, and every candidate checked, in [18-naming.md](research/18-naming.md); what the rename changes, in [renaming.md](renaming.md).

## Next

The detailed work lives in the backlog: GitHub issues labelled `task`, each with a plan; those labelled `ready` can be implemented by anyone, or by any AI, with the `implement-task` skill (D77).


- ⬜ **In-app updates** with Tauri's `updater` plugin: our own signing key, `latest.json` from the release script and an "Update available" notice in the bottom bar ([research](research/13-updates-and-downloads.md)).
- ⬜ **Windows, tested:** a full pass with [manual-testing.md](manual-testing.md); Whisper already runs there, on the CPU (D71); meeting detection with WASAPI audio sessions is still to do (D64).
- ⬜ **The export format and the transcript sent to the AI in English:** the YAML keys (`titulo`, `fecha`…), "## Transcripción" and the "Yo", "Otros" and "Persona N" labels are still Spanish. They are a file format, and reading the voice names the AI suggests depends on "Persona N", so it goes with the rename (D57).
- ⬜ **Whisper crashes when the process exits:** after the real-model tests pass, whisper.cpp's Metal backend aborts while it is freed (`ggml_metal_device_free` → `ggml_abort`). Check whether quitting the app after using Whisper crashes too, and free the Whisper context before exit.
- ⬜ **Security follow-ups** from the second review (S22–S26 in [15-security-review.md](research/15-security-review.md)): per-window command permissions, a notice when a recording starts from the command line, refusing an older yt-dlp, and a duration cap on imports.
- ⬜ **Hiding personal data before a cloud AI**, an idea from Handy's forks ([research](research/17-ideas-from-handy-and-forks.md)): to discuss.

## Later

- ⬜ **Per-app audio** (D44): record only some apps, or all but some ([research](research/12-per-app-audio.md)).
- ⬜ **Faster Whisper on Windows** (D71): it runs on the CPU and the app gives it every sentence as its own 30-second window, so Large v3 Turbo takes about 30 s per sentence on a laptop. Grouping sentences into 30-second windows, or a GPU backend (Vulkan), would speed it up.
- ⬜ **Linux** (D55): a build guide and checking that `cpal` captures system audio with PipeWire or PulseAudio.
- ⬜ **Old audio:** cleanup stays manual; review it after a few months of use (D34, [research](research/10-disk-space.md)).

## Not planned

- **Bots that join the call** or **cloud transcription:** the audio would leave the computer.
- **A calendar** for meeting detection: turned down by the user (D64).
- **A mobile app:** importing the phone's recordings does the job (D39, [research](research/07-mobile.md)).
- **Detecting laughter:** it would complicate the core (D65).
- **Paid code signing** (Apple Developer Program, a Windows certificate): the app stays free to make; macOS and Windows warn on the first launch, and the READMEs and the landing page say how to open it (D76).
