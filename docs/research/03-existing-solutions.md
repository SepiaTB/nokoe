# 3. Existing solutions

> Research from December 4, 2026. Meetily and ownscribe were reviewed by reading their code, not just their READMEs.

## Overview

| Project | Type | Summary |
|---|---|---|
| [Meetily](https://github.com/Zackriya-Solutions/meetily) | Desktop app (Tauri: Rust + Next.js) | The closest to our idea. Open core |
| [ownscribe](https://github.com/paberr/ownscribe) | Python CLI + Swift helper | Records, transcribes at the end and summarizes. 100% free |
| [Hyprnote](https://www.ycombinator.com/launches/OEu-hyprnote-open-source-ai-notetaker-for-enterprises) | Desktop app, GPL-3 | Local-first. It seems to have been renamed; status unclear |
| [Handy](https://github.com/cjpais/Handy) | Dictation app (Tauri), MIT | Push to talk with the mic. It does **not** capture system audio or take notes |
| [call-copilot](https://pypi.org/project/call-copilot/) (`rec`) | CLI | Core Audio taps + faster-whisper |
| [minutes](https://github.com/silverstein/minutes) | Rust CLI | Parakeet/Whisper, but from the CLI it needs BlackHole for system audio |
| [MacParakeet](https://github.com/moona3k/macparakeet) | App (GPL-3) with CLI | Parakeet, system + mic, Apple Silicon only |
| [Recap](https://github.com/RecapAI/Recap) | App | WhisperKit + Ollama/OpenRouter |
| [meetcap](https://pypi.org/project/meetcap/) | CLI | Depends on BlackHole |
| [AudioCap](https://github.com/insidegui/AudioCap) | Sample code | For learning the taps API |
| [audiotee](https://github.com/makeusabrew/audiotee) | Standalone piece | Writes system audio to standard output |

## Detailed comparison: Meetily vs. ownscribe

| | **Meetily** | **ownscribe** |
|---|---|---|
| **What it is** | Desktop app (Tauri: Rust + Next.js) | Python CLI (~4,000 lines) + Swift helper (~1,000) |
| **Installation** | .dmg installer | `uvx ownscribe`; downloads several GB (PyTorch, WhisperX, models) |
| **Platforms** | macOS, Windows, Linux | macOS on Apple Silicon only, for capturing system audio |
| **Capture on macOS** | Core Audio taps by default (`cidre` crate); ScreenCaptureKit as a fallback | ScreenCaptureKit (the README says Core Audio taps, but the code does not). The terminal needs screen recording permission |
| **Me vs. others?** | Mixes mic and system into a single stream before transcribing (`pipeline.rs`). Knowing who is speaking is a Pro feature | Records mic and system separately, but merges them before transcribing |
| **Live transcription** | ✅ Per phrase, with Silero VAD | ❌ Transcribes the full WAV on stop |
| **Speech engine** | Parakeet (ONNX with `ort`) or Whisper (`whisper-rs`) | Whisper only (WhisperX, `base` model by default) |
| **Diarization** | Paid | Free (pyannote, requires a HuggingFace token) |
| **LLM for summaries** | Ollama, Claude directly, Groq, OpenRouter, OpenAI-compatible endpoint | Local Phi-4-mini model, Ollama, OpenAI-compatible endpoint. Claude is not built in |
| **Templates** | JSON in `~/Library/Application Support/Meetily/templates/` + free-form prompt field (free). The template editor is Pro | In `config.toml` (`system_prompt` + `prompt` with `{transcript}`), free |
| **Data** | Internal SQLite (`meeting_minutes.db`) | `~/ownscribe/date_title/` folders with Markdown or JSON |
| **Export** | Copy to clipboard. PDF, DOCX and Markdown are Pro | The files are already on disk |
| **Extras** | Import audio and re-transcribe | `ask`, `resume`, `transcribe`, automatic stop on silence |
| **Telemetry** | PostHog, off by default | None |

### Business model and maintenance (as of December 4, 2026)

**Meetily** is *open core*:

- The Community edition is MIT and free.
- **Meetily Pro** costs $10/user/month billed annually (14-day trial) and includes speaker identification, template editor, PDF/DOCX/Markdown export, automatic meeting detection, and integrations via MCP, CLI, webhooks and API. Calendar and "chat with meetings" are announced as coming soon.
- There are no license locks inside the free code: Pro is a separate product.
- It is maintained mostly by the company Zackriya: its two main accounts add up to about 540 commits.
- Numbers: 33,200 stars, 3,700 forks, 431 open issues, v0.5.0 from November 14, 2026.
- The repository carries old code: an unsupported Python backend and `_old` and `.backup` files.

**ownscribe** is 100% free (MIT):

- It is maintained by practically one person (74 of about 97 commits).
- Numbers: 110 stars, v0.15.0 from August 14, 2026.
- Clean interfaces: a `Transcriber` with `transcribe(audio_path)` and a `Summarizer` with `_complete`, `chat`, `generate_title` and `is_available`.

### How extensible they are

- **Meetily:** light customization is free (templates, prompt, choosing a provider). To build on top of it, the official routes (API, CLI, MCP, webhooks) are Pro. In the free version all that is left is reading its SQLite, whose schema may change, or forking a large Rust + Next.js app.
- **ownscribe:** easy to modify (adding Parakeet or Claude is one file each), but it is designed for "record, then process".

## Conclusion

- **ownscribe is ruled out as the core.** Its whole architecture is batch-based: `recorder.start()` → wait → `recorder.stop()` → `transcriber.transcribe(whole_file)`. Turning it into chunked transcription would mean rewriting the recording, the transcription and the pipeline. It is still useful as inspiration for templates, summarizing long meetings in chunks, and the `ask` command.
- **Meetily is our code reference** for capture (`core_audio.rs`), segmentation (`vad.rs`, `pipeline.rs`) and transcription (`audio/transcription/`). Its MIT license allows copying code as long as the attribution is kept.
- See the decisions in [../decisions.md](../decisions.md).

## Found later: similar apps (December 5, 2026)

Checking names for the app (D49) turned up apps that do much of what this one does. Only their public descriptions were read, not their code.

| App | What it says it does |
|---|---|
| **StenoAI** (`stenolabs/stenoai`, open source) | The closest: local meeting notes on the Mac with nothing leaving the computer, no bot in the call, it offers to record when a meeting starts, chat with the transcript, Markdown output and Shortcuts through a URL scheme. Windows in alpha |
| **Tiro** | A commercial AI meeting-notes app (iOS, Android, desktop and web) that captures system audio without a bot; cloud transcription |
| **Akoé** | A cloud transcription service hosted in the EU, with speaker separation, subtitles and an editor |
| **Kalamos** | Offline transcription software for the Mac |
| **Sokki** (`modakbul-gongbang/sokki`) | Local dictation in the menu bar with Whisper, for Korean and English |
| **Quill Meetings**, **Thoth**, **Notula** | AI meeting notetakers: Quill on the App Store, Thoth as a "private AI scribe" for the Mac, Notula for meetings in Indonesian |

The field is crowded. What still sets this app apart: microphone and system audio as separate channels with echo cancellation, voices separated after the meeting, any AI connector including local models, notes for any kind of content, and an interface in English, Spanish and Catalan.

