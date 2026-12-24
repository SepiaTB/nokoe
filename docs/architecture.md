# Code architecture

> How the code fits together. For the reasoning behind each choice, see [decisions.md](decisions.md).

## Overview

```
┌───────────────────────── Tauri app (single binary) ──────────────────────────┐
│                                                                              │
│  Window (React + TS, src/)               Core (Rust, src-tauri/src/)         │
│  · Recording / Meetings / Settings  ──invoke──►  commands.rs                 │
│  · api.ts (commands), hooks.ts      ◄──emit────  events.rs                   │
│                                                                              │
│  Menu bar icon and global shortcuts: shell.rs                                │
└──────────────────────────────────────────────────────────────────────────────┘
```

## Core modules (`src-tauri/src/`)

| Module | What it does |
|---|---|
| `audio/capture.rs` | Opens the mic and the system audio with `cpal`. On macOS, opening an input stream on the **output** device creates a Core Audio process tap (macOS 14.6+). Converts to mono `f32`. The microphone is the one chosen in Settings (`microphone`, by device name) if it is connected, otherwise the system's default; `microphones()` lists the input devices for Settings |
| `audio/check.rs` | Short sound test (`check_sources`) for the first-run setup (D84): opens both sources for 6 s so macOS asks for their permissions, reports meter levels and whether each source heard sound, and maps fixed `privacy_url` panes |
| `audio/resample.rs` | Streaming resampling to 16 kHz: low-pass FIR (Blackman-windowed sinc, 127 taps) + linear interpolation |
| `audio/wav.rs` | Safety WAV (16 kHz, 16-bit); rewrites the header every 5 s |
| `audio/import.rs` | Reads audio files for "Import audio" (m4a, mp3, wav, flac, ogg) with `symphonia`, as mono at 16 kHz (D39); refuses audio over 6 hours (S26, D78) |
| `ytdlp.rs` | Import from a URL (D52, D58): validates the URL, downloads and verifies yt-dlp (SHA-256 against the release's `SHA2-256SUMS`, whose OpenPGP signature by yt-dlp's key is checked first) into `models/yt-dlp/`, updates it weekly, never to an older version than the one installed (S25), runs it with fixed arguments in a scratch folder and reads the title and date of the video |
| `openpgp.rs` | A minimal OpenPGP check for the one format yt-dlp signs with: an armored v4 RSA key and a v4 RSA signature (SHA-256 or SHA-512) over a binary document. It reads the packets; the `rsa` crate does the arithmetic |
| `audio/level.rs` | RMS → level 0..1 (−60..0 dBFS) for the meters |
| `audio/aec.rs` | Echo cancellation (WebRTC AEC3 via `sonora`): cleans the mic using the system audio as the reference (D25) |
| `transcription/segmenter.rs` | Smoothed Silero VAD and sentence splitting: emits a `Draft` every 700 ms and a `Final` when the sentence closes |
| `transcription/offline.rs` | Transcribes audio that is already recorded: VAD and segmenter as in live mode, but only final sentences, with progress. Used by "Import audio" (D39) and, later, by "Re-transcribe" (D40) |
| `transcription/mod.rs` | `SpeechEngine` trait, Parakeet (Parakeet TDT v3 int8 via `transcribe-rs`) and the cleanup of Whisper's typical hallucinations |
| `transcription/whisper.rs` | Whisper (whisper.cpp through `whisper-rs`: Metal on macOS, CPU on Windows, D40, D71). On automatic, it tries each sentence in an earlier one's language and checks it as soon as the sentence is encoded, so only a sentence in another language is encoded twice, as whisper.cpp does with all of them |
| `transcription/worker.rs` | Single thread that owns the model. Drops stale drafts and processes finals first. If a final sentence fails, it reports it and the session shows a warning in the window (at most once a minute). Quitting stops it with `release_all`, which skips the queue and waits until the model is freed (whisper.cpp's Metal backend aborts the process otherwise) |
| `transcription/echo.rs` | Echo detection: a mic segment whose words appear in the system audio at that same moment (D20) |
| `transcription/corrections.rs` | The user's corrections (`corrections` in the settings, one `wrong = right` per line), applied to each sentence of new recordings, imports and re-transcriptions: whole words, ignoring case, the longest rule first |
| `session.rs` | One recording: capture threads, per-channel processing, collector, levels and live notes. Its `kind` is `meeting`, or `note` for a quick note recorded on its own (which has no live notes). It hands out its live transcript (`segments()`) and its clock (`elapsed_ms()`) for quick notes taken from it |
| `diarization/` | Separates the voices in "Others" once the recording ends (D31): pyannote segmentation, CAM++ embeddings from a Kaldi fbank in Rust (`fbank.rs`), clustering, and assigning a person to each sentence |
| `meetings.rs` | Storage: one folder per meeting. `MeetingMeta.kind` says what it is: `meeting` (a recording), `import` (imported audio) or `note` (a quick note, D59), and a note taken from a recording keeps `sourceMeetingId`. `fragment()` cuts the sentences between two marks and `create_fragment_note` saves them as a note |
| `mcp/` | `nokoe --mcp` (D85): the meetings for the user's own AI over the Model Context Protocol, on stdin/stdout, read-only, with no window and without the app running. `tools.rs` lists, reads and searches the meetings through `MeetingStore` (every id through its allow-list), `server.rs` serves them with `rmcp`, and `setup.rs` builds what Settings → Connect your AI shows (the program's path and each client's setup) |
| `models.rs` | Catalog and download of the models (Parakeet v3, Silero VAD, voice separation, Whisper). Each file comes from a fixed commit or release tag and has its SHA-256, checked while the `.part` is written (D61) |
| `notes/prompts.rs` | Prompts, in English (D62), for final and live notes, Ask and quick notes (a title and a few bullets), vocabulary, the voice-names line and title extraction. They say which language to write in |
| `notes/templates.rs` | Note templates by meeting type (D32) and the "Automatic" one, where the AI picks (D36). Names, descriptions and structures of the built-in ones come from the locale files in the app language (`templates.<id>.*`, D62); the user's own are sent as written |
| `notes/providers.rs` | The AI connectors (D60): a registry (`CONNECTORS`) where each one declares its kind (`cli` or `http`), its fields (API key in the Keychain, URL, model, reasoning level, with defaults) and how it runs. HTTP: Claude API and any OpenAI-compatible server (local model, Gemini, OpenRouter, Groq, OpenAI). Command line, one `CliSpec` each (arguments, how the prompt goes in, how the answer is read, how to list models): Claude Code, Codex and Antigravity, run without tools, MCP servers or a saved session, from an empty folder, because the transcript is untrusted input (see [15-security-review.md](research/15-security-review.md)). `check` tests the connector without generating anything (D21) |
| `detection/` | Meeting detection (D64), on macOS and Windows, off by default. `macos.rs` reads which processes use the microphone from Core Audio's process list (`kAudioProcessPropertyIsRunningInput` and the bundle id; no permission needed). `wasapi.rs` reads the active audio sessions of every capture endpoint (WASAPI) and names each process by its executable (a WebView2 process counts as the app that started it). `Detector` holds the rules with no Tauri and no clock: a call is confirmed after 3 s on the microphone and over 20 s after the app lets go of it; it decides the panel (offer, or countdown) and when to stop a meeting recording that saw the call. A thread polls every 1.5 s while the setting is on and shows the panel window (`panel.html`) next to the tray icon: under it in the macOS menu bar, over it in a Windows taskbar at the bottom of the screen (`panel_position`) |
| `feedback.rs` | System description (`os_info`), non-personal setup summary and redacted log tail (`~` for the home folder) for "Report a problem" in About (D83). Sends nothing |
| `settings.rs` | Settings in JSON; API keys in the Keychain (`keyring`). Settings have a `version`; `migrate` brings older files up to date (version 3, D82: `autoNotes` off for new installs and for whoever has notes off; version 4, D84: `setupDone` is `true` for older files) |
| `i18n.rs` | The app language for the core's texts (D57): it builds in the UI's translation files (`src/i18n/locales/*.json`) and translates with `tr!("key", name = value)`. The language is `appLanguage` from the settings or, if empty, the system's (`sys-locale`). Used by the menu, the default titles, the messages that reach the window and the notes language |
| `state.rs` | Global state and actions: load the engine, start and stop, generate notes. `toggle_quick_note` is the quick note button and shortcut (D59): it starts a note of its own, marks and then saves a fragment of the recording in progress (`quick_mark`), or stops the note being recorded. A note skips the voice separation and only gets its AI cleanup if AI notes are on |
| `commands.rs` / `events.rs` | The contract with the UI |
| `lib.rs` | Startup: `nokoe --mcp` is handled first, before the builder: `mcp::run_stdio` serves the meetings over MCP and exits, with no window and without the single-instance plugin (D85). Otherwise, plugins (single instance, which must be the first one: opening the app again shows the window of the running instance and exits; log, opener, clipboard, dialogs, notification (sent from Rust only), and autostart with `--oculta`, which opens the app without showing the window), state and commands; on exit, the recording is saved (`ExitRequested`, and again on `Exit`, the only event Cmd+Q, logging out and an AppleScript quit reach) and then the models are freed (`Exit`) |
| `shell.rs` | Menu bar icon (with "● REC"), its menu and the global shortcuts (Ctrl+⌥+N window, Ctrl+⌥+R recording, Ctrl+⌥+K quick note) (one that another app already holds is logged as a warning and does not stop the app from starting). The menu shows the version, the status (with the recording time), record or stop, Quick note, recent transcripts, recent notes, copy the latest notes, the folder, open the window, settings and quit, in the app language; it is rebuilt when the recording, the engine, the meetings or the language change, always on a thread of its own (`tray-menu`, `refresh_tray` only asks for it): building it reads every meeting from disk, and every menu and tray call waits for the main thread, where the synchronous commands run. Command-line actions (`--toggle-recording`, `--start-recording`, `--stop-recording`, `--quick-note`, `--show`) arrive through the single-instance plugin when the app is open, or at launch; a recording or quick note they start shows a system notification (`notify_cli_start`, S23); there is no URL scheme, so a web page cannot start a recording |

## Threads during a recording

```
 "captura" thread (cpal)        "audio-mic" / "audio-system" threads    "transcripcion" thread
 ┌──────────────────┐  RawChunk  ┌──────────────────────────────┐  Job   ┌──────────────────┐
 │ mic stream       │──────────► │ resampling to 16 kHz         │──────► │ Parakeet (single,│
 │ system stream    │──────────► │ gap filling (clock)          │        │ shared across    │
 └──────────────────┘            │ safety WAV                   │        │ recordings)      │
                                 │ mic: echo cancellation       │        └────────┬─────────┘
                                 │   (reference: system audio)  │                 │ Transcribed
                                 │ levels · VAD + segmenter     │                 ▼
                                 └──────────────────────────────┘        "colector" thread
 "niveles" thread ──► audio-level event (10 Hz)                         · mic/system echo (text)
 live notes task (optional, every N min)                                · transcript.jsonl (every 2 s)
                                                                        · transcript-segment events
```

The quoted names are the thread names set in the code.

**Stopping** joins every thread in order: the streams are released, the channels flush the segmenter (the last sentence closes as final), the collector waits for pending transcriptions, and `meeting.json` is saved with the duration. The log says how long each of those waits took (`Stopping <id>: … after N ms`), so a slow stop shows where it waited. Then, if automatic notes are on (`autoNotes`, off for new installs, D82), the notes are generated in the background; a quick note always gets its cleanup (D59).

**Channel alignment.** Each channel counts its samples. If a device stops sending audio for more than 1 s, the gap is filled with silence so that the mic and system timestamps stay aligned with the clock. That is what makes echo detection work and keeps both WAVs the same length.

## Window (`src/`)

- `App.tsx`: sidebar with the sections (Recording, Transcripts, Notes, Models, Settings, About), the content, and a bottom bar with the model and the version (D46). When the window is narrow, the sidebar shrinks to icons. "Transcripts" is `meetings` in the code (`MeetingsView`, `MeetingDetailView`), as in the core and on disk (D49). "Notes" (D59) is the same list and the same detail view, filtered by `kind`: `MeetingsView section="notes"` shows the quick notes and Transcripts shows everything else; in the detail view, a note hides what only a meeting has (participants, voices, templates).
- `panel.html` and `panel.tsx`: the meeting detection panel (D64), a second page and window (`components/DetectionPanel.tsx`). The core creates the window hidden the first time it is needed: no decorations, always on top, on every Space, excluded from screen capture (`content_protected`), clickable without bringing the app forward (`accept_first_mouse`; on Windows it cannot take the focus, `focusable(false)`), and placed next to the tray icon (`shell::tray_rect`): under it in the macOS menu bar, over it in a Windows taskbar at the bottom of the screen. Its capability (`capabilities/panel.json`) allows listening to events and four commands: `get_app_info`, `get_settings`, `get_detection_panel` and `detection_action` (S22).
- `components/QuickNoteControl.tsx`: the "Quick note" button, in the Recording view, in the Notes list and in the quick note start card of the empty lists (D92). Its label follows `RecordingStatus` (`useRecordingStatus` in `hooks.ts`); `onToggled` tells the start card that it did its job
- `components/setup/`: the first-run setup (D84), shown in place of the app while `setupDone` is `false` (language, spoken languages and model download, macOS sound test, AI notes, and meeting detection).
- `components/setup/FeaturesStep.tsx`: the setup's last page (D92), after the steps and not counted as one: what else Nokoe does, one line each with where to find it, the places built from the window's own labels; meeting detection only where the setup has its step, and videos and podcasts not on Linux, where importing from a URL is not available.
- `i18n/`: the UI texts (D48, D57). `locales/<code>.json` has every text in one language; `index.ts` sets up i18next, picks the language (`appLanguage` or the system's, from `get_app_info`) and translates built-in template and model names by id. Components use `useTranslation()` and `t("section.key")`; texts with links or bold use `<Trans>`.
- `components/LanguagePicker.tsx`: chooses languages from a searchable list, the ARIA combobox pattern: the chosen ones as chips with ×, and a search that ignores case and accents and finds a language by its own name, its name in the app language or in English, its code or a few aliases (an exact match first, then the names that start with the text, then the ones that contain it). The arrow keys, Enter, Escape and Backspace work as in a menu; after a chip's × the focus goes to the search; `keepOne` keeps the last language. Used for "Languages you use" in Models and in the setup's languages step, with every language the transcription models know (`list_speech_models`, D91). `LanguageSelectOptions` gives the transcription-language lists the user's languages first. The names come from `Intl.DisplayNames` (`format.ts`, which also has the own names of Basque and Galician, missing in Chromium).
- `components/settings/SettingRow.tsx`: `SettingsSection` (uppercase title and card) and `SettingRow` (name, explanation behind an ⓘ, and the control on the right), the building blocks of Settings and About.
- `components/LiveLevels.tsx`: the Recording view's meters. They listen to `audio-level` themselves, so a level (10 a second) never re-renders the transcript, and only while the page is visible (`usePageVisible` in `hooks.ts`): Tauri sends an event only to the webviews that listen to it, so a hidden window gets none. The main window also asks WebKit not to throttle or suspend its page while hidden (`"backgroundThrottling": "disabled"` in `tauri.conf.json`, macOS 14 or later), as a precaution: the live transcript has to keep up during a recording nobody is watching. When the window is shown again, or opened during a recording, the Recording view catches up with the core's live transcript (`get_live_transcript`).
- "Open at login" uses Tauri's `autostart` plugin from the window itself (`GeneralSettings.tsx`); it is stored in the system, not in `settings.json`.
- `components/Tooltip.tsx`: a tooltip that shows at once on hover or keyboard focus and hides on Escape, drawn in a portal so the scrolling panels do not clip it; its text is always the element's accessible description, even while hidden. `components/ModelScale.tsx` uses it for the Models view's grade chips and speed bars, and has the "How models are graded" legend next to the view's title (D40).
- The window has a strict CSP (`tauri.conf.json`: its own assets and IPC only, no remote images) and only the permissions it calls (`capabilities/default.json`), its app commands included: every command is declared in `build.rs` and granted per window (S22). Anything new it needs, for example another plugin command, has to be added there. See [15-security-review.md](research/15-security-review.md).
- `components/MeetingsView.tsx`: the Transcripts and Notes lists (D59), with search, Import audio and Import from URL. When the list on screen answers an empty search and has nothing, it shows start cards instead of a one-line message (D92); while a cleared search loads, the screen keeps the last result and the search field. In Transcripts: record a meeting (it shows the Recording view), import an audio file, transcribe a video or podcast from a link (not on Linux, `AppInfo.platform`, where importing from a URL is not available, D58), and a quick note, which then shows the Notes list; in Notes, only the quick note card, which holds the list's Quick note button until there is a note.

## UI ↔ core contract

### Commands (`commands.rs` ↔ `src/api.ts`)

| Command | Returns |
|---|---|
| `get_app_info` | Name, version, shortcuts (window, recording, quick note), meetings folder, logs folder, the app language that matches the system (`systemLanguage`) and `platform` (`macos`, `windows`, `linux`) |
| `get_model_status` / `download_models` | Model status (`ready`: Silero and the chosen model, or Parakeet, are on disk; `downloading`: a model download is running) / downloads whatever is missing |
| `get_engine_status` | `not-loaded`, `loading`, `ready` or `error` |
| `get_recording_status` | `idle`, `recording` or `stopping` + session data |
| `start_recording` / `stop_recording` | `SessionInfo` / `MeetingMeta` |
| `list_meetings(query?)` / `get_meeting(id)` | Summaries (filtered by title, notes and transcript, ignoring accents) / detail with segments and notes. Everything is listed, quick notes included: each summary has its `kind` and, for notes, a `preview`; the window filters by `kind` |
| `toggle_quick_note` / `cancel_quick_note` | Quick note (D59): `QuickNoteOutcome` (`started`, `marked` or `saved`, with the note's id) / discards the start of a fragment. The same action as the shortcut: it depends on whether something is recording |
| `get_live_transcript` | `LiveTranscript` (`{ meetingId, segments }`): the final sentences of the recording in progress so far, or `null` when nothing is recording. The Recording view catches up with it when the window is shown again or opened during a recording (main window only) |
| `rename_meeting(id, title)` | `MeetingMeta` |
| `set_participants(id, participants)` | `MeetingMeta` with the participants, without empty or duplicate entries (D28) |
| `diarize_meeting(id)` | Separates the voices of a saved meeting; number of people, or `null` if the models are missing (D31) |
| `set_speaker_name(id, speaker, name)` | `MeetingMeta` with the name of a detected person (empty to remove it) |
| `accept_speaker_suggestions(id)` | `MeetingMeta` with the names suggested by the AI already accepted (D35) |
| `dismiss_speaker_suggestion(id, speaker)` | `MeetingMeta` without that person's name suggestion |
| `get_questions` / `ask_meeting(id, question)` / `clear_questions(id)` | Conversation with the AI about a meeting (D33) |
| `export_meeting(id)` | Opens the save dialog from the core (the window passes no path, D61), proposes `<date> <title>.md` and saves the meeting as Markdown: YAML header (`title`, `date`, `duration`, `source`, `participants`, D78), notes and transcript. Returns the path, or `null` if the user cancelled; the path is also checked to be an absolute `.md` file in an existing folder. With `exportFolder` set in the settings, the core also exports it on its own when the notes are generated, when it is renamed, when the voices are separated, and when their names or the participants change (`state::auto_export`, D38) |
| `export_subtitles(id)` | The same with subtitles: the core's save dialog offers `.srt` and `.vtt`, and the transcript is written in the chosen format, each sentence in cues of at most two lines of 42 characters, and who speaks, when there is more than one voice, in the app language (`meetings::export_subtitles`, D79). A `-->` in a cue's text becomes `→`, so a name or a sentence cannot start a cue of its own, nor a tag in a `.vtt` file, which writes `&`, `<` and `>` as `&amp;`, `&lt;` and `&gt;` (S32). Returns the path or `null` |
| `get_storage(days)` / `delete_meeting_audio(id)` / `delete_old_audio(days)` | Space used by meetings and models / moves audio to the Trash, for one meeting or for those older than N days (D34) |
| `list_templates(lang?)` / `set_meeting_template(id, template)` | Note templates, built-in and custom (`customTemplates` in the settings, D37), with their structure in the language `lang` or the app's / picks the one for a meeting (`null`: the default one) (D32) |
| `delete_meeting(id)` | Moves the meeting folder to the Trash (refuses to delete the one being recorded) |
| `generate_notes(id)` | Notes in Markdown |
| `open_meeting_folder(id)` / `open_meetings_folder` | Opens a meeting's folder / the folder with all of them in Finder |
| `import_audio(path)` / `import_extensions` | Imports an audio file as a new meeting and returns its id: it is saved as `system.wav`, transcribed, and then goes on as when a recording stops (voices, and notes if automatic notes are on) / extensions for the file dialog (D39) |
| `import_url(url)` | Imports the audio of a URL (YouTube, Vimeo, podcasts…): fetches or updates yt-dlp, downloads the audio into a temporary folder and goes on as `import_audio`, with the video's title and date and the URL in `meeting.json` (`sourceUrl`). Returns the meeting id (D52, D58) |
| `list_speech_models` / `download_speech_model(id)` / `delete_speech_model(id)` | Catalog of transcription models with what is downloaded / downloads one (progress in `model-download`, the end in `model-download-ended`) / deletes a Whisper model that is not in use (D40). Changing `speechModel` or `transcriptionLanguage` in `save_settings` reloads the engine |
| `retranscribe_meeting(id, model, language)` | Transcribes a meeting again from its WAVs with another model or language; saves `transcript.anterior.jsonl` and goes on with voices and notes (D40) |
| `open_logs_folder` | Opens the logs folder (About). The path comes in `get_app_info` (`logsDir`) |
| `get_feedback_info` | `FeedbackInfo` (system, non-personal setup summary and redacted log tail) for "Report a problem" in About (D83); main window only |
| `get_settings` / `save_settings(settings)` | `Settings`. Changing `appLanguage` switches the core's language and rebuilds the menu |
| `list_connectors` | The AI connectors with their fields and defaults (`ConnectorInfo`), from which the window builds the notes settings (D60) |
| `get_secrets_status` / `set_secret({account, value})` | Which keys are in the Keychain, by account (never their value). Only the accounts the connectors declare can be written |
| `check_notes_provider(settings)` | `ProviderCheck`: `ok`, `warning` or `error`, a message and the available models. Generates nothing (D21) |
| `list_microphones` | The input devices (`{ name, isDefault }`), for "Microphone" in Settings |
| `test_audio` | Opens the microphone and system audio for 6 s during the first-run setup (D84), emits `audio-level` events and returns `AudioCheck` (main window only) |
| `open_privacy_settings(pane)` | Opens macOS System Settings to `microphone` or `systemAudio` (fixed URLs, main window only, D84) |
| `list_meeting_apps` | The apps meeting detection can watch (`{ id, name }`), for Settings and the first-run setup; empty outside macOS and Windows, and without FaceTime on Windows (D64) |
| `get_detection_panel` / `detection_action(action)` | What the detection panel shows now (`DetectionPanel`) / its buttons: `record`, `dismiss` ("Not now") or `keep` ("Keep recording") |
| `get_mcp_setup` | `McpSetup`: the program to start with `--mcp` (the AppImage on Linux when the app runs from one) and the setup for Claude Desktop, Claude Code, Codex and Gemini CLI, with `windows` (the commands are for Command Prompt) and `temporary` (a disk image or App Translocation), for Settings → Connect your AI (D85); main window only |

### Events (`events.rs` ↔ `EVENTS` in `src/api.ts`)

| Event | Payload |
|---|---|
| `recording-state` | `RecordingStatus`: with `session.kind` and, while a quick note is being taken from the recording, `quickNote` (`{ startMs, startedAt }`) |
| `quick-note-saved` | `{ meetingId, title }`: a quick note exists (D59); its AI cleanup follows, and `meetings-changed` is emitted when it is ready |
| `audio-level` | `{ mic, system }` (0..1), ~10 Hz |
| `transcript-segment` | `{ meetingId, segment, isFinal }`: drafts and final sentences; also re-sends a sentence when it turns out to be echo |
| `transcript-segment-removed` | `{ meetingId, id }`: draft whose final sentence came out empty |
| `live-notes` | `{ meetingId, markdown }` |
| `notes-status` | `{ meetingId, status: generating/ready/error, error }` |
| `model-download` | `{ file, downloadedBytes, totalBytes }` |
| `model-download-ended` | `{ error }`: a model download finished (`error` is `null`) or failed, with the text its command returns. The Recording view's download card (`ModelSetup`), which offers the model chosen in Settings, follows a download it did not start this way, such as the setup's when the setup ends first (D84) |
| `engine-status` | `EngineStatus` |
| `app-warning` | Text to show as a warning |
| `detection-panel` | `DetectionPanel`: `{ kind: "hidden" }`, `{ kind: "offer", app }` or `{ kind: "ending", app, stopAt }` (milliseconds since the epoch), D64 |
| `meetings-changed` | — (reload the lists) |
| `navigate` | `{ view: settings/meetings/meeting/notes/note, meetingId }`: the menu bar icon's menu asks to show a view |
| `retranscribe-progress` | Same as `import-progress`, with the model name in `file`: progress of "Re-transcribe" |
| `import-progress` | `{ file, stage: preparing/downloading/decoding/transcribing/done/error, progress, meetingId, error }`: progress of "Import audio" and "Import from URL" (`preparing` is fetching yt-dlp and `downloading` the audio; both only for a URL) |

## Data on disk

```
~/Library/Application Support/app.nokoe/
  models/
    parakeet-tdt-0.6b-v3-int8/   int8 encoder/decoder, nemo128.onnx, vocab.txt (~670 MB)
    silero_vad_v4.onnx           (~1.8 MB)
    diarizacion/                 segmentation-3.0.onnx and wespeaker_en_voxceleb_CAM++.onnx (~35 MB, optional)
    yt-dlp/                      yt-dlp_macos (~37 MB), downloaded the first time a URL is imported (D58)
  meetings/
    2026-12-04_173000/
      meeting.json      kind (meeting, import or note), title, start, end, duration, participants, voice names and, if imported from a URL, `sourceUrl`; the title, participants and voice names always on one line (S32)
      transcript.jsonl  one final sentence per line (with channel, times, echo flag and person)
      notes.md          final notes
      live-notes.md     latest live notes
      preguntas.json    conversation with the AI about the meeting (if any)
      mic.wav           microphone (16 kHz)
      system.wav        system audio (16 kHz)
~/Library/Application Support/app.nokoe/settings.json   (config folder)
Keychain: service "app.nokoe", accounts anthropic-api-key / openai-api-key
~/Library/Logs/app.nokoe/                               logs
```

Quick notes (D59) live in the same folder and with the same files; one taken from a recording has no WAVs.

## Tests

The strategy is in D22 and the commands in [development.md](development.md#tests). In short:

- `cd src-tauri && cargo test`: core unit tests and the integration test of the recording pipeline (synthetic audio, fake engine, no mic).
- `npm test`: UI component tests with Vitest and a fake core (`src/test/core.ts`).
- `cd src-tauri && cargo test --test real_model -- --ignored`: speech generated with `say` → Silero → Parakeet, with the real models.
- `cargo run --release --example transcribe_wav -- file.wav [--notes claude-cli] [--vocabulary "…"]`: the real pipeline on a WAV, without the UI.
- `npm run dev` and open http://localhost:1420: the UI with a **mock core** (`src/dev/mockCore.ts`) that simulates a recording. It is not included in builds.
- Manual testing with real audio: [manual-testing.md](manual-testing.md).
