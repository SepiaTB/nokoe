<p align="center">
  <img src="docs/images/icon.png" width="128" height="128" alt="Nokoe icon">
</p>

<h1 align="center">Nokoe</h1>

<p align="center">
  <strong>Meetings, videos and voice notes, transcribed on your Mac, with the notes already written.</strong><br>
  Teams, Meet, Zoom, a YouTube link or a voice memo. No bots in the call, right from the menu bar.
</p>

<p align="center">
  <img alt="macOS 14.6 or later" src="https://img.shields.io/badge/macOS-14.6%2B-1d1d1f?logo=apple&logoColor=white">
  <img alt="Apple Silicon" src="https://img.shields.io/badge/Apple%20Silicon-arm64-555">
  <img alt="On-device transcription" src="https://img.shields.io/badge/transcription-on%20device-2e8540">
  <a href="https://github.com/SepiaTB/nokoe/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/SepiaTB/nokoe?label=release&color=c8432b"></a>
  <img alt="Version 0.26.0, on main" src="https://img.shields.io/badge/version-0.26.0%20(main)-8a4fd8">
</p>

<p align="center">
  <strong>English</strong> · <a href="README.es.md">Español</a> · <a href="README.ca.md">Català</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/meeting-dark.png">
    <img src="docs/images/meeting-light.png" width="720" alt="A saved transcript with its notes: summary, decisions and tasks">
  </picture>
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/recording-dark.png">
    <img src="docs/images/recording-light.png" width="236" alt="Recording: phrases from Me and Others appearing as people speak">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/notes-dark.png">
    <img src="docs/images/notes-light.png" width="236" alt="Notes: a quick note with its title and bullet points">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/settings-dark.png">
    <img src="docs/images/settings-light.png" width="236" alt="Settings: choosing the AI that writes the notes">
  </picture>
</p>

> [!NOTE]
> Early days: the app is used every day on the Mac. Windows builds and runs, and Linux is experimental. Download it from [Releases](../../releases/latest) or [nokoe.app](https://nokoe.app).

## What it does

- 🎙️ **Knows who is speaking, with zero setup.** It records your microphone as Me and your computer's audio as Others, separately, so it works with any video call app: no bots, no per-app integrations.
- ⚡ **Transcribes as people speak.** Each phrase shows up as a draft and is finalized at the next pause.
- 🔒 **Audio never leaves your Mac.** Transcription runs locally with Parakeet v3, about 30× faster than real time, in 25 European languages. For Catalan and other languages, download a Whisper model from the app itself.
- 📝 **Notes from the AI you prefer.** When you ask for them, or on their own when each meeting ends if you turn that on (or live, every few minutes): summary, decisions, tasks and open questions. With Claude Code, Codex, Antigravity, the Claude API, a local model (Ollama, LM Studio) or Gemini, OpenRouter, Groq or OpenAI.
- 🔁 **Works without headphones too.** It cancels speaker echo, like Teams or Meet do, so what others say never shows up as yours.
- 👥 **Who said what.** When the meeting ends, it tells the other voices apart as Person 1, Person 2… and the AI suggests their names from context.
- 💬 **Ask the meeting.** "Which tasks are mine?", "what did we decide about…?": the AI answers from the transcript and notes, citing the minute.
- 🤖 **Ask your own AI about your meetings.** Connect Claude Desktop, Claude Code, Codex or Gemini CLI in Settings → Connect your AI: they can list, search and read your transcripts and notes, read-only, even with Nokoe closed. What they read goes to their provider.
- 🗒️ **Quick notes.** To capture just one moment (a brainstorm, some feedback, someone explaining how to write a prompt) without transcribing the whole meeting: press Ctrl+⌥+K, speak, press it again. You get a note with a title and a few bullet points, in its own list. During a recording, it takes only that fragment.
- 🔔 **Notices your meetings.** Turn on Meeting detection in Settings: when Teams (or Zoom, Slack, Webex, FaceTime or your browser, the ones you tick) starts using the microphone, a small panel offers to record, and when the call ends the recording stops on its own. It only looks at which app uses the microphone, never records without your click, and doesn't show up when you share your screen. On Mac and Windows (FaceTime only on Mac).
- 📱 **In person too.** Record on your phone and import the audio: it is transcribed like any other meeting.
- 🔗 **Videos and podcasts too.** Paste a URL (YouTube, Vimeo, podcasts and hundreds of sites): the app downloads the audio with yt-dlp, which it fetches and updates by itself, and transcribes it. Downloading content is your responsibility, under each site's terms.
- 🗂️ **All your transcripts at hand.** Searchable history, note templates (the AI picks the right one, or you write your own), Markdown export, also automatic to your Obsidian folder, subtitles (.srt or .vtt) for videos, and one folder per transcript with the audio.
- 🌍 **In English, Spanish or Catalan.** The app follows your system's language, or the one you pick in Settings, and the AI writes the notes in it.

## How it works

```mermaid
flowchart LR
  mic["🎙️ Microphone<br>Me"] --> vad["Silero VAD<br>splits into phrases"]
  sys["🔊 System audio<br>Others"] --> vad
  vad --> asr["Parakeet v3<br>on your Mac"]
  asr --> tr["Live<br>transcript"]
  tr --> ai["The AI you choose<br>gets text only"]
  ai --> notes["Notes<br>summary · decisions · tasks"]
```

The app lives in the menu bar. Ctrl+⌥+R starts and stops recording from anywhere, Ctrl+⌥+K takes a quick note and Ctrl+⌥+N shows or hides the window.

Shortcuts, Raycast or a script can drive it too, by running the app with an action: `--toggle-recording`, `--start-recording`, `--stop-recording`, `--quick-note` or `--show`. For example:

```bash
/Applications/Nokoe.app/Contents/MacOS/nokoe --toggle-recording
```

If the app is open, it does it without showing the window; if not, it opens and does it once the model has loaded. Only a program on your Mac can do this: there is no link a web page could use. When one of these actions starts a recording or a quick note, a notification says so, in case it wasn't you.

## Privacy

- **Audio never leaves your Mac.** It is transcribed locally and stored in `~/Library/Application Support/app.nokoe/meetings/`.
- **Import from a URL downloads yt-dlp** from its GitHub releases the first time, checks it against the release's checksums and their signature, and runs it only on the address you type. Nothing of your audio is sent anywhere.
- **The AI only gets the transcript text**, and only when notes are generated: when you press Generate notes, or after each recording if you turn that on. With a local model, nothing leaves your Mac.
- **Your own AI, if you connect it,** reads only what it asks for and sends it to its provider. Nokoe opens no network port for it.
- **API keys are stored in the macOS Keychain**, never in files.

The details are in [PRIVACY.md](PRIVACY.md).

## Responsible use

Nokoe is a tool, and how it is used is up to whoever uses it:

- **Recording other people.** In many places the people in a call must be told, or must agree, before it is recorded. Check what applies where you and they are, and tell them.
- **AI services.** The notes are written by the service you connect, with your own account, its costs and its terms. Watch your usage if it is paid.
- **Downloaded content.** Importing from a URL is subject to each site's terms and to copyright.

The software is provided "as is", without warranty, as the [license](LICENSE) says.

## Installation

You need an Apple Silicon Mac with macOS 14.6 or later. There is also a Windows installer, and Linux packages that are still experimental.

Download the `.dmg` of the latest version from [Releases](../../releases/latest), open it and drag Nokoe to Applications. The app is not signed (D76), so the first time macOS says it cannot check the developer: go to System Settings → Privacy & Security → "Open Anyway". On Windows, SmartScreen warns the same way: "More info" → "Run anyway".

To build it yourself instead, you need Rust, Node.js, the Xcode Command Line Tools and `cmake` (`brew install cmake`):

```bash
npm ci
npm run tauri build -- --bundles app,dmg
open src-tauri/target/release/bundle/dmg/*.dmg
```

Drag the app to Applications. More details, including signing and permissions, in [Building on macOS](docs/building-macos.md).

## Getting started

1. **Open Nokoe** from Applications or Spotlight. It shows up in the menu bar, not in the Dock.
2. **Follow the short setup** the first time: the app language, the languages spoken in your meetings (it downloads the transcription model that knows them, about 670 MB for Parakeet), a sound test so macOS asks for the microphone and system audio permissions, which AI writes the notes, if any, and meeting detection. Every step can be skipped and changed later in Settings.
3. **Click Start recording** or press Ctrl+⌥+R.
4. **To get notes**, choose an AI in the setup or later in Settings. Then press Generate notes in a transcript, or turn on Generate automatically when a recording ends.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/setup-dark.png">
    <img src="docs/images/setup-light.png" width="480" alt="First-run setup: choosing the app language">
  </picture>
</p>

The app speaks your system's language (English, Spanish or Catalan, otherwise English). To change it, use App language in Settings.

## Roadmap

- [x] Microphone and system capture, live transcription and echo cancellation
- [x] AI notes, swappable providers and custom vocabulary
- [x] Searchable history, note templates, asking a meeting and Markdown export
- [x] Telling apart the voices in Others
- [x] AI-suggested names for the voices, automatic template, your own templates and export to a folder
- [x] New look, with a sidebar
- [x] Import audio recorded on your phone
- [x] Import from a URL (YouTube, Vimeo, podcasts…) with yt-dlp
- [x] Choose the transcription model, with Whisper for Catalan (on Mac and Windows)
- [x] Interface in English, Spanish and Catalan
- [x] Quick notes, with their own list
- [x] Meeting detection: offers to record when Teams opens the microphone (on Mac and Windows)
- [x] Public repository, the first release for Mac, Windows and Linux, and the page [nokoe.app](https://nokoe.app)
- [ ] In-app updates
- [ ] AI notes on demand, a first-run setup, and reporting a problem from the app
- [ ] Connect your own AI (Claude, Codex, Gemini…) to your meetings, through MCP
- [ ] Windows tried in depth, with meeting detection

See the [roadmap](docs/roadmap.md) for the full status, the [backlog](https://github.com/SepiaTB/nokoe/issues?q=is%3Aissue+is%3Aopen+label%3Aready) for the tasks with a plan, and the [CHANGELOG](CHANGELOG.md) for what changed in each version.

## Development

Commands, code structure and tests: [docs/development.md](docs/development.md); every document, by who it is for: [docs/README.md](docs/README.md). How to report a bug or propose a change: [CONTRIBUTING.md](CONTRIBUTING.md); tasks ready to take, each with a plan, also for AI coding agents: the [backlog](https://github.com/SepiaTB/nokoe/issues?q=is%3Aissue+is%3Aopen+label%3Aready) and [AGENTS.md](AGENTS.md); security problems: [SECURITY.md](SECURITY.md). Usage questions (sharing the microphone with Teams, headphones, languages): [docs/faq.md](docs/faq.md). Design decisions and their reasons: [docs/decisions.md](docs/decisions.md).

Built with [Tauri](https://tauri.app) (Rust core, React + TypeScript window), [`cpal`](https://github.com/RustAudio/cpal) for audio and [`transcribe-rs`](https://docs.rs/crate/transcribe-rs) for Silero VAD and Parakeet.

## Credits

- [Meetily](https://github.com/Zackriya-Solutions/meetily) and [Handy](https://github.com/cjpais/Handy) (MIT) were the reference for capture, VAD and transcription. No code was copied from either.
- Parakeet TDT v3 is by NVIDIA; the ONNX conversion is by [istupakov](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx).
- [Silero VAD](https://github.com/snakers4/silero-vad).
- The libraries, models and tools it uses, with their licenses: [THIRD_PARTY.md](THIRD_PARTY.md).

## License

[MIT](LICENSE).
