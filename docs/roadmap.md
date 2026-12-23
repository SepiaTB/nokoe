# Roadmap

Where the app stands and where it is going. What it does is in the [README](../README.md), what changed in each version in the [CHANGELOG](../CHANGELOG.md), and why things are the way they are in [decisions.md](decisions.md). Earlier versions of this page, with the day-by-day plan, are in the git history (D69).

Markers: ✅ done and used, ⏳ built but waiting for a real test, 🟡 partly done, ⬜ not started.

## Where it stands

Version 0.24.0, public since December 6, 2026, and the first release. It is used every day on macOS with Apple Silicon. What still needs a real try is listed, with its steps, in [to-test.md](to-test.md).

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
| **Meeting detection** for Teams and other chosen apps (D64) | ⏳ a real Teams call, on Mac and Windows |
| **Shortcuts and Raycast** through command-line actions (D67) | ⏳ |
| **Interface** in English, Spanish and Catalan (D48, D57) | ✅ |
| **Windows** (D41) | ⏳ builds; someone has to run it |
| **Linux** (D55) | ⏳ builds in Docker; system audio capture untested |

## Going public (done)

The plan, with the legal notes and the steps on the day, is in [going-public.md](going-public.md) (D45, D68).

- ✅ **The name: Nokoe** (D72), renamed in 0.21.0, with the user's data moved on the first launch. The repository is `SepiaTB/nokoe`.
- ✅ **The logo** (D73): a brush ensō with 声 and a red seal with 残, in 0.22.0. The social preview image for GitHub is `docs/images/social.png`.
- ✅ **The history rewrite:** the authors' email addresses, and the history published as a new repository (D68).
- ✅ **Presentation:** community files, the contributing flow (D74), three READMEs, the landing page on [nokoe.app](https://nokoe.app), the description, the topics and the social preview image.

✅ **Public** since December 6, 2026, with the tests on every push and pull request, the repository settings of D74, the first release (0.24.0, for macOS, Windows and Linux) and the landing page on nokoe.app. Left: a contributor trying the fork flow ([going-public.md](going-public.md)).

### The name

✅ **Nokoe** (D72): Japanese *noko(su)* (keep) + *koe* (voice), the voice that is kept; *no koe* is also "the voice of…". How it was chosen, and every candidate checked, in [18-naming.md](research/18-naming.md); what the rename changes, in [renaming.md](renaming.md).

## Next

The detailed work lives in the backlog: GitHub issues labelled `task`, each with a plan; those labelled `ready` can be implemented by anyone, or by any AI, with the `implement-task` skill (D77). The choices behind them are D78 and D79.

- ⬜ **In-app updates:** "Update available" in the bottom bar, one click to install and restart (D78) [#13](https://github.com/SepiaTB/nokoe/issues/13).
- ⬜ **Windows:** faster Whisper on the CPU [#17](https://github.com/SepiaTB/nokoe/issues/17), and a full test pass by a person [#1](https://github.com/SepiaTB/nokoe/issues/1).
- ⬜ **Fixes:** a window that stays responsive after a long recording with it hidden [#35](https://github.com/SepiaTB/nokoe/issues/35). Since 0.28.1 the hidden window does less, but what made it hang is not known yet.
- ⬜ **To decide first:** suggested transcript corrections [#4](https://github.com/SepiaTB/nokoe/issues/4).

## Done from the backlog

- ✅ **On GitHub, with no change in the app:** Claude drafts the plan of an issue the maintainer accepts (D90) [#39](https://github.com/SepiaTB/nokoe/issues/39).
- ✅ **0.28.1:** during a recording, the window does less while hidden and catches up when it is shown (a part of [#35](https://github.com/SepiaTB/nokoe/issues/35), which stays open).
- ✅ **0.28.0:** showing what the app does (D92): start cards in the empty lists [#32](https://github.com/SepiaTB/nokoe/issues/32), a last setup page [#33](https://github.com/SepiaTB/nokoe/issues/33), the landing page with a screenshot per feature [#43](https://github.com/SepiaTB/nokoe/issues/43) and one download button for the visitor's system [#42](https://github.com/SepiaTB/nokoe/issues/42), and a shorter README [#44](https://github.com/SepiaTB/nokoe/issues/44); choosing your languages from a searchable list [#40](https://github.com/SepiaTB/nokoe/issues/40), every language Whisper knows (D91) [#41](https://github.com/SepiaTB/nokoe/issues/41), and the model grades and speed explained [#36](https://github.com/SepiaTB/nokoe/issues/36); the freeze when the menu bar menu was rebuilt during a recording [#34](https://github.com/SepiaTB/nokoe/issues/34), the Recording view following the setup's download [#28](https://github.com/SepiaTB/nokoe/issues/28), and names on one line and escaped subtitle cues (S32) [#38](https://github.com/SepiaTB/nokoe/issues/38); and new issues labelled for the maintainer (D89) [#37](https://github.com/SepiaTB/nokoe/issues/37).
- ✅ **0.27.0:** the export format and the transcript sent to the AI in English (D78, D79): `title`, `date`, `duration`, `source`, `participants`, "## Transcript" and "Me", "Others", "Person N"; files exported before keep the Spanish names [#12](https://github.com/SepiaTB/nokoe/issues/12); connecting your own AI through a read-only MCP server, `nokoe --mcp` [#15](https://github.com/SepiaTB/nokoe/issues/15); and meeting detection on Windows [#16](https://github.com/SepiaTB/nokoe/issues/16).
- ✅ **0.26.0:** AI notes on demand, with automatic notes off for new installs [#10](https://github.com/SepiaTB/nokoe/issues/10); Report a problem and Suggest an idea in About, through a pre-filled GitHub issue [#11](https://github.com/SepiaTB/nokoe/issues/11); and a first-run setup: language, model, permissions, AI notes and meeting detection [#14](https://github.com/SepiaTB/nokoe/issues/14).
- ✅ **0.25.0:** Whisper no longer crashes when the app quits, and the recording is saved on every way the app ends [#5](https://github.com/SepiaTB/nokoe/issues/5); the macOS permission prompts in English, Spanish and Catalan [#18](https://github.com/SepiaTB/nokoe/issues/18); and the security follow-ups of the second review: per-window command permissions [#9](https://github.com/SepiaTB/nokoe/issues/9), a notification when a recording starts from the command line [#8](https://github.com/SepiaTB/nokoe/issues/8), never an older yt-dlp [#6](https://github.com/SepiaTB/nokoe/issues/6), imports longer than 6 hours or above 192 kHz refused [#7](https://github.com/SepiaTB/nokoe/issues/7).

## Later

- ⬜ **Per-app audio** (D44): record only some apps, or all but some ([research](research/12-per-app-audio.md)).
- ⬜ **Linux** (D55): a build guide, and checking that `cpal` captures system audio with PipeWire or PulseAudio [#2](https://github.com/SepiaTB/nokoe/issues/2).
- ⬜ **Old audio:** cleanup stays manual; review it after a few months of use (D34, [research](research/10-disk-space.md)).

## Not planned

- **Bots that join the call** or **cloud transcription:** the audio would leave the computer.
- **A calendar** for meeting detection: turned down by the user (D64).
- **A mobile app:** importing the phone's recordings does the job (D39, [research](research/07-mobile.md)).
- **Detecting laughter:** it would complicate the core (D65).
- **Hiding personal data before a cloud AI** ([research](research/17-ideas-from-handy-and-forks.md)): whoever does not want the transcript to reach a cloud service can use a local model, and AI notes are off unless turned on.
- **Dictation into any app**, like Handy: it would widen the app's focus, and Handy already does it well.
- **Turning features on and off as modules**: whoever does not set up the AI or meeting detection does not get them; one app is simpler to use and to maintain.
- **Paid code signing** (Apple Developer Program, a Windows certificate): the app stays free to make; macOS and Windows warn on the first launch, and the READMEs and the landing page say how to open it (D76).
