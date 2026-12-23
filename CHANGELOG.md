# Changelog

The changes in each version of Nokoe (called meeting-notes until 0.20.0). The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [SemVer](https://semver.org/).

Every batch of changes bumps the version, even if it isn't released (D27): the version shown in the app tells you which build you have open. Versions published as releases are under GitHub → Releases. See [docs/releasing.md](docs/releasing.md#versions-during-development).

## [0.28.1] - 2026-12-23

### Fixed

- A long recording with the window closed uses less CPU, and when you open the window it has the whole live transcript, also in the middle of the recording.

## [0.28.0] - 2026-12-23

Twelve backlog tasks, implemented by AI agents from their plans and reviewed before merging (D81).

### Added

- With no transcripts yet, the Transcripts list shows what you can do, each with its button: record a meeting, import an audio file, transcribe a video or podcast from a link (YouTube and others; not on Linux) or take a quick note. An empty Notes list shows the quick note (D92).
- The first-run setup ends with a page on what else Nokoe does and where to find it: transcribing videos and podcasts from a link (not on Linux), quick notes, asking a transcript, exporting, AI notes and, on macOS and Windows, meeting detection (D92).
- Models: pointing at a grade or at the speed bars, or reaching them with Tab, explains what they mean, and the "?" next to the title shows the whole scale. The grades are rough estimates from published results, and the speeds are for a Mac with Apple Silicon.

### Changed

- Languages you use, in Models, is a searchable list, and so is the setup's languages step: type part of a language's name, with or without accents ("catala", "catalan" or "ca" all find Català), or another usual name for it (castellano, holandés, vasco, valencià), and pick it with the arrow keys and Enter, or with a click.
- Every language Whisper knows, about 100, in those lists and in the transcription-language ones, by their own names and with their names in the app language (D91). Parakeet counts its 25 European languages, so Dutch, Polish or Swedish keep the faster model. The transcription-language lists show your languages first.
- The download page has one button for your system and an arrow with every download: Mac (Apple Silicon), the Windows installer, the Linux AppImage and .deb, and all the files on GitHub.
- The download page shows four things Nokoe does with a screenshot each (who says what as it is said, notes from the AI you already use, videos and podcasts from a link, and asking the transcript), and the rest in a short list (D92).
- The READMEs start with four highlights, three of them with a screenshot, and list the rest briefly (D92).

### Fixed

- The app no longer freezes when you cancel a quick note, rename or delete a transcript, or change the app language during a recording.
- After the first-run setup, the Recording view shows the download of the model you chose there, with its progress, instead of offering Parakeet; if that download fails, it says why and offers it again.
- Voice names, participants and titles stay on one line: a line break or another control character in them becomes a space, also in transcripts saved before. A name the AI suggested from what a video said could otherwise add lines of its own to the transcript sent to the AI and to the Markdown export (security review S32).
- Subtitles: a `-->` in a name or a sentence is written as `→`, so no text can start a cue of its own, and `.vtt` files escape `&`, `<` and `>`, so a voice named `R&D <team>` shows as typed in them (S32).
- Models: with many languages chosen, the name of each model no longer loses its width to the grades, which now go on several lines.
- In a low window, each step of the first-run setup opens at its top, not halfway down.

## [0.27.0] - 2026-12-23

Three more backlog tasks, implemented by AI agents from their plans and reviewed before merging (D81).

### Added

- Connect your own AI: `nokoe --mcp` lets Claude Desktop, Claude Code, Codex, Gemini CLI or any MCP app list, search and read your transcripts and notes, read-only, even with Nokoe closed. Settings → Connect your AI gives each app's setup (D85).
- Meeting detection on Windows: when Teams, or another app you tick, starts using the microphone, a panel next to the tray icon offers to record, and the recording stops on its own when the call ends (Settings → Meeting detection, off by default). The first-run setup offers it on Windows too (D64).

### Changed

- Exported Markdown uses English property names: `title`, `date`, `duration`, `source` and `participants` instead of `titulo`, `fecha`, `duracion`, `fuente` and `participantes`, and the transcript is under `## Transcript`, with "Me", "Others" and "Person N" for who speaks. **If you use Obsidian**, searches, Dataview queries or templates that use the old property names need the new ones. Files exported before keep the old names until that transcript is exported again; with an export folder, that happens the next time its notes, title, participants or voice names change (D78, D79).
- Subtitles with more than one voice name the speakers in the app's language, as the window does.
- The notes name the people the AI recognizes the way the app does in your language: "Ana (Person 2)" in English, "Ana (Persona 2)" in Spanish. Before, English notes said "Persona".

## [0.26.0] - 2026-12-06

Three more backlog tasks, implemented by AI agents from their plans and reviewed before merging (D81).

### Added

- A short setup the first time the window opens: the app language, the languages spoken in your meetings (which pick and download Parakeet or Whisper), a sound test so macOS asks for the microphone and system audio permissions, AI notes and meeting detection. Every step can be skipped and changed later in Settings. People who already use the app don't see it (D84).
- Report a problem and Suggest an idea, in About. Report a problem shows what it will fill in (version, system, setup and the end of the log) so you can edit it, then opens GitHub's bug form in your browser. The app sends nothing (D83).

### Changed

- AI notes on demand. New installs no longer send every transcript to the AI: press Generate notes in a transcript, or turn on Generate automatically when a recording ends in Settings. If you already had automatic notes, nothing changes. Settings now say plainly when the transcript goes to the AI service (D82).

## [0.25.0] - 2026-12-06

The first version built from backlog tasks, implemented by an AI agent from their plans and reviewed before merging (D77, D81).

### Changed

- macOS asks for the microphone and the system audio in your system's language: English, Spanish or Catalan. Before, the request was in Spanish for everyone. macOS's own dialogs and menus in the app (the file dialogs, the right-click menu) follow your system's language too.
- When Shortcuts, Raycast or a script starts a recording or a quick note from the command line, a notification says so, so no program can record through Nokoe without you noticing. Nothing changes in how you set them up.
- Each window of the app can only ask the core for what it uses. The meeting detection panel can no longer reach recordings, transcripts, settings changes or API keys (security review S22). Nothing changes in how the app works.

### Fixed

- Quitting the app after using Whisper no longer ends with a "quit unexpectedly" report on macOS.
- Quitting during a recording any other way than Quit in the menu bar (Cmd+Q, logging out, shutting down the Mac) now saves the recording too.

### Security

- Importing audio or a URL longer than 6 hours is refused with a clear message, instead of filling the memory (S26).
- Audio with a sample rate above 192 kHz is refused with a clear message before it is read (S26).
- yt-dlp is never replaced by an older version than the one installed, even if its latest release offered one (S25).

## [0.24.0] - 2026-12-06

### Changed

- Links in the notes show the site they go to next to them, and the full address when you hover over them. The notes are written by an AI from what was said, so a link's text could hide where it leads.
- Codex writes the notes with all its tools turned off: it can no longer run commands or read files, even if something said in a meeting asks it to. A Codex too old to list its tools is not used for the notes. Update it if that happens.
- The example in Settings → Transcription → Corrections is now "Ikker = Iker".

### Fixed

- Exporting subtitles of a transcript without spaces, such as Chinese or Japanese, closed the app.
- A web address ending in a backslash broke the exported file's properties in Obsidian.
- A transcription language that is not a language code is refused instead of making Whisper close the app.
- When a command-line connector fails, the error shows only its error line, not everything it printed (Codex repeats the transcript there), so the transcript does not end up in the log.

## [0.23.0] - 2026-12-06

### Changed

- The "Me" and "Others" labels in transcripts are now indigo and moss green, to go with the new logo and colors (D73).

### Fixed

- Building on Windows names the right installer file, and the tests pass on Windows.

## [0.22.0] - 2026-12-05

### Changed

- A new logo for Nokoe: a brush-painted ensō with 声 (voice) and a small red seal with 残 (to keep), the meaning of the name. It is the app icon, the menu bar icon and the icon of the window, the READMEs and the download page (D73).
- The app's colors follow the logo: ink and paper tones instead of blue, in light and dark mode. Red is still only for recording.

## [0.21.0] - 2026-12-05

### Changed

- The app is now called **Nokoe**, from Japanese *nokosu* (to keep) and *koe* (voice): the voice that is kept (D72). On the first launch it moves everything meeting-notes left: transcripts, notes, audio, downloaded models, settings and logs, your API keys in the Keychain, and "Open at login" if it was on. macOS asks once more for microphone and system audio permission, because it ties them to the app. Quit meeting-notes before opening Nokoe, and delete it from Applications afterwards.

### Added

- Whisper models on Windows, running on the CPU, so Catalan and the other languages Parakeet does not know can be transcribed there too. The Models screen says it is slower than on a Mac (D71).

## [0.20.0] - 2026-12-05

### Added

- New note templates for content that is not a meeting: "Class or training" (key concepts, examples, review questions), "Podcast or conversation" (who says what, quotes), "Voice memo" (ideas and things to do) and "Talk or presentation", which replaces "Talk, class or podcast". "Automatic" picks them on its own: a YouTube explainer now gets "Class or training" (D67).
- Choose the microphone in Settings → Transcription; if it is not connected when you record, the system's default is used and the recording says so.
- Export a transcript as subtitles (.srt or .vtt), for example for an imported video: short cues of up to two lines, with who speaks when there are several voices.
- Start, stop or take a quick note from Shortcuts, Raycast or a script: run the app with `--toggle-recording`, `--start-recording`, `--stop-recording`, `--quick-note` or `--show`.
- Corrections for words the transcription keeps getting wrong (Settings → Transcription), one `wrong = right` per line: they fix the transcript itself, so the notes, Ask and the exports use the right spelling.

### Changed

- In a transcript, each action is next to what it changes: the template and "Regenerate notes" under the Notes tab, and "Re-transcribe" in the Transcript tab, instead of an icon at the top that looked like "regenerate".

### Fixed

- Claude Code, Codex and Antigravity are found when they were installed with npm under nvm (or Volta, Bun…), not only with Homebrew or their own installers.

### Security

- yt-dlp is installed or updated only if its release checksums carry a valid signature by yt-dlp's own key, so a tampered release is refused (D58, D67).

## [0.19.0] - 2026-12-05

### Added

- The app in Catalan: the window, the menu bar menu, the messages and the built-in templates, so the notes come out in Catalan too. Choose it in Settings → General → App language; a Mac in Catalan opens the app in Catalan.

## [0.18.0] - 2026-12-05

### Changed

- The notes know what the transcript is: a call recorded with the app, an imported file or a video from a URL. "Automatic" no longer gives a class or a podcast the meeting structure, with decisions and tasks: a YouTube explainer gets "Talk, class or podcast" (D66). Ask knows it too.
- A person the AI names from context is written the same way everywhere in the notes, as "Ana (Persona 2)".

### Fixed

- A transcript that opens while its voices are being separated or its notes generated, for example right after importing a URL, shows it: "Separating voices, then the notes…" or "Generating notes…", instead of a "Generate notes" button that looked as if nothing had started.

## [0.17.0] - 2026-12-05

### Added

- Meeting detection, on Mac: turn on "Offer to record meetings" in Settings and, when Teams (or another app you tick: Zoom, Slack, Webex, FaceTime or browsers) starts using the microphone, a small panel under the menu bar icon offers to record. When the call ends, the recording stops on its own about 20 seconds later, unless you press "Keep recording". It only looks at which app uses the microphone, never records without your click, and doesn't show up in screen sharing (D64).

## [0.16.0] - 2026-12-05

### Added

- Codex CLI lists its models when you press "Test connection", so you pick the model from a list, as with Antigravity (D60).

### Changed

- A link straight to an audio file, such as an .mp3, gets its title from the notes instead of the file name (D58).
- The hint to install Codex CLI suggests Homebrew on a Mac, because the app does not find programs installed with npm through nvm.

## [0.15.1] - 2026-12-05

### Fixed

- Importing from sites that only stream audio in pieces, such as TED, no longer fails with "Requested format is not available": the app downloads the small video file instead and transcribes its audio (D58).

## [0.15.0] - 2026-12-05

### Changed

- The built-in templates come in the app language, so the notes have their section titles in English or Spanish without the AI translating them (D62). The AI prompts are now written in English. "New from" copies the structure in the app language. Your own templates are used exactly as you wrote them.

## [0.14.2] - 2026-12-05

### Security

- The models are downloaded from a fixed version and checked against their checksum; a corrupt or altered file is discarded with an error (D61).
- Exporting a transcript asks for the file from the app itself, so the window can no longer choose where it is written.

## [0.14.1] - 2026-12-05

### Changed

- A transcript imported from a URL is dated when you import it, not when the video was published, so it appears at the top of Transcripts.

## [0.14.0] - 2026-12-05

### Added

- More AI connectors (D51, D60): Codex CLI and Antigravity (agy), next to Claude Code, the Claude API, local models and other OpenAI-compatible services. Each one lets you choose the model and the reasoning level.
- Claude Code now defaults to Sonnet with low reasoning, which is faster; choose another model or level in Settings for an important meeting.

### Changed

- The notes settings are rebuilt: connectors are grouped (command line, API and servers), the chosen one shows only its own fields, and "Test connection" sits with them. Your provider, server and model are kept.
- The command line connectors run without tools, MCP servers or a saved session, from an empty folder.
- "Another service" needs its API key to generate notes, as its check already said. For a server with no key, use "Local model" with the server's URL.

## [0.13.0] - 2026-12-05

### Added

- Quick notes (D50, D59): capture a specific moment (a brainstorm, some feedback, an explanation) without transcribing the whole meeting. Press Quick note in the Recording view or in Notes, in the menu bar menu, or Ctrl+⌥+K; speak and press it again. You get a note with a title and a few AI bullet points, in the app language, in the new Notes section.
- During a recording, Quick note does not start a second capture: it marks where the note starts and, when pressed again, saves what was said in between as a note.
- A note can be copied, exported to Markdown, searched, asked about and deleted like a transcript. The menu bar menu has Quick note and a Recent notes submenu.

### Changed

- Transcripts no longer lists quick notes.

## [0.12.0] - 2026-12-05

### Added

- Import from a URL: paste the address of a YouTube or Vimeo video, a podcast or any of the hundreds of sites yt-dlp supports, and the app downloads the audio and transcribes it like an imported file (D52, D58). The first time it downloads yt-dlp (about 37 MB), checks it and keeps it up to date by itself.
- The transcript keeps the video's title, its date and its address, shown as a link in the detail view and included in the exported Markdown.

## [0.11.1] - 2026-12-05

### Security

- Notes and Ask with Claude Code no longer let Claude Code use its tools or your MCP servers, so nothing said in a meeting can make it read your files or act on your behalf. Its sessions are no longer saved in `~/.claude/projects`. This needs a recent Claude Code: if an old one says "unknown option", update it.
- The window has a Content Security Policy and only the permissions it uses. Images from the internet inside the notes are no longer loaded.
- Export only writes `.md` files, and transcript identifiers are checked more strictly.

### Fixed

- A title or a name with a backslash or a line break no longer breaks the header of the exported Markdown.

## [0.11.0] - 2026-12-05

### Added

- The app is in English and Spanish (D48). It follows the system's language, or the one you choose in Settings → General → App language. The menu bar menu and the messages from the core follow it too.
- The AI writes the notes, the live notes and its answers in the app language. To get them in the recording's language, add the new suggestion "Write the notes in the language of the recording" to the instructions.

### Changed

- "Meetings" is now "Transcripts" in the app and in the menu bar menu, because the list also holds imported audio.
- New recordings are titled "Recording 2026-12-04 10:00" (in English) or "Grabación del 04/12/2026 10:00" (in Spanish) until the notes give them a title.
- The README screenshots are in English in `README.md` and in Spanish in `README.es.md`.

## [0.10.2] - 2026-12-05

### Fixed

- On Windows, opening the app while it was already running in the tray (closing the window only hides it) made it crash at startup, because the second instance could not register the global shortcuts. There is now a single instance: opening the app again shows the window of the one that is already running.
- If another app already holds a global shortcut (Ctrl+Alt+N or Ctrl+Alt+R), the app now starts anyway and logs a warning, instead of crashing.

## [0.10.1] - 2026-12-05

### Changed

- The code, documentation, logs, CHANGELOG and commit messages are now in English (D47). `README.md` is the English README and `README.es.md` the Spanish one. The app itself is still in Spanish until it gets English and Spanish (D48).
- `docs/building.md` is now an index with one guide per operating system (macOS, Windows) and a separate releasing guide.

## [0.10.0] - 2026-12-05

### Added

- Models section ("Modelos"), like Handy's: pick your languages and see which models you have, which ones work for your languages and which ones miss some of them, with a rating per language, the speed and the size.
- Whisper for Catalan and almost 100 other languages (Large v3 Turbo, Small and Large v3), using the Mac's GPU. It is downloaded from Models and also transcribes live. With Whisper you can set the transcription language.
- Transcribe again ("Volver a transcribir") on every meeting, with the model and language you choose: for example, a Catalan meeting that was recorded with Parakeet. The previous transcript is kept.
- Import audio ("Importar audio") also reads aiff and caf.

### Changed

- Building on the Mac now requires `cmake` (`brew install cmake`). Whisper isn't in the Windows version yet.

## [0.9.0] - 2026-12-05

### Added

- Import audio ("Importar audio") in Meetings ("Reuniones"): a voice memo from your phone or another recording (m4a, mp3, wav, flac, ogg) is transcribed like any other meeting, showing its progress. Then the voices are separated and the notes are generated, just like when you stop a recording. Meant for in-person meetings.

## [0.8.0] - 2026-12-05

### Changed

- New window, modeled on Handy: a sidebar with Recording ("Grabación"), Meetings ("Reuniones"), Settings ("Ajustes") and About ("Acerca de"), and a bottom bar with the model and the version. It's wider; if you make it narrower, the sidebar shrinks to icons.
- Settings laid out in rows, grouped into General, AI notes ("Notas con IA"), Transcription ("Transcripción") and Data ("Datos"). Long explanations move to an ⓘ.
- In a meeting's detail view, copy, export, open folder and delete are icons at the top right.
- Accent color taken from the app icon.

### Added

- Open at login ("Abrir al iniciar sesión") in Settings → General: the app starts on its own when you turn on the Mac, without showing the window.
- About section, with the version, the meetings and logs folders, the shortcuts and the credits.

## [0.7.0] - 2026-12-05

### Added

- Suggested names for the voices: when generating the notes, the AI works out from context what each Speaker N ("Persona N") is called and suggests it in People ("Personas"). Accept them one click at a time or all at once, or dismiss them.
- Automatic template ("Automática"), the new default: the AI picks the structure that fits each meeting (daily, 1:1, interview…) and the meeting's selector shows which one it used. If your default was Meeting ("Reunión"), it switches to Automatic; you can pick it again in Settings ("Ajustes").
- Custom templates: in Settings → AI notes ("Notas con IA"), New from ("Nueva a partir de") duplicates a built-in template so you can change its name and structure. They show up in every meeting, can be set as the default, and Automatic takes them into account too.
- Export to a folder: in Settings → AI notes → Export ("Exportar"), choose a folder (for example, your Obsidian vault). Each meeting is saved there as Markdown when its notes are generated, and updated when they are regenerated, when the title changes or when the voices are named.

### Changed

- Notes no longer assume the gender of the person using the app when asked to use their name.

## [0.6.2] - 2026-12-05

### Changed

- Ask ("Preguntar") gives shorter answers: straight to the point, no headings, and one line per person or topic for broad questions. It only goes into detail if asked to.
- The log says whether each discarded phantom phrase came from the mic or from the system audio.

## [0.6.1] - 2026-12-05

### Fixed

- The default template selector no longer shows up empty for a moment before the templates load.

## [0.6.0] - 2026-12-05

### Added

- Settings ("Ajustes") → Data ("Datos"): how much space the meetings, their audio and the models take up, and a button to move the audio of meetings older than 7, 30 or 90 days to the Trash.
- In each meeting: the audio size with a link to delete it, and Export ("Exportar") to Markdown (Obsidian front matter, notes and transcript).
- A warning in the window if the transcription engine fails during a recording.

### Changed

- Ready for Windows: Claude Code, copying notes and the tray icon no longer depend on macOS.

## [0.5.0] - 2026-12-05

### Added

- Note templates by meeting type: meeting, daily, 1:1, interview, talk or podcast, and FAQ. The default one is chosen in Settings ("Ajustes") and each meeting can use a different one.
- Ask tab ("Preguntar") in each meeting: ask the AI about the transcript and the notes; it answers without making things up and cites the minute. The conversation is saved.

### Changed

- A meeting's participants and voices now live in a collapsible People section ("Personas") with a one-line summary.

## [0.4.0] - 2026-12-05

### Added

- The voices in Others ("Otros") are separated when each meeting ends: Speaker 1 ("Persona 1"), Speaker 2… each with its own color, and a name you can edit in the meeting's Voices section ("Voces"). The notes now know who says what.
- A button to separate the voices of earlier meetings.
- In Settings ("Ajustes") → Transcription ("Transcripción"): a switch for voice separation and a download for its models (35 MB, optional).

## [0.3.1] - 2026-12-04

### Changed

- The engine does 42% less work: drafts of long phrases are updated every 1.5 s instead of every 0.7 s.

### Fixed

- English phantom phrases ("Yeah.", "Hey.", "Pop in the aid.") that showed up in very short fragments of Spanish meetings are now discarded.
- `notes.md` and `live-notes.md` end with a newline.

## [0.3.0] - 2026-12-04

### Added

- A fuller menu bar icon menu: version, status with the recording time, recent meetings, copy the last meeting's notes, open the folder, Settings ("Ajustes…", ⌘,) and Quit ("Salir", ⌘Q).
- Participants for each meeting, during the recording or afterwards, so the notes use their names.
- Your name ("Tu nombre") in Settings, so the notes use it instead of Me ("Yo").
- Suggested instructions for the AI, added with one click.

### Changed

- The live transcript no longer jumps to the end if you've scrolled up to read: See latest ("Ver lo último") appears, like in a chat.
- Vocabulary is edited as tags.
- The shortcuts card is gone from Settings; the window footer shows both shortcuts.
- The notes fix transcription errors without commenting on them.
- Logs use local time and summarize each recording and each notes generation.

## [0.2.0] - 2026-12-04

### Added

- Echo cancellation (WebRTC AEC3) when you aren't using headphones: what plays through the speakers no longer leaks in as Me ("Yo"). The Me meter shows only your voice.

### Changed

- Smart phrase splitting in conversations with few pauses: it cuts at pauses, without splitting words or leaving stray fragments.

## [0.1.0] - 2026-12-04

First version, not released.

### Added

- Menu bar app for macOS (Apple Silicon, 14.6 or later), with no Dock icon. Shortcuts: Ctrl+⌥+N (window) and Ctrl+⌥+R (record).
- Microphone capture (Me, "Yo") and system audio capture (Others, "Otros"), kept separate, with two backup WAV files.
- Local transcription with Parakeet v3 and Silero VAD: a live draft and a final phrase at each pause. The model is downloaded from the app.
- Text-based echo detection when you aren't using headphones.
- AI notes when the meeting ends and, optionally, live. Providers: Claude Code, Claude via API, a local model (Ollama, LM Studio) or another OpenAI-compatible service (Gemini, OpenRouter, Groq, OpenAI). Test connection ("Probar conexión") without spending tokens.
- Vocabulary so the AI gets proper names right.
- Meeting history with search, editable titles, copy notes, open the folder and delete to the Trash.
