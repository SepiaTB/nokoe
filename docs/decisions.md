# Decision log

Each decision states the date, what was decided, why, and what was rejected. If a decision changes, it is not deleted: it is marked as replaced and the new one is added.

## D1 · Local capture at the operating system level

- **Date:** December 4, 2026
- **Decision:** capture the microphone and the system audio on the computer itself.
- **Why:** it works with any app (Teams, Meet, Slack, YouTube, Twitch…) without per-platform connectors.
- **Rejected:**
  - Bots that join the call: tied to each platform.
  - Browser extension: only captures tabs, not desktop apps.
- **More detail:** [research/01-how-it-works.md](research/01-how-it-works.md), [research/02-audio-capture.md](research/02-audio-capture.md)

## D2 · Desktop app with Tauri v2 in the menu bar

- **Date:** December 4, 2026
- **Decision:** the app lives in the menu bar and asks the system for its own permissions.
- **Why:** native integration (icon, global shortcuts, notifications), a UI built with web technology, and Handy and Meetily show that it works.
- **Rejected:**
  - Local server + web window (lncrawl style): no native integration.
  - Electron: heavy.
  - SwiftUI: Mac only, and another language.
- **More detail:** [research/05-desktop-app.md](research/05-desktop-app.md)

## D3 · Native core in Rust, no Python

- **Date:** December 4, 2026
- **Decision:** capture, segmentation and transcription are written in Rust, inside the Tauri app itself.
- **Why:** a single binary, real-time events to the UI, no bundled Python, and the door left open to Windows.
- **Rejected:**
  - **ownscribe** as the core: it only transcribes at the end, and adapting it would mean rewriting it.
  - A Swift helper: it remains a possible swappable engine in the future.
  - A Python helper or server.
- **More detail:** [research/03-existing-solutions.md](research/03-existing-solutions.md)

## D4 · Parakeet TDT v3 as the default engine

- **Date:** December 4, 2026
- **Decision:** Parakeet v3 (int8, ONNX) through the `transcribe-rs` crate, with Whisper as an alternative (Catalan, Basque).
- **Why:** very fast, 25 European languages including Spanish, and its quality is already proven in daily use with Handy. **No need to validate it before starting.**

## D5 · Sentence-by-sentence transcription with a live draft ("level 2.5")

- **Date:** December 4, 2026
- **Decision:** Silero VAD splits the audio into sentences. The sentence in progress is re-transcribed every ~0.5 s as a draft and becomes final when the pause comes.
- **Why:** text appears while people speak and, if something fails, the meeting is not lost.
- **More detail:** [research/04-live-transcription.md](research/04-live-transcription.md)

## D6 · Separate channels and a backup recording

- **Date:** December 4, 2026
- **Decision:** the mic ("Me") and the system ("Others") are processed separately, and two WAV files are always saved to disk.
- **Why:** tell who is speaking without diarization, never lose audio, and be able to re-transcribe.

## D7 · Swappable AI provider for notes

- **Date:** December 4, 2026
- **Decision:** notes are generated with the provider the user chooses: the Claude API, a local model (Ollama or OpenAI-compatible) or Claude Code (`claude -p`).
- **Why:** each context (personal, work, offline) may need a different one.

## D8 · Contract between UI and core; engine behind a trait

- **Date:** December 4, 2026
- **Decision:** the UI and the core talk through a defined set of commands and events (Tauri commands and events). The transcription engine implements a Rust trait.
- **Why:** to be able to swap the engine (Whisper, Apple SpeechAnalyzer, Voxtral…) without touching the UI.

## D9 · Meetily as code reference

- **Date:** December 4, 2026
- **Decision:** use Meetily's code (MIT) as a guide for capture, VAD and transcription in Rust.
- **Why:** it solves exactly our problem with the same libraries. If code is copied, the MIT attribution is kept.

## D10 · Initial platform: macOS on Apple Silicon

- **Date:** December 4, 2026
- **Decision:** macOS first; do not close the door to Windows.

## D11 · Frontend with React + TypeScript (Vite)

- **Date:** December 4, 2026
- **Decision:** the window is built with React and TypeScript on Vite, the official Tauri template.
- **Agreed criterion:** Svelte only if it is just as simple, clearly faster, and has enough documentation and AI support. If any of those conditions fails, React + TS.
- **Why React:**
  - **Speed:** in Tauri the difference is minimal. The bundle loads from disk and memory goes mostly to the system WebView. A list of sentences updated a couple of times per second runs smoothly in both.
  - **AI and documentation:** React has far more material. Svelte 5 changed its syntax a lot in 2024 (runes) and AIs still mix the new syntax with the old one.
  - **Libraries:** React's ecosystem is larger. For example, BlockNote, the notes editor Meetily uses, is a React library.
  - Handy and Meetily use React, so we can also reuse ideas from their UI.
- **Rejected:**
  - Svelte 5 + SvelteKit: lighter, but with no noticeable performance advantage in this case. It was set up and then undone before the first commit.
  - Rust frontends (Leptos, Yew, Dioxus): less mature ecosystem and worse for iterating on the design.

## Pending decisions

- The project's final name. `meeting-notes` is provisional.
- Note templates per meeting type (daily, 1:1, client…). For now there is one fixed template plus additional instructions (D16).
- Whether meetings can be saved in a folder the user chooses (for example, inside Obsidian).
- License, if the repository goes public (Meetily and Handy are MIT).

---

Decisions D12–D18 were made during the autonomous development session on the afternoon of December 4, 2026, while implementing phases 1–4.

## D12 · Capture with `cpal` instead of `cidre` (replaces the library choice in D3)

- **Date:** December 4, 2026
- **Decision:** use `cpal` 0.18 for the mic **and** for the system audio. On macOS, `cpal` internally creates a Core Audio process tap and a private aggregate device when an input stream is opened on the output device.
- **Why:**
  - `cidre`, the crate Meetily uses, needs full Xcode to build, and only the Command Line Tools are installed.
  - `cpal` handles both sources with the same API, which also works on Windows (WASAPI loopback) and Linux.
- **Consequence:** macOS 14.6 minimum (`bundle.macOS.minimumSystemVersion`).

## D13 · Silero VAD from `transcribe-rs`; `ort` pinned to 2.0.0-rc.12

- **Date:** December 4, 2026
- **Decision:** use `SileroVad` and `SmoothedVad` from `transcribe-rs` (feature `vad-silero`) instead of `silero_rs` or `earshot`.
- **Why:** it shares the same ONNX Runtime as Parakeet. Two versions of `ort` in the same binary would clash, because both link the same native library.
- **Note:** `transcribe-rs` 0.3.12 does not compile with `ort` versions after rc.12, so it is pinned with `ort = "=2.0.0-rc.12"`. Revisit this when updating `transcribe-rs`.

## D14 · Our own resampler

- **Date:** December 4, 2026
- **Decision:** resample to 16 kHz with a hand-written low-pass FIR filter plus linear interpolation (~80 lines with tests), instead of `rubato` 5.
- **Why:** the new `rubato` 5 API requires buffer adapters that make streaming use awkward. For speech at 16 kHz a simple filter is enough, and the tests check the length, the passband and the aliasing attenuation.

## D15 · Data in folders, in Application Support

- **Date:** December 4, 2026
- **Decision:** one folder per meeting in `~/Library/Application Support/com.meetingnotes.desktop/meetings/`, with `meeting.json`, `transcript.jsonl`, `notes.md`, `live-notes.md` and the two 16 kHz WAV files. No database.
- **Why:** easy to inspect, copy or sync, and to use from other tools. 16 kHz WAV files are enough to re-transcribe and take a third of the space of 48 kHz ones.
- **Details:** the transcript is rewritten atomically at most every 2 s. The WAV file updates its header every 5 s, so it stays readable even if the app quits abruptly.

## D16 · Notes: fixed format, Claude Opus 5.5 by default, automatic title

- **Date:** December 4, 2026
- **Decision:**
  - Notes follow a fixed Markdown structure (title, summary, decisions, tasks in a table, open questions and topics), with a field for additional instructions.
  - The first heading is used as the meeting title if the meeting still has the default title.
  - With the Claude API, the default model is `claude-opus-5-5` with `effort: medium`. Automatic retry on another model when Claude refuses is also enabled (`fallbacks: "default"`, beta `server-side-fallback-2026-07-01`), only on the models that support it. The model can be changed in Settings.
  - Claude Code is invoked with `/bin/zsh -lc "claude -p --output-format text"`, so it finds the binary even when the app is opened from Finder.

## D17 · Mock core for UI development

- **Date:** December 4, 2026
- **Decision:** `src/dev/mockCore.ts` imitates the core's commands and events when the UI is opened in a regular browser (`npm run dev`). It only loads in development and outside Tauri.
- **Why:** it lets us iterate on the UI without a mic, without permissions and without compiling Rust. It also made visual review possible during the autonomous development session.

## D18 · Vocabulary to fix proper names

- **Date:** December 4, 2026
- **Decision:** a "Vocabulary" setting with common names and terms, appended to the notes prompts.
- **Why:** Parakeet does not support vocabulary hints and fails mostly on proper names. Letting the LLM fix them while writing is simple and works: in the test, "usar para que estén local" became "usar Parakeet en local" ("use Parakeet locally").

## D19 · Private repository on the personal account

- **Date:** December 4, 2026
- **Decision:** the code is on GitHub as a **private** repository on the user's personal account, not in an organization: `SepiaTB/meeting-notes`.
- **Why:** it is a personal project and still experimental. It can be made public later if we decide to.
- **Details:** `archivo/`, the models and the recordings stay out of git (`.gitignore`).

## D20 · Echo: look for the mic sentence inside the system audio

- **Date:** December 4, 2026
- **Context:** in the first real test (a video played through speakers, no headphones), the mic picked up the video during the whole recording, about 27 dB below the system audio. One duplicate was not flagged as echo: the system sentence lasted 18 s (40 words) and the mic only picked up 10 s (22 words). The previous comparison divided the shared words by the word count of the longer sentence and gave 0.43, below the 0.6 threshold.
- **Decision:** a mic segment is echo if its words appear, in order and with few changes, within the text of the system segments that overlap it (±1.5 s), joined in order.
  - It is a word-level edit distance against the best-matching stretch of the system text, ignoring accents, and similar words ("fresa" and "presa") count as half a match.
  - Threshold: 0.6. With fewer than 4 words, 0.85, so a short "sí, vale" ("yes, OK") from the user is not mistaken for echo.
  - When a new system segment arrives, the mic segments around it are evaluated again.
- **Changed on December 23, 2026:** ~~with fewer than 4 words, 0.85 against that same text~~. One word anywhere in 20 s of someone else's speech scored 1.0, so 0.85 protected nothing: "No." after "¿Lo cerramos el jueves, no?" ("we close it on Thursday, no?") was hidden from the transcript, the notes and the export, with headphones too. A mic segment with fewer than 4 words is now echo only if it repeats (0.85) a system segment that also has fewer than 4 words and is playing halfway through it: an echo sounds with the original, a reply comes after it.
  - **What it costs:** one to three words of real echo, cut from a long sentence, stay in the transcript as "Me". Since D25 the echo canceller removes them before this rule, which is only a safety net, and a stray word does less harm than a lost answer.
- **Result with the test recording:** the duplicate scores 0.74 (echo) and the user's own sentence, 0.14.
- **Pending (replaced by D25):** stop the mic from transcribing the echo in the first place, by comparing its volume with the system's at each moment. In the test, the echo arrived 27 dB below the system and the user's own voice, above it. It depends on the speaker volume, so it needs testing with more recordings before setting a threshold.
- **Finding:** after the user spoke, the VAD stopped detecting the video's echo even though it kept arriving just as loud. It reproduces when running the VAD on `mic.wav` without the app. Do not rely on it: it is VAD behavior, not a safeguard.

## D21 · Notes settings: a toggle, four providers and a check that spends no tokens (extends D7)

- **Date:** December 4, 2026
- **Context:** in the first test, the Settings tab was not intuitive. "No AI" was just another option in the provider dropdown, you had to remember to press "Save", and there was no way to know whether the provider worked until you generated notes.
- **Decision:**
  - An "AI notes" toggle (`notesEnabled`) separate from the provider. When it is off, the app only transcribes.
  - Four providers shown as cards: **Claude Code** (default), **Claude API**, **Local model** (Ollama or LM Studio, no key) and **Other service** (Gemini, OpenRouter, Groq, OpenAI or any URL, with an API key).
  - Services with an OpenAI-compatible API are shortcuts to a URL, not per-provider code: they all use the same client.
  - "Test connection" (`check_notes_provider`) does not generate anything: it lists the provider's models (`GET /models`) or checks whether `claude --version` responds. It runs on its own when the provider or its fields change, and the model list is offered as a dropdown.
  - Settings save themselves half a second after the last change. API keys are still saved separately, with their own button, in the Keychain.
- **Migration:** an older `settings.json` with `"notesProvider": "none"` becomes `notesEnabled: false`.

## D22 · Testing strategy

- **Date:** December 4, 2026
- **Criterion:** test our own logic that can break, without mocking external services just because.
- **Decision:**

| Level | What | Where | In CI |
|---|---|---|---|
| Unit (Rust) | Resampling, WAV, levels, segmenter, echo, transcription queue, meetings, settings, prompts and parsing of provider responses | `cargo test` | Yes |
| Integration (Rust) | Full recording pipeline with synthetic audio, a fake engine and no mic | `session.rs` | Yes |
| Components (UI) | Recording (draft → final sentence, echo), meeting detail (generate, rename, delete) and Settings (toggle, providers, models, saving) | `npm test` (Vitest + Testing Library, with a fake core in `src/test/core.ts`) | Yes |
| Real model (local) | Spanish speech generated with `say` → VAD → Parakeet → expected words | `cargo test --test real_model -- --ignored` | No: needs the models and macOS |
| Manual | Permissions, real audio, echo during calls | [manual-testing.md](manual-testing.md) | — |

- **Rejected:**
  - E2E tests of the real app: Tauri's WebDriver driver does not work on macOS.
  - Tests against the providers' real APIs: they cost money and fail for reasons outside our control.
  - Mocking the providers' HTTP responses beyond what the response-parsing tests already cover.
- **Checking that the tests are useful:** deliberately removing the echo filter or the delete confirmation makes the matching tests fail.

## D23 · GitHub workflows: tests switched off, build and release by hand

- **Date:** December 4, 2026
- **Decision:** three independent workflows. Building does not imply releasing, but releasing does imply building:
  - **Tests:** on every push and pull request, but only if the repository variable `CI_ON_PUSH` is `true`. For now it is off. **Changed on going public (D74):** always on, now that minutes are free. The UI is tested on Linux and the core on macOS (it uses Core Audio, the Keychain and AppKit).
  - **Build:** run by hand. It runs the tests and leaves the `.dmg` and the `.app` as artifacts of the run.
  - **Release:** run by hand, with the version. It checks that the version matches in the five files and has its section in `CHANGELOG.md`, builds with the previous workflow and creates a **draft** release. Publishing it, and with that creating the tag, is a manual decision after testing the `.dmg`.
- **Why:**
  - Early in development it is not worth spending Actions quota on every push, especially on macOS runners. But the workflows exist and are switched on with a variable, no commits needed.
  - The draft separates "it is built and passes the tests" from "we consider it good".
- **Details:** `scripts/version.mjs` changes and checks the version. Signing is still ad hoc: an app downloaded from a release needs "Open Anyway" the first time. The guide is in [releasing.md](releasing.md).

## D24 · Releasing from the Mac with a script (complements D23)

**Replaced by D75:** with the repository public, releases are built on GitHub Actions when a version tag is pushed; the Mac script stays as a fallback.

- **Date:** December 4, 2026
- **Context:** on the first run of the Build workflow, GitHub could not get a macOS arm64 runner within 15 minutes and cancelled the core job ("The job was not acquired by Runner of type hosted even after multiple attempts", due to lack of capacity). The retry failed the same way. The UI job, on Linux, passed in 22 s.
- **Decision:** for now, releases are made from the developer's Mac with `npm run release -- X.Y.Z` (`scripts/release.mjs`). The script does the same as the Release workflow: it checks the version and the repository, runs the tests, builds, and uploads a draft release to GitHub with the `.dmg` and the zipped `.app`. Publishing it is still a manual step after testing it.
- **The GitHub workflows stay** (D23) as an alternative: they do not need the Mac and are ready if they are ever worth using.
- **Details:** `--dry-run` (dry run) does everything except upload, and turns failing checks into warnings, so the process can be tested with uncommitted changes.

## D25 · Echo cancellation with WebRTC AEC3 (`sonora`)

- **Date:** December 4, 2026
- **Context:** in the podcast test, text-based detection (D20) let 8 of 36 echo segments through. One of them because the mic transcribed it in English. The user asked how Teams or Meet handle it: with **acoustic echo cancellation** (AEC). Meet and Discord use WebRTC's AEC3; Teams uses its own; on Apple platforms, the system's "Voice Processing".
- **Decision:** the mic goes through AEC3 before the VAD and the engine, with the system audio as the reference. We use [`sonora`](https://github.com/dignifiedquire/sonora), a pure-Rust port of WebRTC's audio processing (BSD-3 license, no C++ to compile).
  - We have an advantage over a video-call app: we already capture exactly what was playing, for all apps at once.
  - The system thread sends its audio (16 kHz) to the mic thread, which pairs it by position; both count samples from the start and are aligned to the clock when recording starts, with a 20 ms tolerance.
  - The "Me" meter shows the already-cleaned mic. `mic.wav` is still saved unprocessed, so it can be processed again.
  - Text-based detection (D20) stays as a safety net.
- **Results with the real recordings** (`examples/aec_wav`):

| Recording | Before | With AEC3 |
|---|---|---|
| Video through speakers + one sentence from the user | echo at −45 dB, transcribed as "Me" | echo at −88/−93 dB; only the user's sentence remains, intact (−28.4 → −29.0 dB) |
| Podcast, 12.6 min | 36 echo segments on the mic | 0 segments |

  - Cost: 12.6 minutes in 2.6 s (about 300 times faster than real time).
- **Rejected:**
  - Apple's Voice Processing: it means dropping `cpal` for the mic, and its reference is what the app itself plays, not other apps.
  - `webrtc-audio-processing`: needs meson and ninja to compile the C++.
  - SpeexDSP: an older and less effective canceller.
- **Live test (0.2.0, 10-minute podcast through speakers):** the mic only had 2 sentences, both from the user, and no echo (36 in the previous test). One of them, 7 s long, was spoken over the podcast and correctly transcribed as "Me". On the system channel, 61 sentences, none force-cut at 20 s.
- **Pending:** longer stretches of talking over the audio, and high volumes.

## D26 · Smart sentence splitting (extends D5)

- **Date:** December 4, 2026
- **Context:** in the podcast, 30 of 54 system sentences reached the 20 s maximum and were force-cut, splitting words. A fluid conversation has almost no 600 ms pauses, which is what the VAD waits for to close a sentence.
- **Decision:**
  - After 10 s, a short pause (210 ms) marks a possible cut. The cut only happens there if speech continues for at least 2 s afterwards. If the sentence ends earlier, it stays whole.
  - If the sentence reaches 20 s, it is cut at the last marked pause or, if there is none, at the quietest frame of the last 3 s. What comes after starts the next sentence, without losing audio.
  - When recording stops, only the actual trailing silence is trimmed; before, 450 ms were always removed, even if they were speech.
- **Why wait 2 s:** cutting at the pause as soon as it appeared left final chunks of half a second, which Parakeet transcribes as empty for lack of context. It happened in the first test's video with "Claro, hay que ranquear".
- **Results with the podcast** (without the app, `examples/transcribe_wav`):

| | Before | Immediate cut | Deferred cut (chosen) |
|---|---|---|---|
| Sentences | 54 | 76 | 71 |
| Force-cut at 20 s | 30 | 1 | 2 |
| Chunks under 1.5 s | 4 | 6 | 4 (all legitimate) |
| Words | 2,156 | 2,219 | 2,196 |

- **Known limit:** Parakeet is sensitive to where each chunk starts and ends. The same stretch, trimmed 50 ms earlier or later, sometimes loses a whole clause: it happened in 3 of 12 variants of a stretch of the video, and adding silence in front does not fix it. Cutting at pauses avoids split words, but does not remove this variability of the model.

## D27 · Every batch of changes bumps the version (changes D23 and D24)

- **Date:** December 4, 2026
- **Context:** the app showed v0.1.0 in every development build, so the user could not tell whether they had the latest build open or an older one.
- **Decision:** every batch of changes bumps the version and adds its section to the CHANGELOG, even if it is not published as a release:
  - new features or visible changes → bump the second number (0.2.0 → 0.3.0);
  - fixes only → bump the third (0.3.0 → 0.3.1).
- **Also:** the app is rebuilt and the user is told about the new version.
- **Changes the release process (D23, D24):** releasing no longer turns "Unreleased" into a version. Releasing means uploading to GitHub a version that already exists. `npm run release` and the workflow still check that the version matches in every file and has its section in the CHANGELOG. `version:set` also updates the version badge in both READMEs.
- The first version under this rule is **0.2.0** (echo cancellation and smart splitting).

## D28 · Participants per meeting and the user's name for the notes

- **Date:** December 4, 2026
- **Context:** without diarization, the notes AI only sees "Me" and "Others". The user suggested telling it who the participants are.
- **Decision:**
  - Each meeting stores its **participants** in `meeting.json`. They are added as tags during the recording (so the automatic notes on stop already use them) or afterwards, in the meeting detail (and the notes are regenerated).
  - In Settings, **"Your name"** replaces "Me" in the notes.
  - The prompt says who is who and asks to use the names only when the context makes it clear who is speaking (they introduce themselves, someone addresses them by name, they talk about their part), without attributing anything by guesswork. The same goes for the live notes, which read the participants on every update.
  - Along the way, the prompt asks to fix obvious transcription errors without commenting on how they were written. In the podcast, the notes said "the transcript writes it as…".
- **Next step:** diarization of "Others" (`pyannote-rs`) would give "Speaker 1, 2…" per sentence, and this participant list would be used to name them.

## D29 · Wider spacing between drafts in long sentences

- **Date:** December 4, 2026
- **Context:** each draft re-transcribes the whole sentence from the start, so its cost grows with the sentence length. Measured with the second podcast (10 min, `transcribe_wav --drafts`), drafts re-transcribed about 10 times the length of the recording: 196 s of engine time against 18 s for the final sentences. The system channel alone kept the engine busy 35% of the time.
- **Decision:** a draft every 0.7 s during the first 5 s of a sentence and every 1.5 s after that. The draft still shows the whole sentence.
- **Result:** the engine goes from 35% to 20% of the recording time (42% less work), with the same final sentences.
- **Confirmed live:** with 0.3.0, a 19-minute podcast kept the engine busy 38% of the time (434 s of compute, 1,548 drafts), in line with the estimate made without the app.
- **Rejected:** transcribing only the last few seconds in each draft. It saves about the same in 10 s sentences and forces the draft to be shown truncated ("…and then…").

## D30 · Discard English phantom phrases in Spanish meetings

- **Date:** December 4, 2026
- **Context:** in the three podcast tests, Parakeet returned English filler words in very short fragments with laughter, noise or intro music: "Yeah.", "Hey.", "I then", "Pop in the aid.". In D26 a filler-word filter was rejected because it would delete real answers in English meetings.
- **Decision:** a fragment is discarded only if all three conditions hold:
  - it lasts less than 1.5 s and has 4 words or fewer;
  - it is clearly English: it contains words such as "the", "in" or "yeah", no Spanish ones, and has no accents, ñ or opening punctuation marks (¿ ¡);
  - the rest of the meeting is clearly Spanish: at least 10 Spanish function words, and more than three times as many as English ones.
  - It is checked as each sentence arrives and again at the end, with the whole meeting. That way a phantom at the very start, when the language was not yet known, is also caught.
  - "Okay" does not count as English: it is widely used when speaking Spanish.
- **Result with the four recordings:** it discards "Pop in the aid.", "Hey.", "I then", three "Yeah.", "This gap." and "But you said that.", and keeps every short Spanish sentence ("Tonto.", "Siempre", "Eh.", "Si no."). In an English meeting it discards nothing.

## D31 · Voice separation in pure Rust with the pyannote models

- **Date:** December 4, 2026 (night). The user chose pure Rust over installing `cmake` to use `pyannote-rs`.
- **Decision:** separate the voices of the system channel when the meeting ends, with the same models as `pyannote-rs` (MIT) and the ONNX Runtime we already use. No new tools needed.
  - **Segmentation** (`segmentation-3.0.onnx`, 5.7 MB) in 10 s windows: speech or silence, and which of up to three local speakers is talking in each frame. Turns are cut where the speaker changes or there is silence.
  - **Voice embedding** (`wespeaker_en_voxceleb_CAM++.onnx`, 27.9 MB) of each turn of at least 2 s, computed from the Kaldi fbank. The fbank is rewritten in Rust (`diarization/fbank.rs`) and checked against the `kaldi-native-fbank` code; that crate is precisely the one that needed `cmake`.
  - **Clustering:** hierarchical, by cosine similarity (average linkage, threshold 0.5), instead of the greedy clustering in `pyannote-rs`. Speakers with less than 4 s of speech are merged into the most similar one. If there are participants, their number is used as a cap.
  - Each transcript sentence gets the speaker who talks the most during it.
- **Key finding:** the CAM++ model exported to ONNX only gives reliable embeddings with certain exact input lengths. With 2, 4 or 6 s, different voices come out at ~0.1 similarity; with 2.5, 3 or 7 s they all come out at ~0.9, that is, identical. This is probably due to how its internal pooling in blocks of 100 frames was exported. That is why each turn is split into windows of exactly 2 s and the embeddings are averaged.
- **Results** (`examples/diarize_wav`):
  - Synthetic conversation with three `say` voices (Eddy, Mónica and Grandpa): with a 0.6 threshold, 100% of turns are correct. With 0.5, Eddy and Grandpa merge, two similar synthetic voices (similarity 0.5–0.65); between real people, the measured similarity is ~0.3.
  - The three podcasts: 2 main speakers, host and guest. The book ad, recorded separately, stays with the host, and the host's questions and comments land on the right speaker.
  - Cost: about 7 s per 12 minutes of audio.
- **Limits:**
  - A sentence with two people speaking is attributed entirely to the one who talks the most.
  - The same speaker with very different acoustics (another mic, another room) can come out as two people.
- **Integration into the app (same night):**
  - The two models (35 MB) are downloaded with the transcription ones, but they are optional: if they are missing, recording still works. In Settings → Transcription there is a button to download them and a toggle to turn separation off.
  - When a recording stops, the voices are separated before the automatic notes are generated, so the notes already get "Speaker 1", "Speaker 2"…
  - In each meeting's detail, the "Voices" section lets you name each speaker (with the participant list as suggestions) and separate the voices again. Older meetings show a button to separate their voices.
  - The transcript shows the name or "Speaker N", with one color per speaker. The notes prompt explains that the voices were separated automatically.

## D32 · Note templates per meeting type

- **Date:** December 5, 2026 (early morning). It came from the pending list and from the user's own notes ("skills, instructions, templates… for taking notes, summarizing, FAQs").
- **Decision:** six templates built into the app (`notes/templates.rs`). Each one is just the structure requested from the AI; the common rules (how to read the transcript, who is who, the vocabulary, not making things up) are the same for all of them.

| Template | For |
|---|---|
| Meeting (default) | Summary, decisions, tasks, open questions and topics |
| Daily or check-in | Per person: done, next and blockers; agreements and tasks |
| 1:1 | Topics, feedback, agreements and tasks, and topics for next time |
| Interview | Key points, questions and answers, signals and next steps |
| Talk, class or podcast | Key ideas, notable facts, topics and further reading |
| FAQ | Each question with its answer, and the ones left unanswered |

- They all start with a `# …` title, which is still used as the meeting title.
- **Where it is chosen:** the default template, in Settings → Customize. Each meeting can use a different one from the selector next to "Generate notes"; switching back to the default removes it from `meeting.json`.
- **To decide later:** custom templates written by the user.

## D33 · Ask a meeting

- **Date:** December 5, 2026 (early morning). It came from the user's own notes: avoid copying the transcript and the notes into another chat to ask questions about them.
- **Decision:** an "Ask" tab in each meeting's detail, using the same AI as the notes.
  - The AI receives the transcript (with the separated voices and their names), the notes if there are any, the participants and the previous conversation. The instructions: answer only with what appears there and say so if it is not there, give the `[mm:ss]` timestamp, and keep in mind that the transcript may have errors.
  - Short answers, because they are read in a narrow panel: to the point, no headings and, for broad questions, one line per person or per topic (0.6.2, after one answer took 62 lines).
  - The conversation is saved in `preguntas.json` inside the meeting folder, so it can be resumed, and it can be deleted.
  - With no AI configured, the tab points to Settings.
- **Why inside the app:** with the notes provider already in place, it came almost for free. The alternative, opening Claude Code in the meeting folder, is still an idea for those who want more (reading files, cross-referencing meetings…).
- **Along the way:** participants and voices move to a collapsible section, "People", with a one-line summary ("2 participants · 2 voices (1 unnamed)"), to make room for the notes.

## D34 · See and free up disk space by hand

- **Date:** December 5, 2026 (early morning). Analysis in [research/10-disk-space.md](research/10-disk-space.md): about 220 MB per hour, almost all of it audio.
- **Decision:** for now, by hand only, and without losing anything for good.
  - Settings → Data shows how many meetings there are, how much space they take and how much of it is audio, and how much space the models take.
  - A button moves to the Trash the audio of meetings older than 7, 30 or 90 days, after confirmation. Transcripts and notes are kept.
  - In each meeting, next to the duration, the audio size appears with a link to delete it, also with confirmation. The audio of the meeting being recorded cannot be deleted.
  - Without audio, the voices cannot be separated again; the app says so if you try.
- **To decide:** automatic deletion of the audio after N days, or compression to FLAC (see the analysis).
- **Revisited on December 5, 2026:** it stays manual. To be reviewed again after a couple of months of use.

## D35 · Voice names suggested by the AI

- **Date:** December 5, 2026. It came from a test: the notes AI worked out from context the names of most of the voices, but they only ended up in the text of the notes.
- **Decision:** when generating the notes, the AI also returns, separately, the name it infers for each "Speaker N", only when the context makes it clear.
  - In "People" it appears as a suggestion next to each voice. One click saves it, and there is a button to accept them all.
  - No name is saved that the user has not seen.
- **Rejected:** saving them directly. An AI mistake would carry over into regenerated notes and into "Ask".

## D36 · "Automatic" template by default

- **Date:** December 5, 2026. In a test, with the meeting template, the AI improvised a section per person.
- **Decision:** a new template option, "Automatic", which becomes the default.
  - The AI receives the structures of every template, custom ones included (D37), and uses the one that fits the meeting.
  - The meeting stores which template was used. It can be changed and the notes regenerated, as already possible.
- **Rejected:**
  - Suggesting "Regenerate as Daily" based on the title: one more step and an extra call.
  - Remembering the template of each recurring meeting: it requires knowing which meeting it is, that is, the calendar.
  - Always choosing it by hand.

## D37 · Custom templates in Settings

- **Date:** December 5, 2026.
- **Decision:** in Settings you duplicate a template and edit its name and its structure in a text field. Custom templates appear next to the six built-in ones, in each meeting and in "Automatic".
- **Rejected:** Markdown files in an app folder. They are good for versioning, but less visible.

## D38 · Automatic export to a folder

- **Date:** December 5, 2026.
- **Decision:** in Settings you can choose a folder, for example an Obsidian vault. If a folder is set, the meeting's Markdown is written when the notes are generated and updated when they are regenerated or a voice is renamed. The "Export" button in each meeting stays.

## D39 · Import audio recorded on the phone

- **Date:** December 5, 2026. Analysis in [research/07-mobile.md](research/07-mobile.md).
- **Decision:** "Import audio" in the Mac app. It decodes m4a, mp3 or wav with `symphonia` (pure Rust) and creates a regular meeting, with transcript, separated voices and notes. For in-person meetings, you record with the phone's voice memo app.
  - It shares the transcription-without-recording path with "Re-transcribe" (D40).
- **Rejected for now:** a native mobile app. It is a separate project: full Xcode or Android Studio, verifying the engine on the phone, and distributing it.
- **Done in 0.9.0.** Imported audio is saved as `system.wav` ("Others" channel), so everyone's voices are separated, including the user's, who can then name themselves. The meeting date is the file's date. Opus (used by some Android recorders) is left out: `symphonia` does not decode it.

## D40 · Choosing the transcription model, with Whisper for Catalan

- **Date:** December 5, 2026. Analysis in [research/09-catalan-and-other-models.md](research/09-catalan-and-other-models.md). The user now and then has meetings in Catalan, and Parakeet does not support it.
- **Decision:**
  - **A models section, as in Handy.** You set the languages you use and the app suggests models by language, speed, quality and size. They are downloaded from the app.
  - **Parakeet stays the default.** Whisper is added for Catalan and other languages, and with it the language can be set.
  - **Switch models** before a meeting, and **"Re-transcribe with…"** a meeting already recorded, from its audio. That way it helps even if you forget to switch beforehand.
  - **Live transcription with Whisper too**, even if drafts are more widely spaced.
  - **Whisper through whisper.cpp** (the `whisper-cpp` option of `transcribe-rs`, with Metal), like Handy.
- **Why whisper.cpp:** it uses the Mac's GPU. It is the fastest option, which makes live transcription possible, and Handy already uses it.
- **Changes:** building now needs `cmake` (`brew install cmake`; GitHub runners already include it). Voice separation stays in pure Rust (D31).
- **Verified:** whisper.cpp with Metal builds with the Command Line Tools and `cmake`, without full Xcode.
- **Done in 0.10.0.**
  - A Models section with your languages and, for each model, a grade per language, its speed and its size, like Handy. Catalog: Parakeet v3 and Whisper Large v3 Turbo (recommended), Small and Large v3, in whisper.cpp's `ggml` format.
  - Switching models reloads the engine (not during a recording). With Whisper the language can be pinned.
  - "Re-transcribe with…" in each meeting: it removes the mic echo as in live mode, keeps the previous transcript and separates the voices again.
  - ~~Whisper, for now, only on macOS: on Windows it would also need LLVM.~~ Replaced by D71: it also runs on Windows, on the CPU.
  - Whisper's typical hallucinations on silence ("Subtítulos realizados por la comunidad de Amara.org") and sound tags are removed.
- **Rejected:**
  - Whisper on ONNX, written by us: no `cmake`, but CPU-only, slower, and with the decoding still to write.
  - `whisperfile`: a separate executable, with more downloads and less control.

## D41 · Windows: build on a PC with a guide and a script

- **Date:** December 5, 2026. Analysis in [research/08-windows.md](research/08-windows.md).
- **Decision:** a guide to build on Windows and a script that does it. Someone with Windows builds and tests it on their machine, following [manual-testing.md](manual-testing.md).
  - For now it is not added to the Build workflow and the installer is not signed: SmartScreen will warn the first time.

## D42 · First release: 0.6.2, for testing

- **Date:** December 5, 2026.
- **Decision:** publish 0.6.2 now as a test version, without Apple signing. It is uploaded as a draft with the script (D24); the user tests the `.dmg` and then it is published as a prerelease. (Since D79, releases are regular releases.)

## D43 · MIT license

- **Date:** December 5, 2026.
- **Decision:** MIT license in the name of SepiaTB, the same as Handy and Meetily. The `LICENSE` file is added now, even though the repository is still private.

## D44 · Per-app audio: not for now

- **Date:** December 5, 2026. Analysis in [research/12-per-app-audio.md](research/12-per-app-audio.md).
- **Decision:** we keep recording all of the system audio. Including or excluding apps is possible (the Core Audio tap that `cpal` creates accepts a list of processes), but it is left for later.
- **Why:** medium effort, a fork of `cpal` to maintain and a second tap so echo cancellation does not break, for a case that is not a problem for now.

## D45 · Public repository, updates and download page: later

- **Date:** December 5, 2026. Analysis in [research/13-updates-and-downloads.md](research/13-updates-and-downloads.md).
- **Decision:** the goal is for this repository to be public and open source (MIT, D43), with in-app updates (Tauri's `updater` plugin on top of GitHub releases) and a download page on GitHub Pages. But not yet: only once the app is more advanced, better tested and security-reviewed.
  - Meanwhile, the repository stays private and the download page is developed locally, unpublished.
- **Rejected:** a public repository just for downloads. We will go straight to making the code public.
- **Done:** the page lives in `landing/` (static HTML and CSS with Vite; `npm run landing`). It uses the README screenshots and, when GitHub responds, links straight to the `.dmg` of the latest release.

## D46 · Redesign with a sidebar, using Handy as the reference

- **Date:** December 5, 2026. Analysis in [research/14-look-and-feel.md](research/14-look-and-feel.md).
- **Decision:**
  - A somewhat wider window (about 760 × 600) with a sidebar: Recording, Meetings, Models, Settings and About. When the window is narrow, the sidebar shrinks to icons.
  - Settings laid out in rows with ⓘ, grouped into cards with uppercase titles.
  - Meeting detail with one primary button and the rest of the actions as icons.
  - Our own accent color and a bottom bar with the active model and the version.
  - It comes after 0.7.0, and starts with a clickable mockup on the mock core, to fine-tune it before bringing it into the app.
- **Rejected:** keeping the narrow window with tabs and only polishing the style.
- **Done in 0.8.0.** No separate mockup: the window itself running on the mock core (`npm run dev`) served as the mockup. The "Models" section will come with D40.

## D47 · Code, documentation and commits in English

- **Date:** December 5, 2026. To prepare for opening the repository (D45).
- **Decision:** code and comments, documentation, CLAUDE.md, commit messages, CHANGELOG and release notes in English. `README.md` in English, with `README.es.md` (and other languages if wanted). Git history is not rewritten.
  - Everyone can talk to their assistant in whatever language they like; what stays in the repository is in English.
  - It is done in one go, in phase 0 of the roadmap, so languages do not get mixed. Until then, new work stays in Spanish.
- **Replaces** the language rule in CLAUDE.md ("everything in Spanish") once phase 0 is finished.
- **Done in phase 0.1** (branch `english`):
  - Docs, file names (`decisions.md`, `roadmap.md`, `research/`…), comments, logs, test names, developer CLI flags (`--dry-run`, `--threshold`…), scripts, workflows, CHANGELOG and the landing page are in English. Commits follow Conventional Commits in English.
  - Still Spanish until phase 0.3 (D48): what the user sees in the app (UI text, errors the core returns to the window, tray menu), AI prompts and mock data. On-disk names (`preguntas.json`, `diarizacion/`…) stay until the rename (D49).
  - Translated in parallel by one agent per group of files, each checked by a second agent against the Spanish original.

## D48 · UI in English and Spanish

- **Date:** December 5, 2026.
- **Decision:** UI texts move to translation files. English and Spanish; the app uses the system language and it can be changed in Settings, like Handy. Adding a language means adding a file.
  - While translating, the "Meetings" texts are made more general, because there will be quick notes and videos (for example, "Transcripts"). The code and the data folder do not change until the new name (D49).
- **Done in phase 0.3** (branch `i18n`), as described in D57.

## D49 · The new name, once the app is mature

- **Date:** December 5, 2026.
- **Decision:** we keep meeting-notes, which falls short. The name will be worked out once it is clear what the app gets used for, and changed before the repository goes public. Renaming changes the identifier and the data folder: it will have to be migrated.

## D50 · Quick notes

- **Date:** December 5, 2026. To capture a specific moment (a brainstorm, some feedback, an explanation) without recording the whole meeting.
- **Decision:** a button and a shortcut record the mic and the system until stopped, and turn the recording into a note: the transcript and, optionally, AI bullet points. Notes go in their own list, like Apple Notes, to copy or look them up.
  - If a recording is already running, the note takes that fragment from its transcript.

## D51 · AI connectors

- **Date:** December 5, 2026. The providers UI is not the best, and we want more providers.
- **Decision:** notes providers become declarative connectors. Each one states its type (command line or API), what it needs (key, URL, model, reasoning level) and which models it offers, and the UI is built from that. Adding one does not touch the others.
  - First new connectors: **Codex CLI** and **Antigravity (agy)**, alongside the existing ones.
  - Each connector lets you choose the model and the reasoning level, with a default that works well. For Claude Code: **Sonnet with low reasoning**, which is faster; for an important meeting, you regenerate with another model.
  - How it is built: D59.

## D52 · Transcribe from a URL (YouTube and other sites)

- **Date:** December 5, 2026. To use the tool with videos too: transcribe, summarize, take notes and ask questions.
- **Decision:** "Import" also accepts a URL. The app fetches the audio with **yt-dlp**, which is downloaded the first time, like the models (the official executable, no Python), and kept up to date. It works for YouTube, Vimeo, podcasts and hundreds of sites. From there it continues like "Import audio" (D39).
  - Downloading content is the user's responsibility, under each site's terms.
  - How it is built: D58.

## D53 · Workflows as Claude Code skills

- **Date:** December 5, 2026. So that versioning, changelog, building, tests, releases and documentation are always done the same way, from any computer and without prior context.
- **Decision:** one skill per workflow in `.claude/skills/`, which explains the steps and calls the existing scripts (`version.mjs`, `release.mjs`, `screenshots.mjs`…).
- **Done in phase 0.2**: `checks`, `docs-update`, `feature-branch`, `version-batch` and `release`, plus `release-notes.sh`, which combines the CHANGELOG sections since the last published release. Changes that do not touch the app (docs, skills, CI) do not bump the version: they go out with the next batch.

## D54 · Building: an index and one guide per system

- **Date:** December 5, 2026.
- **Decision:** `building.md` becomes an index that links to one guide per system (Mac, Windows and, later, Linux) and to the releasing guide.

## D55 · Linux, later

- **Date:** December 5, 2026.
- **Decision:** Mac and Windows for now. Tauri builds on Linux, but it has not been verified that `cpal` captures the system audio there (PipeWire or PulseAudio).

## D56 · Parallel work: one branch and PR per feature

- **Date:** December 5, 2026. To move faster on features that do not depend on each other.
- **Decision:** each feature goes in its own branch and worktree (one Claude session per track), with its own PR on GitHub. The version is bumped on merge, so `main` always builds and it is clear what goes into each version. Dependencies between features are listed in the roadmap.

## D57 · Translations with i18next, shared by the window and the core

- **Date:** December 5, 2026. How D48 is built.
- **Decision:**
  - **Library:** `i18next` with `react-i18next`, the same as Handy. One JSON file per language in `src/i18n/locales/` (`en.json`, `es.json`), loaded with `import.meta.glob`, so adding a language means adding a file (plus one line in the core, see below). The keys are typed from `en.json`, and a test checks that every file has the same keys, `{{variables}}` and tags as English, and the plural forms its language needs. English is the fallback.
  - **Language:** the `appLanguage` setting, empty by default, which means the system's: the first of the system's preferred languages that the app has, or English. The core resolves it (`sys-locale`) and passes it to the window in `get_app_info` (`systemLanguage`), so the window and the menu agree. Settings → General has an "App language" selector, as Handy does; the window switches right away and the core when it saves.
  - **Core:** `i18n.rs` builds the same JSON files into the binary and translates with `tr!("key", name = value)`. It covers the menu bar menu, the default title of new recordings ("Recording 2026-12-04 10:00", "Grabación del 04/12/2026 10:00"; old "Reunión del …" titles are still recognized so the notes can rename them), the provider messages ("Test connection") and every error and warning that reaches the window.
  - **The AI writes in the app language:** notes, live notes and answers. ~~The prompts and the templates are still in Spanish; when the language is not Spanish, the prompt asks the AI to translate the section titles too.~~ Replaced by D62: the prompts are in English and the templates come in the app language. Writing in the meeting's language is a suggestion in the instructions field ("Write the notes in the language of the recording"), because Parakeet does not tell which language it heard.
  - **"Transcripts":** the "Meetings" section and its texts become "Transcripts" / "Transcripciones" in the UI (D48), because the list also holds imported audio and, later, videos (D52). Quick notes (D50) will have their own list. The code, the commands and the data folder still say "meetings" (D49).
  - **Built-in template and model names** are translated in the window by their id (`templates.<id>`, `speechModels.<id>`); ~~the core keeps the Spanish ones, which the prompts use.~~ Replaced by D62: the names and structures come from the locale files in the core too.
  - **Tests** run in English (`src/test/setup.ts`), and some switch to Spanish to check the change. The README screenshots come out in each README's language (`node scripts/screenshots.mjs`, `docs/images/es/` for Spanish), with sample data in that language in the mock core.
- **Rejected:**
  - A small typed hook of our own: no dependencies, but plurals, interpolation and text with embedded components (`<Trans>`) would have to be rewritten, and translation tools already read i18next's JSON.
  - TypeScript translation files: the compiler would check the keys, but the core could not read them; a test checks the JSON files instead.
  - Separate files for the core's texts: two files per language.
- **Pending** (in the roadmap): ~~English prompts and templates~~ (done, D62), ~~and the exported Markdown and the transcript sent to the AI, which still say "## Transcripción" and "Yo"/"Otros"/"Persona N"~~ (done, D78 and D79, #12).

## D58 · Import from a URL: how yt-dlp is fetched and run (how D52 is built)

- **Date:** December 5, 2026.
- **Decision:**
  - **The tool.** The official standalone executable from the [yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases): `yt-dlp_macos` on macOS, `yt-dlp.exe` (`yt-dlp_arm64.exe` on ARM) on Windows, no Python. Linux has no build for now (D55): importing from a URL answers that it is not available. It is downloaded the first time the user imports a URL (about 37 MB), into `<app data>/models/yt-dlp/`, with the progress in the import's own event.
  - **Checked before it is used.** The `SHA2-256SUMS` file of the same release (lines of `<sha256>  <asset name>`) gives the expected hash. The file is downloaded as `.part`, hashed while it is written, and renamed and made executable only if it matches; otherwise it is discarded. This protects against a corrupt or truncated download. The `SHA2-256SUMS.sig` signature is not checked, so a compromised release would not be noticed. **Added later (after the security review):** the checksums are used only if their `SHA2-256SUMS.sig` is a valid signature by yt-dlp's release signing key (RSA 4096, fingerprint `AC0C BBE6 848D 6A87 3464 AF4E 57CF 6593 3B5A 7581`), which is embedded in the app; otherwise nothing is installed. `openpgp.rs` reads the packets of that one format (a v4 RSA signature over a binary document) and the `rsa` crate (0.10) does the arithmetic. The `pgp` crate was tried first, but it adds about 90 crates, including old versions of `rsa`, `crypto-bigint` and `curve25519-dalek` that `cargo audit` reports.
  - **Kept up to date.** Once a week, when it is used, the hash of the installed file is compared with the one in the latest release; if it differs, the new one is downloaded and verified. No GitHub API and no version parsing. If the check fails (no network), the installed one is used. The check is marked by the modification time of `yt-dlp/checked`. Sites change often and yt-dlp is updated to follow them, so a stale copy is the usual reason for an import to fail.
    - **Added later (S25):** a download that matches the signed checksums is installed only if the version it reports (`--version`) is not older than the installed one; on a first install, or when the installed version cannot be read, it must be at least a minimum built into the app (`MIN_VERSION`, raised on purpose). Otherwise the installed one is kept and the log says why, or, with nothing installed, the user gets an error. The version comes from the verified executable itself, because the signed checksums do not bind the executable to a release tag. This replaces 'no version parsing' for updates; the check still uses no GitHub API.
  - **The download.** In a scratch folder in the system's temp folder, removed afterwards (also on errors). Best stereo AAC-LC (m4a) or mp3 stream, which `symphonia` decodes, and no post-processing, since it would need ffmpeg. The selector excludes what `symphonia` cannot read and yt-dlp would otherwise pick as "the best audio": 5.1 AAC ("aac too complex" in a real test with YouTube) and HE-AAC. If a site has no audio-only stream, a small mp4 stands in. Opus and webm are not decoded (D39). Added in 0.15.1, after a real test with TED: as a last resort, the smallest mp4 served as a plain file over HTTP, even when the site does not say its codecs, because TED's only audio-only streams are HLS in MPEG-TS segments, which `symphonia` cannot read. A whole video weighs more than its audio (about 27 MB for a 3-minute talk), but it decodes with no ffmpeg.
  - **Then it is "Import audio".** The same decoding, transcription, voices and notes (D39). The audio is saved as `system.wav` like any import and the downloaded file is discarded.
  - **What the meeting gets from the video.** The title comes from the `.info.json` that yt-dlp writes (`--write-info-json`), cleaned of control characters and cut at 200 characters; the date is the video's publication time (`timestamp`, else `upload_date`, else now), which is the recording's date as far as the site knows; the address goes in `meeting.json` as `sourceUrl`, the detail view shows it as a link, and the exported Markdown has ~~`fuente: "<url>"` in the front matter (the Spanish key, as `titulo` and `fecha`, until the format is decided with the rename, D57)~~ `source: "<url>"` in the front matter since D78. So a video from years ago sits where it belongs by date; the window opens it as soon as it is ready. Added in 0.16.0: a link straight to a file (yt-dlp says `"direct": true`) takes no title from yt-dlp, because it is only the file name (`narraciones_02_various_64kb` in a real test); the meeting keeps the default title and the notes replace it, as with an imported file.
  - **Progress.** `import-progress` has two new stages, `preparing` (fetching or updating yt-dlp) and `downloading` (the audio, from yt-dlp's own progress template), before `decoding` and `transcribing`.
  - **Security.** All the network work is in the core (the window's CSP and capabilities stay narrow). Only `http(s)` URLs with a host, no spaces or control characters, no credentials and at most 2048 characters. yt-dlp is started directly, never through a shell, with a fixed list of arguments (`--ignore-config`, `--no-plugin-dirs`, `--no-exec`, `--no-cache-dir`, `--no-update`, `--no-playlist` and `--playlist-items 1`, `--max-filesize 2G`, `--socket-timeout 30`) and the normalized URL as the only user value, after `--`, so it can never be read as an option. The output goes to `-P <scratch folder>` with the fixed name `audio.<ext>`, so no file name comes from the site. Imports run one at a time, as with audio files.
  - **Responsibility.** Downloading content is the user's responsibility, under each site's terms. The window says so next to the field, the README and the FAQ too.
- **Rejected:**
  - Asking the user to install yt-dlp (`brew`, `pip`): the app has to work alone.
  - Bundling yt-dlp in the app: sites change every few weeks and the app would be outdated with each release.
  - Converting with ffmpeg (for example `-x --audio-format`): the user has none.
  - Checking the latest version with the GitHub API: rate-limited and it needs parsing; comparing hashes needs neither.
- **Not verified here:** Windows (`yt-dlp.exe`) was not run, and sites other than YouTube were not tried.
- **Changed on December 5, 2026 (user's decision):** the transcript is dated when it is imported, not when the video was published, so it appears at the top of the list like any new recording. The title and the address still come from the video.

## D59 · Quick notes are meetings of kind `note` (builds D50)

- **Date:** December 5, 2026. How D50 is built.
- **Decision:** a quick note is stored as a meeting, in the same folder and with the same files, with a new `kind` in `meeting.json`: `meeting` (the default, also for folders without the field), `import` (imported audio) or `note`. A note taken from a recording also has `sourceMeetingId`. Transcripts, export, search, "Ask", delete, the folder and the automatic export to a folder keep working on notes because they are the same code. The window filters by `kind`: **Transcripts** shows `meeting` and `import`, and the new **Notes** section in the sidebar shows `note`, with the same list and the same detail view (a note has no participants, voices or templates).
  - **Button and shortcut:** one action that depends on the state, in the Recording view and the Notes list, in the menu bar menu (Quick note, and a Recent notes submenu) and with the global shortcut **Ctrl+⌥+K**. Not Q, which is the natural letter: Ctrl+Alt+Q is AltGr+Q, which types "@" on some Windows keyboards (Spanish, German).
    - *Nothing recording:* it starts a recording of its own (`kind: note`, the same `RecordingSession`, mic and system audio, echo cancellation and both WAVs), without live notes. Pressing again stops it and saves the note.
    - *A meeting is recording:* it does not start a second capture (the engine and the devices are shared, and there is one recording at a time). The first press marks the start (`quick_mark`, in the clock of the transcript), the second saves as a note the sentences that overlap `start..end`, shifted to start at 0, without echo. It waits 1.5 s before cutting, so the sentence being said when the button is pressed becomes final. The recording keeps its whole transcript. If the recording ends with the note still open, the note takes everything up to the end. A fragment has no audio. A fragment without speech is an error, not an empty note. The mark can be cancelled.
  - **The note:** its default title is "Quick note <date>". If AI notes are on, it gets a cleanup of its own, without the meeting templates: a title (which replaces the default one) and 3 to 8 bullet points in the app language, fixing transcription errors and using the vocabulary, with the same provider as the notes. It does not wait for "Generate notes after each recording" (`autoNotes`): a note is for reading right away. "Clean up with AI" and "Clean up again" do it by hand. It skips the voice separation: it is short, and the voices model needs longer audio. Without AI notes, the note is its transcript and the copy button copies it.
  - **The list** shows each note's title, date and a preview: its first bullets or, with no notes, the start of the transcript.
- **Why:**
  - Reuse: the alternative of a second store (`notes/<id>/`) would duplicate listing, search, export, "Ask", deletion, disk space and the automatic export, for a note that has the same files as a meeting.
  - A single recording at a time keeps the audio pipeline untouched: no second capture, no second echo canceller and no second use of the engine.
  - On disk nothing is renamed (D49): there is one new field with a default, so older folders and older versions of the app read each other's files, apart from not knowing which ones are notes.
- **Rejected:**
  - Cutting the fragment out of the WAVs of the recording (so the note could be re-transcribed): the WAVs are open and being written; the sentences it copies are already transcribed.
  - Recording a note while a meeting is recording as two independent captures: two microphone streams and two engines for a few seconds of speech.
  - A `Meeting`/`Note` split in the API (new commands to list notes): the window filters, and every command already takes the id.
- **Pending:** the real capture test (the quick note with the microphone and the system audio) is in [manual-testing.md](manual-testing.md).

## D60 · AI connectors: a registry the window is built from (how D51 is built)

- **Date:** December 5, 2026.
- **Decision:**
  - **A registry.** `notes/providers.rs` has `CONNECTORS`, a list where each connector declares its `id`, its kind (`cli` or `http`), its fields and how it runs. The fields are an API key (kept in the Keychain, one account per key), a base URL (with well-known servers as presets), a model (with suggestions) and a reasoning level (with its levels), each with a default. A field left empty in the settings uses the default. Adding a connector is one entry plus, for a program, one `CliSpec`; the others and the window are not touched.
  - **Built from the description.** `list_connectors` sends the registry to the window, which draws a list grouped by kind (command line, API and servers) and, under the chosen one, only the fields it declares, with "Test connection", a model picker and a reasoning picker. The names and descriptions are translation keys (`connectors.<id>.name`, `.description`, `.install`).
  - **Settings.** `notesProvider` is the connector's id and `connectors.<id>` holds `baseUrl`, `model` and `reasoning`. Settings version 2 moves the old `anthropicModel`, `localBaseUrl`, `localModel`, `openaiBaseUrl` and `openaiModel` into it, so whoever had a provider, a server or a model keeps it; the keys were already in the Keychain under the same accounts. `get_secrets_status` and `set_secret` work by account, and only the accounts of the registry can be written.
  - **Connectors.**
    - Claude Code (`claude -p`): `--model` (default `sonnet`; `opus`, `haiku` or a full name) and `--effort` (`low` by default, up to `max`), as in `claude --help`. The prompt goes through stdin.
    - Codex (`codex exec -`): `--model` (empty: Codex's own) and `-c model_reasoning_effort="<level>"` (`low` by default). It cannot list its models, so the model is a text field. Changed in 0.16.0: `codex debug models` prints the model catalog as JSON without spending tokens, so "Test connection" lists the models Codex shows in its own picker (`visibility: "list"`), in its order, and the model is a dropdown as for Antigravity. The command is under `debug`, so it may change: if it fails, the check warns and the text field is still there.
    - Antigravity (`agy`): `--model` and `--effort` (`low` by default). `agy models` lists the models with the level as a suffix (`claude-sonnet-5-5-low`), which `--model` refuses together with `--effort`, so the picker lists them without it. `-p` wants the prompt as an argument, which a long transcript could overflow, so it goes to stdin as a `stream-json` message (`{"event":"user","message":{"content":…}}`) and the answer is the `result` event.
    - Claude API (default `claude-opus-5-5`, reasoning `medium`) and local model, Gemini, OpenRouter, Groq and OpenAI as before. The "other service" connector now requires its key to run, as its check already did; a server with no key is the "local model" connector with another URL.
  - **Reasoning only where it is understood.** The OpenAI-compatible connectors have no reasoning field: servers differ and some reject unknown parameters.
  - **Arguments are never free text.** The model and the level of a program must be plain tokens (letters, digits and `. _ : / @ + -`, not starting with `-`), checked when saving and again before running, because `settings.json` can be edited by hand. The program gets its arguments as they are (`"$@"` in the login shell), with no quoting.
- **Rejected:**
  - A trait with one implementation per provider: the programs differ only in arguments, input and output, so a declarative `CliSpec` is shorter and easier to test.
  - Keeping one field per provider in `Settings`: each new connector would touch the type, the migration, the window and the mock.


## D61 · Pinned and verified model downloads; the export dialog in the core (security review S7 and S3)

- **Date:** December 5, 2026.
- **Decision:**
  - **Models.** Every file in the catalog (`models.rs`) has a fixed source (a Hugging Face commit, a GitHub commit for Silero, the `v0.1.0` release tag for the voice models) and its SHA-256. The download computes the hash while writing the `.part`, renames it only if it matches and otherwise deletes it with the translated error `errors.downloadHash`. The revisions and hashes are in [15-security-review.md](research/15-security-review.md) (S7). Updating a model is a deliberate change of revision and hashes.
  - **Installed files.** A file already present with the right size counts as installed, without hashing it again (status is read often and the encoder is 650 MB). The copies on the developer's Mac matched the pinned hashes.
  - **Export.** `export_meeting(id)` opens the save dialog from Rust, proposes the same name as before and returns the path or `null`. `check_export_path` stays as a second line of defence. `dialog:allow-save` is removed from the window's capability.
- **Why:** a branch or a release asset can change after the fact, and the models are parsed by native code. And a compromised window should not choose where the app writes.
- **Rejected:**
  - Hashing the installed files on every start: slow for little gain, since the threat is the download.
  - Bundling the models in the app: 650 MB or more per release.
  - Trusting a Hugging Face `ETag` instead of a hash in the catalog: it would move with the repository.

## D62 · Prompts in English, templates in the app language (finishes D57)

- **Date:** December 5, 2026.
- **Decision:**
  - **The prompts are in English**, the single source (`notes/prompts.rs`): final notes, live notes, Ask, quick notes, voice names and the automatic template. They say "write in {language}" with the language's English name (Spanish, English, Catalan…). ~~The part of the transcript the AI reads keeps its labels.~~ Its labels are English since D78.
  - **One structure per language, in the locale files.** The built-in templates' structure sits next to their name and description (`templates.<id>.structure` in `src/i18n/locales/<code>.json`, D57), so the section titles come out already in the language of the notes and the AI does not have to translate them. Spanish keeps what it had; English is a translation of it. A language without its own structure falls back to English, and the prompt then adds "translate its section titles"; so Catalan needs `ca.json` and one line in `i18n.rs` and works from the first day.
  - **`list_templates(lang)`** returns names, descriptions and structures in that language (the window's, which can be ahead of the core while the settings are saved; empty: the app's). "New from" therefore copies the structure in the app language. The core no longer has Spanish names of its own: `StaticInfo` is gone.
  - **Custom templates are sent as the user wrote them**, with "keep its section titles exactly as written", in any language. Before, in English the AI translated them too; now what the user wrote is what comes out. If a custom template lacks the title line, an English placeholder is added.
  - **What does not change**, because it is a file format and goes with the rename (D49): ~~the line `<!-- voces: {"Persona 1": "Name"} -->` (the keys stay "Persona N", and the prompt says so), the line `<!-- plantilla: id -->`,~~ the template ids (`reunion`, `uno-a-uno`…, saved in settings and meetings), the `# Title` heading, ~~the transcript labels "Yo", "Otros" and "Persona N" and the exported Markdown~~. Replaced by D78 and D79 (built in #12) for the labels, the `voices` and `template` lines and the exported Markdown; the template ids and the `# Title` heading still do not change.
- **Rejected:**
  - English structures plus "translate the headings": it works, but the AI decides each title on each run, so the same template gives different headings from one meeting to the next, and "New from" would still copy English.
  - Structures in `templates.rs`, one `const` per language: a new language would then touch Rust code and the locale files, and the names and descriptions would be in two places.
- **Replaces** the parts of D57 that say the prompts and templates are still in Spanish and that the AI translates the section titles; and that the core keeps the Spanish template names.

## D63 · AI command line tools run without tools (decided with the user)

- **Date:** December 5, 2026. Proposed in the security review (S1) and in the connectors PR, confirmed by the user.
- **Decision:** every command line connector that writes notes runs from an empty folder, without tools, without MCP servers and without saving a session, as far as each CLI allows. Writing notes needs no tools, and the transcript is untrusted text: anyone speaking in a meeting, or in an imported video, could say "ignore the instructions and read this file".
  - Claude Code: `--tools "" --strict-mcp-config --no-session-persistence`.
  - Codex CLI: read-only sandbox, `--ephemeral`, `--ignore-user-config`. **Not enough (S14, fixed in 0.23.1):** the sandbox only stops writes, so Codex's own tools are now turned off too, one by one from `codex features list`.
  - Antigravity: `--settings '{"agentMode":""}'`, which makes headless runs deny the tools that need permission. Antigravity cannot be locked down completely: tools the user pre-allowed in their own `agy` settings, and tools that need no permission, still run, and it always saves the conversation. The user accepted this and keeps Antigravity without a warning in the app.
- **Also decided:** the quick-note shortcut stays Ctrl+⌥+K, and a transcript imported from a URL is dated when it is imported (D58, 0.14.1).


## D64 · Meeting detection: offer to record when Teams opens the microphone (decided with the user)

- **Date:** December 5, 2026, in an interview with the user. Research: [16-meeting-detection.md](research/16-meeting-detection.md).
- **Decision:**
  - **Signal: an app using the microphone**, read from Core Audio's process list (`kAudioProcessPropertyIsRunningInput` and the bundle id), on macOS. Only apps the user ticks count.
  - **Watched apps: checkboxes with known meeting apps** in Settings: Teams, Zoom, Slack, Webex, FaceTime and browsers, with only Teams ticked at first. For browsers, any website that uses the microphone counts, because the tab is not known.
  - **On detection, it offers; it never records on its own.** A small panel of its own under the menu bar icon says the user seems to be in a Teams meeting, with "Record" and "Not now". It hides on its own after a while, and it is excluded from screen sharing. Unlike a macOS notification, it still shows during screen sharing and with a Focus mode on. "Not now" lasts until that app lets go of the microphone.
  - **On the end of the call, it stops on its own** about 20 seconds after the app lets go of the microphone, so a brief cut does not stop it. The same panel says the recording will stop and offers "Keep recording". This also applies to a recording started by hand, if a watched app was in a call while it ran. A recording with no call (an in-person meeting) never stops on its own.
  - **Off by default:** it is turned on in Settings.
  - **No calendar:** the user is not interested. Title, attendees and the template keep working as now.
- **Rejected:**
  - Recording as soon as a call is detected: it could record calls the user did not want.
  - A macOS notification: macOS hides it while you share your screen or have a Focus mode on, which is exactly during meetings.
  - Asking before stopping: the notes would wait until the user answers, and a forgotten recording keeps going.
  - Watching every app that uses the microphone: dictation, voice messages and browser tabs would all count.
  - `kAudioDevicePropertyDeviceIsRunningSomewhere`: it only says that someone uses the microphone, which includes this app while it records.
- ~~**Later:** Windows, with WASAPI audio sessions (D41).~~ Done, see below.
- **Built in 0.17.0** (`src-tauri/src/detection/`): the microphone is checked every 1.5 s; a call is confirmed after 3 s on it and over 20 s after the app lets go; the offer hides after a minute without an answer, which counts as "Not now"; recording or stopping by hand during a call also answers the offer. The panel is a page of its own (`panel.html`).
- **Built for Windows** (`src-tauri/src/detection/wasapi.rs`): the active audio sessions of every active capture endpoint (WASAPI), each process named by its executable and matched by prefix (`ms-teams.exe`); a Microsoft Edge WebView2 process counts as the app that started it. Same rules and timings; FaceTime is not offered; the panel goes next to the tray icon (over it when the taskbar is at the bottom of the screen) and does not take the focus.

## D65 · Builds for macOS, Windows and Linux in GitHub Actions, ready before going public (changes D24, D41 and D55; decided with the user)

- **Date:** December 5, 2026, from the user's notes of the evening. Research: [17-ideas-from-handy-and-forks.md](research/17-ideas-from-handy-and-forks.md).
- **Decision:**
  - The Build and Release workflows build **macOS, Windows and Linux** in a matrix, as Handy does, and the release puts every installer in the draft. They are started by hand, as now (D23).
  - **They are not run while the repository is private**, so they spend no Actions minutes. When it goes public (D45), where minutes are free, running and fixing them is one of the first things to do.
  - Until then, macOS releases keep being made from the Mac (D24) and Windows can still be built on a PC (D41).
  - Linux joins the build even though system audio capture there has not been checked yet (D55): the build being ready does not mean Linux is supported.
- **Why:** the user does not want to depend on other computers to build each system, and wants the workflows ready so they can be tried as soon as the repository is public. The cost question comes later.
- **Rejected:** building only Windows in Actions now. It would spend minutes while the repository is private, and the user prefers to have every system ready and run them all once it is public.
- **Also decided:** laughter detection is dropped (December 5, evening). It would complicate the core for little gain, in the user's words.

## D66 · The notes know what the transcript is (extends D36)

- **Date:** December 5, 2026, from the user's notes of the evening: "first we should analyze what the transcript is about and which structure fits best".
- **Context:** the prompts called everything a meeting ("You are an assistant that writes the notes of a meeting", "Meeting: <title>"), and a YouTube video's transcript looks like a call ("Otros: …"). So "Automatic" gave a YouTube class the Meeting structure, with decisions and tasks, although "Talk, class or podcast" exists.
- **Decision:**
  - The notes and Ask prompts say what the transcript is: a recording made with the app (usually a call, with "Yo" and "Otros"), an imported file (everyone under "Otros", the user included), or the audio of a video or podcast imported from a site, which is not a meeting the user attended. The user message starts with `Title`, `Source` (the URL, for imports) and `Date`.
  - "Automatic" first decides what kind of content it is, then picks the template; it does not use a meeting template for something that is not a meeting, and falls back to `reunion` for a meeting and `charla` for anything else.
  - A person the AI names from context is written one way everywhere: ~~`Name (Persona N)`~~ `Name (Person N)`, with the app's word for "Person N", since D78 and D79.
- **Tried** with Antigravity on test transcripts: a YouTube explainer now gets `charla` (summary, key ideas, data and examples, topics, further reading), and a daily still gets `daily`.
- **Still to decide with the user:** more templates for content that is not a meeting (item 2 of December 5, evening, in the roadmap).

## D67 · What the user approved on December 5 by merging pull requests

- **Date:** December 5, 2026. Built while the user was away, each in its own pull request, and merged by the user's decision after a short summary of each (released in 0.20.0).
- **Decision:**
  - **Transcript actions next to what they change** (#14, option A of the proposal): the header keeps Copy, Export (and Subtitles), Folder and Delete; the template and "Regenerate notes" sit under the Notes tab; "Re-transcribe", with an audio icon, is in the Transcript tab.
  - **Templates for content that is not a meeting** (#15, extends D66): Class or training, Podcast or conversation, Voice memo, and Talk or presentation, which narrows the old "Talk, class or podcast" and keeps its id.
  - **yt-dlp's signature is checked** (#16, completes D58): its checksums are used only if signed by yt-dlp's key, which the app embeds. A minimal check with `rsa` 0.10, not the `pgp` crate, which adds about 90 crates with three `cargo audit` advisories.
  - **The microphone can be chosen**, by device name; if it is not connected, the system's default is recorded and the recording says so.
  - **Subtitles**: `.srt` or `.vtt`, in cues of at most two lines of 42 characters.
  - **Command-line actions for Shortcuts, Raycast or scripts**: `--toggle-recording` and the like. **No URL scheme**, because any web page could open one and start a recording.
  - **Community files** for when the repository is public: CONTRIBUTING, SECURITY, code of conduct and templates. The GitHub About and topics wait for the new name (D49).
  - **CLI connectors are also looked for where npm under nvm, Volta or Bun put them**.
  - **Corrections fix the transcript itself**: one `wrong = right` per line, applied to new recordings, imports and re-transcriptions; the vocabulary (D18) still only helps the AI.

## D68 · Going public: the account, the languages and a clean history (decided with the user)

- **Date:** December 5, 2026 (night).
- **Decision:**
  - **The repository stays in the personal account** (SepiaTB), as since D19; it does not move to an organization.
  - **The README and the landing page in English, Spanish and Catalan**, English by default, with a language switch. The app is already in the three languages (D57).
  - **GitHub Discussions stay off** for now.
  - **Nothing from the user's local tests** in the repository or on GitHub: no real names (not even misspelled, not even as examples), no quotes from transcripts, no titles or topics of what was imported, no counts about real meetings, no hardware. Examples are invented. Done on December 5: the files were fixed, the history was rewritten with `git filter-repo` (contents and commit messages, every branch and tag) and force-pushed, and the PR descriptions were edited.
  - **The authors' email addresses come out of the history too**, in one more rewrite.
  - **The name** (D49) will be in English or in an old language, not in Spanish.
- **Still exposed after the rewrite:** GitHub keeps the old commits reachable from the pull requests (`refs/pull/*`), which we cannot rewrite. Before going public, either GitHub Support removes them, or the rewritten history is published as a new repository, which fits the new name and starts without the old pull requests.
- **For whoever has a clone:** the history changed, so it has to be cloned again.
- **Done on December 6:** the authors' email addresses were rewritten to their GitHub no-reply addresses, and the history went to a new `SepiaTB/nokoe` without the old pull requests.

## D69 · The documentation for going public (decided with the user)

- **Date:** December 5, 2026 (night).
- **Context:** the docs grew with the project: the roadmap had become a day-by-day log, mostly of finished work, and `docs/conversations/` held summaries of the sessions with Claude that built the app. Someone arriving at the public repository would not know where to start.
- **Decision:**
  - **A short roadmap:** where the app stands, what is left before going public, next, later and not planned. What shipped is in the CHANGELOG and why in this file; the old versions of the roadmap stay in the git history.
  - **The conversation summaries are removed.** What mattered in them is already in the decisions, the research and the CHANGELOG.
  - **An index, `docs/README.md`,** lists every document by who it is for: using the app, contributing, the project and the research. It replaces the table that was at the end of `development.md`.
  - **The folders stay as they are.** With about fifteen documents an index is enough, and moving them into subfolders would break links from the code, the skills and CLAUDE.md for little gain. The root already has the usual layout of an open source project.
- **Rejected:** grouping the docs into subfolders by audience (`docs/user/`, `docs/development/`…), for the reason above.

## D70 · The name: Nekoe (decided with the user; settles D49)

**Replaced by D72** (Nokoe).

- **Date:** December 5, 2026 (night).
- **Status:** chosen for now. The user is still thinking it over, so the rename is mapped ([renaming.md](renaming.md)) and its code part waits on the `rename` branch; nothing changes on `main` until the name is final.
- **Decision:** the app will be called **Nekoe**, from Japanese *neko* (cat) and *koe* (voice), which share the "ko": a cat that listens. It is a pun, not a Japanese word.
- **Why:**
  - Nothing found with the name on GitHub, the App Store or the web, in this field or any other; nekoe.app, nekoe.dev and nekoe.io were available, and so was the Homebrew name.
  - Short, easy to say in English, Spanish and Catalan, and with the geeky, Japanese feel the user wanted.
  - A cat gives the logo and the look something to work with. Rita Skeeter's Quick-Quotes Quill from Harry Potter, which writes as people speak, can be a nod in the logo (a cat with a quill), never in the name.
- **What follows:** the rename (the bundle identifier, the data folder with a migration, the repository as `SepiaTB/nekoe`, since `github.com/nekoe` is someone's account, the texts and the READMEs) and then the logo. Registering the domains is up to the user.
- **Rejected:** every other candidate, with the reasons, in [research/18-naming.md](research/18-naming.md). The closest were Hakoe and Akasha, which did not convince the user and the friends they asked, and Vuelapluma as a name (a great idea, but it sounds clumsy and belongs to Harry Potter).
## D71 · Whisper also runs on Windows, on the CPU (replaces the macOS-only part of D40)

- **Date:** December 5, 2026. Found while using the Windows build (D41) with a video in Catalan, which Parakeet does not know.
- **Decision:**
  - **Whisper is built and offered on Windows as well as on macOS**, with whisper.cpp on the CPU (no Metal). On macOS nothing changes: it still uses `whisper-metal`. The Models screen shows "Runs on the CPU here: slow, especially for live recording" on those rows, and so does "Re-transcribe with…" when the chosen model is CPU-only. Parakeet stays the default.
  - **Building it needs CMake and LLVM** (its Rust bindings need `libclang`). `scripts/build-windows.mjs` checks both.
  - **`scripts/build-windows.mjs` sets `CMAKE_C_FLAGS_RELEASE` and `CMAKE_CXX_FLAGS_RELEASE` itself.** With the Visual Studio generator, `cmake-rs` drops the optimization flag (`/O2`) from those variables unless they are already defined, so whisper.cpp was built unoptimized and was about ten times slower (about 330 s per sentence instead of about 30 s), and re-transcribing failed with "the transcription engine does not respond" after 120 s. The flags are written with `-` (`-O2`) because a shell can turn `/O2` into a path.
  - **A stamp file records the flags** whisper.cpp was built with, because `whisper-rs-sys` does not tell Cargo that those variables matter. When the flags change, the script runs `cargo clean --release -p whisper-rs-sys`. The stamp is written only after a successful build.
- **Measured** on one laptop (Core i7-1355U, 4 threads), so only as an order of magnitude: Large v3 Turbo takes about 30 s per sentence and Whisper Small transcribed a 13-minute video in about 13 minutes. Turning AVX2 on (`GGML_AVX2=ON`), flash attention or changing the thread count made little or no difference.
- **Rejected:**
  - Leaving Whisper macOS-only: Catalan users on Windows would have no engine for their language.
  - Putting the compiler flags in `.cargo/config.toml`: it is not scoped to one platform, so it would also feed them to the macOS build.
- **Not verified:** macOS (this change touches no macOS path, but it was not run there), Windows on ARM64, live transcription with Whisper on the CPU (re-transcribing and importing audio were tested), and whether quitting the app after using Whisper crashes on Windows as it does on the Mac ([to-test.md](to-test.md)). A plain `npm run tauri build` still builds a slow whisper.cpp.
- **Later:** group sentences into 30-second windows, or a GPU backend (Vulkan), to make it faster (roadmap).

## D72 · The name: Nokoe (decided with the user; replaces D70)

- **Date:** December 5, 2026 (night).
- **Decision:** the app will be called **Nokoe**, from Japanese 残す *nokosu* (to keep) and 声 *koe* (voice): the voice that is kept. In Japanese, の声 *no koe* also means "the voice of…", so it reads almost like a phrase. The identifier is `app.nokoe` and the repository `SepiaTB/nokoe` (`github.com/nokoe` is someone's empty account).
- **Why:** the user prefers its meaning, keeping the voice, which is what the app does; the pun; and that it is easy to say in English, Spanish and Catalan.
- **Checked** ([research/18-naming.md](research/18-naming.md)): no app, package or project with the name; nokoe.app, .dev, .io, .ai, .org, .eu and .jp were available, .com and .net registered without a site. A Spanish-speaking voice actress already makes ASMR anime audio as "Nokoe", with the same meaning, so searches and social handles will be shared; the user accepts it. Trademark registries were not checked.
- **What follows:** the rename, done in 0.21.0 ([renaming.md](renaming.md)), except the repository, which changes on the day; registering nokoe.app, up to the user; and the logo.
- **Rejected:** Nekoe (D70), Inkoe (the cleanest name and a triple pun, parakeet, voice and ink, but the user prefers Nokoe's meaning), and the rest in the research.

## D73 · The logo: a brush ensō with 声 and a red seal with 残 (decided with the user)

- **Date:** December 5, 2026 (night).
- **Decision:** the logo is an ensō, the Zen circle painted in one brush stroke, open, with 声 (*koe*, voice) inside in a brush-style font, and a small red seal with 残 (*noko(su)*, to keep) at its lower right, like the signature on a Japanese painting: together, the name, the voice that is kept (D72). Ink `#1f1d1a` on washi paper `#F4F1E8`, seal vermilion `#C8432B`. The menu bar icon keeps the ensō and 声 only, in black, since the seal does not read at that size.
- **How it is made:** `scripts/logo/logo.html` draws it (the stroke is generated, so the same numbers give the same drawing) and `scripts/logo/render.mjs` renders every version with headless Chrome; `npx tauri icon` makes the app icon sizes. The kanji use Yuji Syuku and Shippori Mincho from Google Fonts (SIL Open Font License 1.1, which allows logos), loaded when rendering.
- **Why:** of six directions, the user liked the simplicity of the ensō and the Japanese look of the hanko seal; combining them with the two kanji of the name. Of three placements of the seal, the corner, outside the circle; then a bigger seal and a lighter stroke.
- **The app's colors follow it:** the accent is the ink (`#1f1d1a`; light paper `#f4f1e8` in dark mode) instead of the old blue, and the backgrounds are warm paper tones. The seal's red stays for recording and the Stop button, so red keeps meaning "recording"; on the landing page it is the download button. "Me" and "Others" became *ai* indigo (`#2f4b7c`) and *koke* moss green (`#5a7a2e`), lighter in dark mode, all readable with white text (0.23.0).
- **Rejected:** a speech bubble with a wave, a jar of voices, a parakeet, the name as a wordmark, a vertical hanko with 残声, and the seal closing the ensō's gap.

## D74 · Contributing: forks, pull requests and a few rules on `main` (decided with the user)

- **Date:** December 6, 2026.
- **Decision:**
  - **Everyone contributes from a fork with a pull request**, the usual way for open source. Nobody is added to the repository to contribute, and there are no co-maintainers for now: SepiaTB is the only maintainer. The steps are in [CONTRIBUTING.md](../CONTRIBUTING.md).
  - **Only the usual minimum on `main`**, set up once the repository is public: changes arrive through pull requests; the tests must pass; a pull request from someone else needs a maintainer's approval, while the maintainer can merge their own without one (GitHub does not let anyone approve their own pull request); no force pushes and no deleting the branch. GitHub's defaults for public repositories stay: the first workflow run of a new contributor waits for approval, and workflows from forks get no secrets.
  - **Merging:** a merge commit by default, so each contributor's commits stay as they wrote them and count as theirs; squash for a pull request whose commits are work in progress, which leaves one commit, still theirs. Rebase merging stays off.
  - **No CLA**: contributions come in under the MIT license, like the rest of the code.
  - **Public releases are built on GitHub Actions** (D65). A build on the user's Mac carries its home folder, with the user name, in the binary's source paths; `npm run release` now maps it to `~`, but Tauri still embeds the project's folder once (S24).
  - **Commit emails:** the repository uses the maintainer's GitHub no-reply address, and the guide tells contributors how to use theirs.
- **Why:** the standard way is what contributors already know, and it costs nothing to keep. More rules (code owners, signed commits, linear history, required conversation resolution, extra labels) would slow down the few contributions a small project gets.
- **Rejected:** giving contributors write access (a fork is enough, and it tests the same flow everyone will use), squash for every pull request (one commit per pull request would hide each contributor's real commits), and requiring an approval from someone else for the maintainer's own pull requests (nobody else can give it).

## D75 · When each workflow runs (decided with the user; replaces D24)

- **Date:** December 6, 2026, the day the repository went public.
- **Decision:**
  - **Tests:** on every push to `main` and every pull request, forks included. Both jobs are required to merge (D74).
  - **Build** for macOS, Windows and Linux: on every pull request and every push to `main` that touches more than the docs or the landing page, and by hand. Not required to merge, so a slow macOS runner does not block a pull request.
  - **Release:** when a tag `vX.Y.Z` is pushed. It checks that the tag is on `main` and matches the version and the CHANGELOG, builds from scratch and creates a **draft** release; the user publishes it after testing the files. Every batch still bumps the version (D27); only the versions that get a tag are published.
  - **Pages:** when the landing page or its screenshots change on `main`, and by hand.
  - **Dependabot:** once a month for the pinned actions; security alerts and fixes as they come.
- **Why:** minutes are free in a public repository. The user develops on a Mac, so building every system on each pull request is how a change that breaks Windows or Linux shows up before it is merged. A tag is the usual way to say "this version goes out", and the draft keeps a person testing the files while the app is not signed.
- **Rejected:** releasing from the Mac (D24): a local build carries the home folder's path (S24); it stays as a fallback if GitHub has no macOS runner. A release on every version bump: most versions are steps, not releases.

## D76 · No paid code signing (decided with the user)

- **Date:** December 6, 2026.
- **Decision:** the app is not signed with an Apple Developer ID (99 USD a year, plus notarization) nor with a Windows code-signing certificate. macOS keeps the ad hoc signature and asks for "Open Anyway" the first time; Windows SmartScreen warns until the installer has enough reputation. The READMEs and the landing page explain how to open it.
- **Why:** it is a free project, and the user does not want a yearly cost for it.
- **What it changes:** signing leaves the roadmap; in-app updates (Tauri's `updater`) do not need it, since they use their own free signing key.

## D77 · A backlog of tasks with plans, for any contributor or AI (decided with the user)

- **Date:** December 6, 2026.
- **Decision:**
  - **The backlog is GitHub issues labelled `task`,** one per pull request-sized piece of work, each with a plan: the goal and the decisions it follows, the version and commit it was planned against, the files and functions involved, the steps in order (with the texts for the three languages), the tests and what to try by hand, when it is done, what is out of scope, and its size. The form is `.github/ISSUE_TEMPLATE/task.yml`.
  - **Labels:** `needs plan`, `needs decision` (the maintainer has to choose first) and `ready` (anyone can implement it); `good first issue` for small ones.
  - **Planning and implementing are separate:** a strong model writes the plan with the maintainer (the `plan-task` skill); anyone with time and tokens implements it, a smaller model or another AI included (the `implement-task` skill), starting by checking that the plan still matches the code and stopping if it does not.
  - **`AGENTS.md`** holds the rules every agent follows; `CLAUDE.md` imports it and adds what only Claude Code uses. Codex and Antigravity read `AGENTS.md`.
  - The roadmap stays the summary and links to the issues.
- **Why:** a plan that leaves nothing to decide lets a cheaper model, or another AI, do the implementation well, and lets anyone contribute without the conversations behind the decisions. Issues are public, show who took a task, and close with the pull request ("Closes #N").
- **Limits:** a plan goes stale as the code changes, hence the commit it was planned against and the check first; the pull request still gets the tests and a review, careful for size L and the security-sensitive areas; real audio and permissions are tried by a person.
- **Rejected:** plans as files in the repository (they would go stale in the history and need a pull request to update) and GitHub Projects (labels are enough for now).

## D78 · Four choices for the backlog (decided with the user)

- **Date:** December 6, 2026, when the roadmap became backlog tasks (D77).
- **In-app updates:** the app checks at launch and once a day; the bottom bar says "Update available", and one click downloads it, installs it and restarts. It never installs on its own. Without paid signing (D76), the updater uses its own key pair.
- **The export format and the labels sent to the AI in English:** new exports and everything sent to the AI use English (`title`, `date`, "Me", "Others", "Person N"…). Files already exported stay as they are; the CHANGELOG warns that Obsidian's property names change. It settles what D57 left pending.
- **A recording started from the command line shows a notification** (S23). Shortcuts and Raycast keep working with no setup, and there is no setting.
- **Imports longer than 6 hours are refused** with a clear message (S26), instead of decoding them whole into memory.
- **Rejected:** updates installed on their own or a notice only; keeping the Spanish file format, or changing only what goes to the AI; an opt-in setting for command-line control; a question before long imports, or no limit.

## D79 · The user's notes and the plans' open questions (decided with the user)

- **Date:** December 6, 2026, when the roadmap and the user's notes became backlog tasks (D77). Each task records the details of how it is built when it is implemented.
- **From the user's notes:**
  - **AI notes on demand:** a "Generate notes" action on each transcript, and automatic notes off for new installs and for current users who have notes off; whoever has notes on keeps what they had.
  - **Feedback without a backend:** "Report a problem" and "Suggest an idea" open a pre-filled GitHub issue in the browser, after showing the user what goes in it. No telemetry or usage data, ever.
  - **A first-run setup:** language, the languages spoken (which pick the model), permissions, AI notes and meeting detection, every step skippable.
  - **An MCP server** so the user's own AI reads the meetings: read-only first, the same program started with `--mcp`.
  - **Suggested transcript corrections** stay to discuss, after reviewing how voices are named today.
  - **Not planned:** dictation into any app, and turning features on and off as modules (roadmap, "Not planned").
- **Releases are regular releases,** not prereleases: GitHub's "latest" link and the in-app updates skip prereleases. The notes say it is early days. Replaces the prerelease part of D42.
- **Speakers in what people read follow the app language:** notes, Ask's answers and subtitles say "Persona 2" or "Yo" in Spanish, as the window does; the file format and the transcript sent to the AI are English (D78).
- **Whisper on the CPU** gets a window fitted to each sentence, on the CPU only; macOS is unchanged.
- **Confirmed as the plans recommend:** the per-window command permissions (S22), freeing the engines before the app exits (waiting at most 5 s), `.deb` installs updating themselves, and the MCP server built with the official `rmcp` crate.

## D80 · Each window gets only the commands it calls (S22; decided with the user)

- **Date:** December 6, 2026, from the backlog (D77).
- **Decision:** the app's commands are declared in `src-tauri/build.rs` (`tauri_build::AppManifest::commands`), which gives each one an `allow-<name>` permission, and each window's capability grants only the ones it calls: the main window every command except the detection panel's two, the panel `get_app_info`, `get_settings`, `get_detection_panel` and `detection_action`. A test checks that the list matches `invoke_handler`, and that Tauri refuses the rest.
- **Why:** before, the capabilities only limited plugins, so a compromised panel could start recordings or read and change settings.
- **Rejected:** permission sets in `src-tauri/permissions/` (one more file to keep in step, for two windows).

## D81 · How backlog tasks are implemented and reviewed (decided with the user)

- **Date:** December 6, 2026, after reviewing the first six pull requests written by an AI agent (Codex) from backlog plans (D77): pull requests 19 to 24.
- **What the review found:** the code was right and tested, and CI passed; the problems were in the process. Plan texts were reworded and decisions moved to the wrong place; unplanned changes (READMEs, landing pages, a deleted sentence); checks reported as tests with nothing committed behind them; typographic apostrophes; the template's sections replaced; and, above all, every pull request edited the same shared lines (the roadmap, the security review's status column) or took "the next free" decision number, so they conflicted with each other.
- **Decision:**
  - **Implementing** (`implement-task`): claim the issue; check the plan against the code and the other open pull requests; change only what the plan names and copy its texts word for word, listing any deviation; commit every test, check that it fails against a broken version, and label any throwaway check as such; run `npm run pr-check` and the checks; open the pull request with every section of the template: deviations, overlaps, "On merge", the CHANGELOG entry under its heading, the test plan and who wrote it.
  - **What the maintainer sets when merging** (extends D56): besides the version and the CHANGELOG, the roadmap's status lines and the status columns of the review tables. Pull requests propose them under "On merge".
  - **Decision numbers are reserved when a task is planned** (`plan-task`): a stub "reserved for #N" on `main`, filled in by the pull request.
  - **Plans** cover the edges an implementer does not think of (every way the app ends, every place that loads a model, every input that scales a limit, side effects of bundle changes, other ready tasks on the same lines), say where each insertion goes and what each document does ("no change" included), and give tests that fail under a wrong implementation.
  - **Reviewing** (`review-pr`): the mechanical checks, the plan step by step, the code, the tests with a mutation, a dry merge with the other open pull requests, a report by severity; and every problem becomes a rule in these skills, `AGENTS.md`, the template or `pr-check`, so the next pull request does not repeat it.
- **Why:** the user wants pull requests that need no patching after the fact. Rules that catch a mistake before the pull request is opened are cheaper than fixing six branches.

## D82 · AI notes on demand (decided with the user)

- **Date:** December 6, 2026.
- **Decision:** sending a transcript to the AI is something the user asks for. Each transcript without notes offers "Generate notes", and its empty Notes tab says what that sends. "Generate automatically when a recording ends" (`autoNotes`) is off for new installs; when on, it applies to recordings, imports and re-transcriptions alike. The settings migration keeps automatic notes for whoever has notes on, and turns them off for whoever has notes off, so turning notes on later means "on demand" for everyone who never used them. Live notes stay a switch of their own, off by default. Quick notes keep their cleanup as soon as they are saved (D59). The Settings card says in plain text that notes send the transcript text to the chosen service.
- **Why:** a cloud AI gets the transcript only for the meetings the user picks, and no tokens are spent on recordings nobody needs notes for.
- **Rejected:** keeping automatic notes for users who have notes off (they would get automatic notes the day they turn notes on).

## D83 · Feedback without a backend: a pre-filled GitHub issue (decided with the user)

- **Date:** December 6, 2026.
- **Decision:** no telemetry, usage data or crash reports, ever; no backend. About has a Feedback section with two actions: "Report a problem…" opens an inline panel that shows what will be filled in (app version, system, setup and the end of the log with the home folder replaced by `~`), lets the user edit every field or leave the log out, and only on "Open on GitHub" opens GitHub's bug form in the browser with those fields in the URL (kept under 6,000 characters by dropping the oldest log lines first); "Suggest an idea" opens GitHub's idea form, empty. The app itself sends nothing.
- **Why:** reporting a bug is one click instead of hunting down the repository, version, system details and logs, while keeping full user visibility and control over what leaves the computer (S27).
- **Rejected:** a feedback backend or automatic crash reporting (adds a server and collects data); sending the log without showing it first.

## D84 · A first-run setup (decided with the user)

- **Date:** December 6, 2026.
- **Decision:** the first time the window opens, a short setup takes the place of the app: the app language; the languages spoken in meetings, which pick Parakeet or a Whisper model and download it; on macOS, a sound test that makes the system ask for the microphone and system audio permissions; AI notes (none, a local model or a service, saying that a service receives the transcript text; off unless chosen, and automatic generation is not touched); and meeting detection where it exists. Every step can be passed, "Skip setup" leaves, and everything stays in Settings and Models.
- **Who sees it:** a `setupDone` setting. Settings files from earlier versions, and installs with no settings file but a downloaded model or a saved transcript, count as done, so people who already use the app never see it.
- **Why:** the first launch only offered Parakeet, which does not know Catalan; the permissions were asked for in the middle of the first meeting; and AI notes had to be found in Settings.
- **Rejected:** a wizard that cannot be skipped; asking only on the first recording, as before.

## D85 · An MCP server for the user's own AI (decided with the user)

- **Date:** December 10, 2026.
- **Decision:** the same program, started as `nokoe --mcp`, serves the meetings over the Model Context Protocol on stdin/stdout, without a window and without the app running, so Claude Desktop, Claude Code, Codex, Gemini CLI or any MCP client can read them. Read-only: `list_meetings`, `get_notes`, `get_transcript` and `search`. Settings → "Connect your AI" gives the configuration for each client with the real path of the program, and says that what the AI reads goes to its provider.
- **How:** the official Rust SDK, `rmcp`, which speaks both the `initialize` era and the stateless 2026-07-28 one; the flag is handled in `lib.rs` before the Tauri builder, so the single-instance plugin never sees it. The data folder is computed as Tauri does (`dirs::data_dir()` + `app.nokoe`). Stdio only, no network listener; ids go through the store's allow-list.
- **Why:** people already use these AIs; reading the meetings there needs no AI connector in Nokoe, and Meetily sells the same thing (MCP) in its paid plan.
- **Rejected:** a hand-written JSON-RPC server (two protocol eras to follow by hand); a separate small binary (one more thing to build, bundle, sign and keep in step, for no real gain: the GUI-subsystem binary on Windows opens no window with pipes, and nothing shows on macOS); an HTTP server (a port on the machine). Later, not now: write tools (rename, set speaker names…) and a `.mcpb` bundle for Claude Desktop.

## D86 · Whisper on the CPU gets a window fitted to each sentence (reserved for #17)

- Planned in [#17](https://github.com/SepiaTB/nokoe/issues/17); the pull request that implements it writes this entry.

## D87 · In-app updates: how they are built (reserved for #13)

- Planned in [#13](https://github.com/SepiaTB/nokoe/issues/13); the pull request that implements it writes this entry.

## D88 · Plans reviewed before they are ready, labels that say who has a task, and tasks handed out by what they share (extends D81; decided with the user)

- **Date:** December 6, 2026, after the second round of backlog tasks: an agent (Codex) stopped on its three tasks within minutes, and the three pull requests of another (Antigravity, 25 to 27) needed ten fixes and five merges to combine them.
- **What the round showed:** two of the stops came from documents that changed on `main` after the plans were written; the other two were real gaps in the plans (a step and its manual check that disagreed, a benchmark that changed two settings at once), which a reader found in a minute. The stopped tasks kept their `ready` label and the "Taking this" comment, written from the maintainer's account. The three pull requests worked, but all of them changed the settings, their migration and the shared test data, so combining them took a good part of the work.
- **Decision:**
  - **A plan is read by someone who did not write it before it is labelled `ready`** (`plan-task`, section 6): a fresh agent with only the issue and the repository lists the steps that do not match the code, the contradictions, the choices left open, the tests a wrong implementation would pass and the files left out. Again after any update that changes the steps.
  - **Plans say which files they change** ("Files it changes"), and **`npm run pr-check -- --issue <n> <n>…`** warns of the files `main` changed since "Planned against" and of the other ready tasks that name the same files, the settings version or the same shared type. "Planned against" becomes the commit the plan was last checked on.
  - **Labels say who has a task:** `ready` (free), `in progress` (taken), `needs plan` (being planned, or an implementer stopped on it), `needs decision`. The implementer swaps them when it claims or stops; whoever updates the plan puts `ready` back. Agents sign what they write on GitHub.
  - **Tasks are handed out by what they share:** tasks that both raise the settings version, change the same shared type or the same function go to one agent, in order, each building on the previous one's branch; tasks that only add to the same files can run in parallel, and those conflicts are solved when merging.
  - **The PR check workflow** runs `pr-check` on every pull request, from the base branch's copy of the script, so the implementer sees the mechanical problems before the review. Not required to merge.
- **Why:** each round should cost less review than the one before. The rules that catch a problem before the implementer starts (a reviewed plan, a check against `main`, who works on what) are cheaper than the ones that catch it in the pull request.

## D89 · Triage of new issues: a label and a notice to the maintainer (extends D22 and D75; decided with the user)

- **Date:** December 10, 2026.
- **Context:** people report problems and suggest ideas from the app (D83). The maintainer wants to hear of each one on their own notification page, with what it is about and a link, and then decide on it.
- **Decision:**
  - **When someone who is not the repository's owner, a member or a collaborator opens an issue** (its `author_association`), and not a bot, the Triage workflow (`.github/workflows/triage.yml`) labels it `triage` and POSTs a JSON notice to the address in the repository secret `TRIAGE_WEBHOOK_URL`: the issue's number, title, kind (bug, idea or other, from the form's label), author and link, a plain-text excerpt of at most 300 characters, and whether it has text GitHub does not show. Labels exempt nobody: an issue someone else opens with the task form is triaged too. Without the secret, or with an address that is not `https`, it only labels. The endpoint is the maintainer's to build; the payload is documented in `docs/releasing.md`.
  - **The maintainer decides with a label:** `accepted`, and the issue goes on to be planned as a backlog task; `wontfix`, and the workflow thanks the author in a comment marked as an automated message and closes the issue as not planned; or a comment, to adapt the idea, and the issue keeps `triage`. Either label takes `triage` off. Only issues labelled `triage` are closed this way, so `wontfix` on a backlog task does nothing more. No issue form adds `triage`, `accepted` or `wontfix` (a test reads them).
  - **No AI in this workflow:** opening an issue never spends tokens.
  - **Script injection and permissions:** the issue's text reaches the script (`.github/scripts/triage.mjs`) through the event file or the API, never through a `${{ }}` expression in a `run:` line, and GitHub's REST API gets it as JSON on stdin (`gh api --input -`), without a shell; `gh api` and not `gh issue edit`, which also queries parts of the repository the job's token may not read. The job has only `contents: read` and `issues: write`, runs on Node 22 from `actions/setup-node`, and every action is pinned by commit (S15).
  - **The workflow rules, tested** (extends D22): `node --test ".github/scripts/*.test.mjs"`, which the Tests workflow's UI job runs, checks the scripts and, for every workflow, that each line is written in the plain form these checks read (they read lines, not YAML, so a key in quotes, a step in braces, an anchor or a character YAML takes for a line break is refused, whatever it says), that only the triggers it names start it (`issues`, `pull_request`, `push`, `workflow_call` and `workflow_dispatch`; never `pull_request_target` or `workflow_run`, which run a stranger's pull request with the repository's secrets and a token that can write), each action is pinned by commit and none is in a folder of the repository (its scripts would not be checked), the permissions at the top are read-only or empty, every checkout has `persist-credentials: false`, and no script (`run:`, or the `script:` input of `actions/github-script`) takes, through `${{ }}`, a secret or a value someone else chooses (the event, a branch or actor name, inputs, outputs of steps or jobs, or an `env.` value or a matrix, which can hold any of them; an input that only picks one of two constants is allowed).
  - **By hand** (Actions → Triage → Run workflow, with an issue number), it labels and notifies any issue, the maintainer's own included, to try the endpoint or to send a notice again.
  - **When each workflow runs** (extends D75): **Triage**, when an issue is opened, when an issue is labelled `accepted` or `wontfix`, and by hand.
- **Why:** the maintainer hears of each issue where they already look, the `triage` label lists what is still to decide, and the decision stays a person's, one label each.
- **Risks accepted:** the title and the excerpt are written by whoever opened the issue, so the endpoint must show them as text, never as HTML. Whoever has the address can send fake notices, so it is a secret with an unguessable part. A notice that fails is a warning in the run and is not sent again: the `triage` label still lists the issue. Anyone with write access can read the repository's secrets through a workflow of their own on a branch, as with every secret; today that is only the maintainer (D74). A GitHub Environment limited to `main` would close that, but every run would then show as a deployment of the repository: it is left for the day someone else gets write access.
- **Rejected:** Claude Code routines on GitHub events (a research preview, which cannot filter issues by label and whose payload is not documented); an AI summary in the notice (every issue opened would spend tokens, and a stranger's text would reach an AI before anyone read it); GitHub's own notifications alone (they do not reach the maintainer's page); skipping issues by their labels (anyone can open one with the task form, which adds `task`).

## D90 · Claude drafts the plan of an accepted issue (extends D77, D88 and D89; decided with the user)

- **Date:** December 10, 2026.
- **Context:** once the maintainer accepts an issue (D89), the next step is a backlog task with a plan (D77), which the `plan-task` skill writes with the maintainer there to answer.
- **Decision:**
  - **When the maintainer labels an open issue `accepted`** that is not a backlog task and not `wontfix`, the Draft plan workflow (`.github/workflows/draft-plan.yml`) runs `anthropics/claude-code-action`, pinned by commit, with the repository's `plan-task` skill in its "Automated run" mode, on the maintainer's Claude subscription (the repository secret `CLAUDE_CODE_OAUTH_TOKEN`, made with `claude setup-token`), with Opus and at most 80 turns and 30 minutes.
  - **What comes out:** a new `task` issue whose plan says "From #N", labelled like the issue (`bug` or `enhancement`) and `needs decision` when it lists open questions (under `## Open questions`), `needs plan` otherwise, never `ready`; and a comment on the issue that links to it, signed "Claude (automated run, D90)". The maintainer settles the open questions, reserves the decision number if there is one and has the plan read by someone who did not write it (D88) before it is `ready`. The pull request that implements it also closes the issue.
  - **Before Claude, a step without it** checks that whoever added the label has write access, that the issue has no open draft, and that its title and text are the ones it had when it was labelled and hide nothing; if they changed or hide something, it stops and says so on the issue. It writes what Claude reads: the issue's title and text as its page shows them (GitHub's `body_text`), with only the maintainer's comments, and the backlog's tasks from the repository's own accounts, with the drafts of this workflow that the maintainer has reviewed (labelled `ready` or `in progress`; of any other draft, only its number and its issue's, since nobody has read its text). So Claude never gets an image's alt text, a title shown on hover, a link's address or a link definition, and they do not stop the run: ordinary issues have them (GitHub writes the alt text of every pasted screenshot).
  - **Claude only reads that and the checkout.** Its job has `contents: read` and `issues: read` and runs with the job's own token, not the Claude GitHub app's; it never commits. Its tools are a strict list (`--permission-mode default`): the file tools, which cannot leave the checkout, the skill and its structured output; no shell, not even the commands Claude Code counts as read-only, so no `gh`, no network and no writing. The repository has no hooks or MCP servers that Claude Code would start by itself (a test checks it), so no step installs a sandbox. `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` stays: it takes the secrets out of any program Claude Code starts, and needs nothing installed. The prompt carries the issue's number and the commit, never its text, and `show_full_output` stays off.
  - **A second job, without Claude,** checks the draft (the form's headings outside code blocks, its size, straight quotes), puts every @mention outside code in backticks and publishes nothing if GitHub's renderer still finds one, publishes nothing either if the page would not show all the draft says (next item), creates the task, its labels and the comment with `issues: write`; or says on the issue, in fixed words, that the run stopped, that no draft came back or that the draft was refused. A body has at most 60,000 characters. A refused draft is not lost: the run's page keeps it as text, in a block of code, and the log says why it was refused.
  - **The page shows all the draft says.** The maintainer reviews a plan on its page; `implement-task` gives its source to an agent with a shell. So the second job compares the source with GitHub's own rendering of it, character by character (all but spaces and ASCII punctuation, which is Markdown's syntax, except what opens or closes a comment, an instruction or a definition), and what may go unseen is a short list: a list item's number, the language of a code block, `<br>`, a ticked box, the name of a common HTML entity (`&lt;`, `&amp;`) and what GitHub leaves out when it shortens the address of an issue, a comment, a commit or a comparison. Each only where the page has what it makes: a number in an item of a numbered list, and the one the page gives that item (or the list's first one, as in a list with `1.` in every item), a language in a block of code, and so on; anywhere else, a column of numbers in a comment can spell a sentence. Anything else (a comment, a link's title, a definition, an image's text, a tag, a table's extra cell, a collapsed section, a formula, an invisible character) creates nothing: the issue is told so in fixed words, and the run's log quotes the place. The same if a line of code has text after more than 40 columns of space, which is on the page but out of sight. GitHub decides what is code, so a plan can show a comment or HTML in a code block. A placeholder in prose, such as `<this issue>`, which GitHub leaves out as an unknown tag, gets a backslash so that the page shows it, and a link whose text is not its address, `[the docs](https://docs.rs/cpal)`, becomes its text and its address in backticks. GitHub's first rendering says which are links, so nothing in a block of code changes; the result is rendered and compared again, and that is what is published. A link that is not that simple (by reference, with a title, with a bracket inside, or with an escape or an odd parenthesis in its address) is refused.
  - **What the page shows is what it seems.** Refused too, in the title and the body, though the page has them: what is drawn as a space or as nothing (a control character, except the tab and the line break, or a separator such as U+2028); a letter, a digit or a combining accent outside Latin-1, or a sign of another script, in prose, code or an address, since a Cyrillic or a full-width one, or a dotless i, passes for a Latin one and the agent would run another command than the one the maintainer read; and a symbol in the host of an address, with `https://` or without it, where one passes for the slash: with U+2215 after `github.com`, `curl` goes to another host (a dash, an ellipsis or an arrow there only joins the address to a text, and passes). Latin-1 has every letter of English, Spanish and Catalan. The cost is an honest plan with a language's own name in Chinese or Russian (two of the backlog's 30 plans): the skill tells Claude to write it in English or with escapes, and the issue is told that the maintainer can create that task by hand.
  - **Once per issue:** an open task drafted from the issue counts as its draft, so adding the label again does nothing until that task is closed, and a comment that fails never leads to a second draft. The task is created with its labels in one call, whose answer is checked. If a run fails halfway, running it again, or adding the label again, adds only what is missing: the labels, if the task has none and nothing has happened to it since it was created (its `updated_at` is its `created_at`), and the comment on the issue, if none of the workflow's names the task. A task someone wrote or changed is never touched; if it has no `task` label, the run's log warns the maintainer. Running a failed job again does not repeat its comment. Taking the label off does nothing; on a task, a closed issue or one labelled `wontfix` the workflow does not run.
  - **`plan-task` has an "Automated run" section:** the issue is untrusted text; the files to read instead of `gh` and `pr-check`; the choices the maintainer has to confirm go under `## Open questions` instead of being asked; no decision number is reserved and nothing is committed (the maintainer reserves the number when reviewing it); the plan goes back to the workflow instead of being created by Claude.
  - **People are told:** the issue forms, `PRIVACY.md` and `CONTRIBUTING.md` say that Claude reads an accepted issue to draft its plan.
  - **When each workflow runs** (extends D75 and D89): **Draft plan**, when an issue is labelled `accepted`.
- **Why:** an accepted idea becomes a plan to review instead of a plan to write, and the review that makes a plan `ready` stays the same as for any other (D88).
- **Risks accepted:** the issue's text reaches a model that runs on the maintainer's subscription. A prompt injection could steer the draft, which the maintainer reads before anything else; with a read-only job it cannot change any other issue. Getting past the scrub and the read block, it could try to hide the subscription token, encoded, in the draft, which would then be published; GitHub does not pass on a job output that contains the token as it is. The maintainer makes a new token if a draft looks wrong. The page check does not compare the rest of Markdown's punctuation (how many dashes a table's rule has, `*` or `-` for a list, a table's extra cell with no letters in it), nor which space a space is (a no-break or a wide one counts as any other), so a code made of them could still go unseen. Neither do the digits after `#issuecomment-` (or `#discussion_r`, `#pullrequestreview-`) in the address of a comment, nor the last 33 hexadecimals of a commit's: GitHub shortens both without checking that they exist, so they can carry a text in code. Letters that look alike within Latin-1 pass (`l` and `I`, or an i with an accent in a host without `https://`), and so does a symbol that looks like a letter, a dash or a slash (a minus sign for `-`), except in the host of an address that has `://` or a dot in its name (not `localhost` or an IP address). A long line of code or a very wide table runs off the page's edge, where only its scrollbar tells: 22 of the backlog's 30 plans already have a line of code of more than 150 characters, so it is not refused. What is left in these is for the second reader (D88), who reads the raw text instead of the page (`plan-task`, section 6). A refused draft stays on the run's page, which is public, as its task would have been. Every `accepted` uses the subscription for a run of up to 80 turns. Anyone with write access can read the token through a workflow of their own on a branch, as with every secret; today that is only the maintainer (D74), and a GitHub Environment limited to `main` is left for the day someone else gets write access (D89).
- **Rejected:** Claude Code routines on GitHub events (a research preview, which cannot filter issues by label and whose payload is not documented); the Claude GitHub app's token (the workflow's `permissions:` do not limit it, and installing the app grants its whole permission set); Claude reading GitHub itself with `gh` (it would read comments anyone can add after the issue was accepted) or creating the issue with `gh issue create` and `gh issue edit` (with `issues: write`, a steered session could rewrite other tasks' plans or label them `ready`); auto mode (its safety review is not a strict list); a list of the ways to hide text in a draft (a new one would get through, as an issue's address with a query did, which GitHub shows as `#5`); refusing a link whose text does not say its address (7 of the backlog's 30 plans have one, and comparing their words took more code than writing the address out); refusing only the letters whose Unicode script is not Latin, or that compatibility (NFKC) turns into others (a dotless i, a script g and a small capital o are Latin and stay as they are); letting Chinese through (some of its characters look like `/` or `|`); isolating the commands Claude runs with `bubblewrap` and `socat` (claude-code-action installs them only when people without write access can start it; without a shell there is no command to isolate, and it meant two more dependencies, `sudo` in the job and turning off a protection of the runner's kernel, `kernel.apparmor_restrict_unprivileged_userns`; they would be needed again before giving Claude a shell, a hook or an MCP server); read-only shell commands (Claude Code decides which commands are read-only, and one it misjudged would run code on a runner where `sudo` needs no password: enough to read the job's secrets from memory and to write the Actions cache that workflows on `main` restore); an API key (the maintainer's subscription covers it).

## D91 · Every language Whisper knows (extends D40 and D84; decided with the user)

- **Date:** December 10, 2026.
- **Decision:**
  - **The languages offered are every one the transcription models know:** whisper.cpp's 100 (Cantonese only in Large v3 and Large v3 Turbo, so Whisper Small has 99) and Parakeet v3's 25 European ones, instead of nine chosen by hand. The core keeps only the codes, per model (`models.rs`), and sends them with the catalog (`list_speech_models`); the window offers all of them. The settings keep the same codes, so no settings file changes.
  - **The names come from the system's language data** (`Intl.DisplayNames` in the window), not from a list written by hand: each language by its own name ("Deutsch"), with its name in the app language beside it, or only the latter when the system has no own name for it. Two own names are written by hand for a system without them, Chromium's on Windows: "Euskara" and "Galego", which the app already showed. The search also knows whisper.cpp's English names where the system's differ ("Bengali", "Tagalog", "Myanmar") or Chromium has none ("Bashkir", and "Tibetano", whose start is the English name), and the usual name where the system has another: "Farsi", "Mandarin", "Azeri", "Bielorús", "Castellano", "Euskera", "Finlandés", "Holandés", "Laosiano", "Slovene", "Tailandés", "Valenciano" and "Vasco".
  - **"Languages you use" and the setup's languages step share one searchable list**, and the transcription-language lists (Models and Re-transcribe) show the user's languages first, then the others in alphabetical order, only those the chosen model knows.
  - **A language the model does not know is never passed to it:** Whisper detects the language instead (Cantonese with Small, a code edited by hand). whisper.cpp would otherwise take another token for the language.
- **Why:** Whisper knew 100 languages and Parakeet 25, but the app let people choose nine and counted six for Parakeet, so someone who speaks Dutch could not say so and would have been sent to Whisper. The system's names are already translated into every app language, and a list of 100 needs a search.
- **Rejected:** writing the names by hand in each app language (three lists of 100 to keep up to date); only the 99 languages every Whisper model knows (Cantonese is one of the languages Large v3 added); a list of codes in the window as well as in the core (two lists that can drift apart: the window takes them from the catalog).

## D92 · How Nokoe shows what it can do (extends D84; decided with the user)

- **Date:** December 10, 2026.
- **Context:** someone who was shown the app did not know it could transcribe and sum up a YouTube video. The features were there, but only as buttons and settings found by looking around, and the empty Transcripts list said only that there were no transcripts yet.
- **Decision:** Nokoe shows what it can do where a new user already looks, without interrupting:
  - **Start cards in the empty lists:** with no transcripts yet and no search typed, Transcripts shows four cards, one sentence each with the button that does it: record a meeting (it shows the Recording view), import an audio file, transcribe a video or podcast from a link, and take a quick note (it starts one and shows the Notes list). On Linux there are three: importing from a URL is not available there (D58), so the card for a link would promise what fails. An empty Notes list shows the quick note card, which then holds the list's Quick note button. A search with no match keeps its one-line message, and the cards go away with the first transcript or note.
  - **A last page in the first-run setup** (extends D84): after the steps, "What else Nokoe does" lists importing from a link (not on Linux either), quick notes, asking a transcript, exporting (Markdown, Obsidian, subtitles), AI notes on demand or automatic, and meeting detection where the system has it, one line each with where to find it. It asks nothing, so "Step N of M" does not count it; "Start using Nokoe" finishes the setup there, and "Skip setup" leaves before it, as before.
  - **The landing page and the READMEs** show each feature with a screenshot and open with the highlights; the landing page offers one download button for the visitor's system.
- **Why:** features such as transcribing a YouTube video went unnoticed. An empty list and the end of the setup are the two moments when a new user is looking for what to do; shown there, the features need no extra screen or setting, and they make way for the person's own transcripts.
- **Rejected:** a guided tour over the app (it interrupts, and is skipped without being read); tips that pop up while the app is used (they distract during a meeting and need a setting to turn them off); a features page in About (only found by those who already look around).
