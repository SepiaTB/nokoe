# Privacy

Nokoe runs on your computer. Its authors do not run any server for it and collect nothing: no accounts, no analytics, no crash reports.

## What stays on your computer

- **Audio.** The microphone and the system audio are recorded to two WAV files in the app's data folder (on macOS, `~/Library/Application Support/app.nokoe/meetings/`). Transcription, voice separation and echo cancellation run locally.
- **Transcripts, notes and the questions you ask about them,** in the same folder, as plain files you can open, back up or delete.
- **Settings,** in the app's configuration folder. **API keys** are stored in the system keychain, never in files.
- **Logs,** in the system's logs folder. They describe what the app did (devices, timings, errors) and contain no meeting content.

## What leaves your computer, and when

- **The transcript text, to the AI service you choose,** only if AI notes are on: when notes are generated, live notes are updated, a quick note is cleaned up, or you ask a question. Notes are generated when you press Generate notes in a transcript, or after each recording, import or re-transcription if you turn on Generate automatically when a recording ends (off by default). It goes with your own account to that service (Claude, OpenAI, Gemini…) under its own terms. With a local model (Ollama, LM Studio), nothing leaves the computer. The audio is never sent.
- **What your own AI reads, if you connect it** (Settings → Connect your AI): the AI app you connect (Claude Desktop, Claude Code, Codex…) starts Nokoe's reader on your computer and gets the titles, notes and transcripts it asks for, which it sends to its provider with your account, under its terms. Nokoe opens no network port for it, and the reader cannot change or delete anything.
- **Downloads you ask for:** transcription and voice separation models (from Hugging Face and GitHub), yt-dlp (from its GitHub releases), and the audio of a URL you import (from that site, through yt-dlp).
- **A bug report or an idea, only if you submit it.** About → Report a problem… and Suggest an idea open a GitHub form in your browser. Report a problem first shows you what it fills in (the version, your system, your setup and the end of the log, with your home folder as ~) and lets you change it or leave the log out. The app itself sends nothing; GitHub receives it only when you submit the issue, and issues are public.
- **An issue the maintainer accepts** is read by Claude, Anthropic's AI, under the maintainer's account, to draft a plan for it (D90). That is the issue's public text, through the project's GitHub workflow; the app sends nothing.
- **Meeting detection,** if you turn it on, asks the operating system which apps are using the microphone. That stays on the computer.

## Other people in your recordings

Recordings and transcripts contain other people's voices and words. Telling them, and asking for their consent where the law requires it, is up to you: see "Responsible use" in the [README](README.md#responsible-use).

## Deleting your data

Delete a transcript from the app (it goes to the Trash), or delete its audio only. Everything else is in the folders above; removing them leaves nothing behind.
