# Manual testing

What automated tests can't check because it needs macOS permissions, real audio or a person in front of the computer.

The labels below are the English ones. The app uses the system's language (English or Spanish) unless another one is chosen in Settings → General → App language; section 9 checks the language itself.

> Tested on December 4, 2026 with no user involvement: build, unit tests, the VAD + Parakeet pipeline on a Spanish WAV (≈30× real time), notes with `claude -p`, and the interface with the mock core.
>
> **Not tested yet:** real capture of the microphone and system audio (requires accepting the permissions), downloading from the app, the Anthropic API with an API key, and Ollama.

## 1. Install and launch

**Option A: development mode**

```bash
npm install
npm run tauri dev
```

In development mode, macOS grants the permissions to the app the command is launched from (Terminal, iTerm…), not to Nokoe.

**Option B: a published release**, the files people download: [Releases](https://github.com/SepiaTB/nokoe/releases/latest), or the files of a Build run (Actions → Build → the run → its artifacts) to try a pull request. The first launch warns, since the app is not signed (D76): see the [FAQ](faq.md).

**Option C: packaged app** built here (recommended for testing the permissions the way a user will see them)

```bash
npm run tauri build -- --bundles app
open src-tauri/target/release/bundle/macos/Nokoe.app
```

- [ ] The waveform icon appears in the menu bar and there is no Dock icon.
- [ ] Left-clicking the icon shows and hides the window. Right-clicking opens the menu: the version and status (Ready to record), Start recording, Quick note, Recent transcripts, Recent notes, Copy the latest notes, Open the transcripts folder, Open Nokoe, Settings… and Quit.
- [ ] Ctrl+⌥+N shows and hides the window.
- [ ] **Single instance:** with the app running (also with the window closed, so it is only in the tray), open it again from the Start menu, Finder or Spotlight: no second process appears and the window comes to the front.
- [ ] With Ctrl+⌥+N already taken by another app, the app still starts and the log has a "Could not register the global shortcut" warning.

- [ ] The window has a sidebar with Recording, Transcripts, Notes, Models, Settings and About, and the model and version at the bottom. When you make the window narrower, the sidebar shrinks to icons.
- [ ] **Open at login:** turn it on in Settings → General, log out and log back in. The app appears in the menu bar without opening the window. Turn it off and check that it no longer starts on its own.

## 2. First-run setup

Packaged app (`CI=true npm run tauri build -- --bundles app`; permissions belong to the app, not to the terminal of `tauri dev`). To see the setup on a Mac that already uses Nokoe: quit it, set `"setupDone": false` in `~/Library/Application Support/app.nokoe/settings.json`, and run `tccutil reset All app.nokoe` so macOS asks again. To try a real download, move `~/Library/Application Support/app.nokoe/models` aside first (and back afterwards).

- [ ] The setup shows instead of the app, "Step 1 of 5"; choosing a language switches the window and the menu bar menu.
- [ ] Español + English → Parakeet; adding Català → Whisper Large v3 Turbo; the download shows progress, "Next" works during it, and the progress line shows on later steps.
- [ ] In the languages step, type "neder" and press Enter: Nederlands is added and the model stays Parakeet v3. Pick Català with a click: the model becomes Whisper Large v3 Turbo.
- [ ] "Test the sound": macOS asks for the microphone and for system audio; with a video playing both meters move and both lines say it works. Deny system audio once (or reset): the silent line and its button open the Screen & System Audio Recording pane; the microphone button opens the Microphone pane.
- [ ] AI notes: each choice; with a service, the privacy sentence shows and the connector check runs.
- [ ] Meeting detection: the switch and the apps, as in Settings.
- [ ] "Next" on the last step shows "What else Nokoe does", without "Step N of M": videos and podcasts, quick notes with Ctrl+⌥+K, asking a transcript, export, AI notes, and meeting detection only when the setup had its Meeting detection step (on Linux, no videos and podcasts either); each says where to find it, in the app language. "Skip setup" is not on this page, and "Back" returns to the last step. In a window too low for a step, scroll down to "Next" or "Back": the step it opens shows from its top.
- [ ] "Start using Nokoe" opens the Recording view with "Start recording" (no download card), also with only the Whisper model downloaded; a recording transcribes.
- [ ] Quitting in the middle and opening again shows the setup again, with the model already downloaded.
- [ ] **Leaving the setup during a download:** tick Català, click Download and then "Skip setup" while it downloads: the Recording view names Whisper Large v3 Turbo with the download's progress, never Parakeet, and shows "Start recording" once it ends. Again, but quit Nokoe before the download ends and open it again: the card offers Whisper Large v3 Turbo, not Parakeet.
- [ ] **Existing users:** over an install of 0.24.0 with a `settings.json`, and over one with a downloaded model but no `settings.json`: the setup never shows.
- [ ] **Windows:** 4 steps (no permissions); the download, AI notes and meeting detection work.
- [ ] `npm run dev`, `http://localhost:1420/?setup`: the setup with the simulated core; `http://localhost:1420/`: the app as before.

## 2b. Start cards

With no transcripts or notes: a fresh install, or `npm run dev` with `http://localhost:1420/?empty`. In the built app, quit Nokoe and move `~/Library/Application Support/app.nokoe/meetings` aside first, and back afterwards.

- [ ] Transcripts says "No transcripts yet. Start with one of these:" and shows four cards, with no search box: Record a meeting, Import an audio file, Transcribe a video or podcast, and Take a quick note with "From any app: Ctrl+⌥+K". On Linux there are three, without Transcribe a video or podcast.
- [ ] Go to Recording opens the Recording view. Choose a file opens the file dialog, as Import audio does, and the chosen file is imported and opened. Paste a link opens the address field with the cursor in it; with the field already open, it stays open and the cursor goes back to it.
- [ ] Quick note on the Transcripts card starts a quick note and shows the Notes list. In the built app the note is listed there in progress and the toolbar shows Finish note; with `npm run dev` the mock core lists it only once it is saved, so the Notes card stays, its button reading Finish note. Finish it: the note is in Notes, and Transcripts still shows the cards. Go back to Transcripts while a note is being recorded: the card's button reads Finish note, and pressing it saves the note and shows the Notes list.
- [ ] Notes with no notes says "No notes yet." and shows only the quick note card; its Quick note button is the only one on the screen.
- [ ] Once there is a transcript, Transcripts shows the list and the search box, without cards; a search with no match says "No transcript matches the search.". Clear that search and keep typing: the search box keeps the cursor and every letter, and the cards do not appear for a moment.
- [ ] At the default window size the cards are two columns; at the smallest (480×520), one column that scrolls. Light and dark, and in Spanish and Catalan (Settings → App language).

## 3. Permissions and capture

- [ ] When you press Start recording, macOS asks for permission to use the **microphone** and to **record system audio**. Accept both.
- [ ] **The prompts follow the system's language** (packaged app, option C): reset the permissions so macOS asks again (`tccutil reset Microphone app.nokoe` and `tccutil reset AudioCapture app.nokoe`), open the app and start a recording: with macOS in English, both prompts are in English. Set Spanish first in System Settings → General → Language & Region, reset again and open the app: the prompts are in Spanish. The same with Catalan. macOS's own dialogs and menus (the file dialogs, the right-click menu) follow that language too.
- [ ] If system audio is denied, there is no error: the Others meter stays at zero. Check System Settings → Privacy & Security → Screen & System Audio Recording.
- [ ] With a YouTube video playing, the Others meter moves and lines appear as "Others".
- [ ] When you speak into the mic, the Me meter moves and lines appear as "Me".
- [ ] The draft (in italics) appears while someone is speaking and becomes final at the next pause.
- [ ] Settings → Transcription → Microphone lists the input devices, with "System default (…)" first. Choose another one (for example the MacBook's when a USB mic is the default): a new recording records it (the log's "mic capture started" line names it). Disconnect it and record again: the recording warns that it is not connected and records the system's default.


## 4. Real meeting

- [ ] A Teams, Meet or Slack call with **headphones**: Me and Others are separated correctly.
- [ ] While Nokoe is recording, **Teams can still hear you** (the mic is shared, not locked).
- [ ] The same call **without headphones**: the other people's lines shouldn't come out as "Me" (echo cancellation). The Me meter should barely move when only the others are speaking.
- [ ] **Without headphones, talking over** someone or over a video: your line comes out as "Me" and is transcribed correctly. Write down the cases where it fails.
- [ ] Ctrl+⌥+R starts and stops recording; "● REC" appears in the menu bar.
- [ ] **The menu during a recording:** while recording, press Quick note and then Cancel note in the window thirty times in a row, and rename an older transcript three times. The window and the menu bar menu keep responding, the recording time in the menu keeps counting, and Recent transcripts shows the new title a moment later.
- [ ] When you stop, the recording appears in the Transcripts tab with its transcript and a "Recording <date>" title, and its folder contains `mic.wav`, `system.wav`, `transcript.jsonl` and `meeting.json`.
- [ ] Quitting with Quit or Cmd+Q during a recording saves it correctly.
- [ ] **A long recording with the window closed:** start recording from the menu bar menu (or Record on the detection panel), close the window and play 25 minutes of speech through the speakers. Stop from the menu bar menu and open the window: it responds at once, and the Recording view has the whole transcript. The log (`~/Library/Logs/app.nokoe/`) has four `Stopping <id>: … after N ms` lines before `Recording <id> saved`.
- [ ] In Transcripts, the search box finds the recording by a word from the transcript, with or without accents.
- [ ] Delete asks for confirmation with Yes, delete, and the folder ends up in the Trash.

## 5. AI notes

- [ ] In Settings, turn on the Generate notes with AI switch. Changes save on their own; Saved appears at the top.
- [ ] **Claude Code:** the check says Claude Code … installed. On a new install, stopping a recording generates nothing and the Notes tab says what Generate notes sends; pressing it generates the notes and the default title changes to the one the AI suggests. With Generate automatically when a recording ends on, the notes come on their own when you stop.
- [ ] **Codex CLI:** installed with `brew install --cask codex` (on Windows, `npm i -g @openai/codex`) and signed in with `codex`. Test connection says Codex CLI … installed and the model becomes a list with Codex's models (0.16.0). Generate notes with one of them.
- [ ] **Antigravity CLI:** with `agy` installed and signed in, Test connection lists its models. Generate notes.
- [ ] **Claude via API:** save the API key (it is stored in the Keychain; check it in Keychain Access by searching for "app.nokoe"). The check changes to Connected and the model is picked from the list. Generate notes.
- [ ] **Local model:** with Ollama open and a model downloaded, choose Local model → Ollama. Your models appear in the list. With Ollama closed, the check warns that it isn't responding.
- [ ] **Another service:** for example Gemini with a Google AI Studio API key. Without a key, the check says it is missing.
- [ ] **Live notes:** turn them on with a 1-minute interval and check that they appear during the recording.
- [ ] **Vocabulary:** add names that get transcribed wrong and regenerate the notes.
- [ ] **Corrections:** in Settings → Transcription → Corrections, add `Ikker = Iker` (or a name your meetings get wrong). In a new recording, the transcript, the export and Ask use the right spelling; re-transcribing an old meeting applies them too.
- [ ] **Automatic template:** with it as the default, the notes of a daily come out with the daily structure and the transcript's selector says Automatic (Daily or check-in). The notes don't show the `<!-- template: … -->` line.
- [ ] **Custom templates:** in Settings, New from Daily → change the name and one section → Save template. It appears in a transcript's selector; when you regenerate with it, the notes follow your structure.
- [ ] **Export to a folder:** choose a folder in Settings. When the notes are generated, "YYYY-MM-DD Title.md" appears; when you change the title, the file is renamed (the old one doesn't stay behind).
- [ ] **Export format:** the exported file's front matter has `title`, `date`, `duration` and, if set, `participants`; the transcript is under `## Transcript` with "Me", "Others" and "Person N". Obsidian shows them as properties. A file exported before this version keeps its Spanish names until that transcript is exported again.

## 6. Voice separation

- [ ] In Settings → Transcription, Separate the voices in "Others" is on and, if needed, downloads the voice models (35 MB).
- [ ] In a call with two or more people, when you stop, the transcript shows Person 1, Person 2… instead of "Others", and it matches who spoke.
- [ ] In the transcript's detail, Voices lets you name each person; the transcript uses the name right away, and the notes do once they are regenerated.
- [ ] When you generate the notes of a recording with unnamed voices, some of them show a Name? ✓ suggestion, with the name the AI infers in place of Name. Accepting it, dismissing it and Accept the N suggested names work, and the notes don't show the `<!-- voices: … -->` line.

## 7. Import audio

- [ ] Record a voice memo with the iPhone (or with `say -v "Eddy (Español (España))" -o x.aiff "…"` and `afconvert -f m4af -d aac x.aiff x.m4a`) and move it to the Mac.
- [ ] In Transcripts, Import audio → choose the file. You see reading the audio and then transcribing N%.
- [ ] When it finishes, the transcript opens with the recording date, the transcript, the separated voices if they are turned on, and the notes only with Generate automatically when a recording ends.
- [ ] A file that isn't audio gives a clear error and doesn't create a transcript.
- [ ] Make a 7-hour silent WAV, about 400 MB:

  ```bash
  python3 -c "import wave; w=wave.open('/tmp/long.wav','wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(8000); [w.writeframes(b'\0'*960000) for _ in range(420)]; w.close()"
  ```

  Import it. The error "The audio is longer than 6 hours…" appears at once, no transcript is created, and the memory use in Activity Monitor does not jump.
- [ ] On macOS, the same file as M4A: `afconvert -f m4af -d aac /tmp/long.wav /tmp/long.m4a`. Importing it is refused at once too: the length comes from the MP4 header.
- [ ] In Spanish (Settings → App language), the message is in Spanish.
- [ ] A normal voice memo still imports, as in the rest of §7.
- [ ] Optional: a URL of a video longer than 6 hours, such as a 10-hour ambient sound video, is refused with the same message after the download.

## 7b. Import from a URL

- [ ] In Transcripts, Import from URL: the field says that yt-dlp is downloaded the first time and that downloading content is your responsibility.
- [ ] Paste a short video with a free license, for example `https://www.youtube.com/watch?v=aqz-KE-bpKQ` (Big Buck Bunny, CC BY). The first time you see downloading yt-dlp N%, then downloading the audio N%, reading the audio and transcribing N%.
- [ ] The transcript opens titled with the video's title, dated with the time of the import, with the address as a link under the date (it opens in the browser). Export it: the front matter has `source`.
- [ ] `models/yt-dlp/` has the executable and `checked`; the temporary `nokoe-url-*` folder is gone.
- [ ] A site with no audio-only stream the app can read, such as TED (`https://www.ted.com/talks/matt_cutts_try_something_new_for_30_days`), imports through its small video file (0.15.1).
- [ ] A direct link to an audio file, such as a LibriVox chapter on archive.org, imports too, and its title is the one in the notes, not the file name (0.16.0).
- [ ] Import another URL: yt-dlp is not downloaded again (it is checked again after a week: change the date of `checked` to test it).
- [ ] Offline: with yt-dlp installed, the import still starts; without it, you get a clear error.
- [ ] `ftp://…`, `file:///…` or plain text give a clear error and download nothing. A private or removed video gives yt-dlp's reason (for example "Video unavailable").
- [ ] Windows: the same with `yt-dlp.exe`.
- [ ] Export subtitles (the captions icon next to Export) on the imported video: save it as `.srt`, then again as `.vtt`. Each opens in a video player or a text editor with short cues in order; with two or more voices, each cue starts with who speaks, in the app language ("Yo:" in Spanish, "Me:" in English). With two or more voices, name one `R&D <team>` and export the `.vtt` again: a player that loads external subtitles (VLC, for example) shows the name as typed.
- [ ] **Never an older yt-dlp (S25).** This simulates an installed copy that is "newer" than the latest release:
  1. Quit Nokoe. Note the folder `~/Library/Application Support/app.nokoe/models/yt-dlp/` (on Windows, the app data folder in About's logs path; macOS is enough).
  2. Move the real `yt-dlp_macos` aside. Put in its place a script that prints a future version, and make the weekly check due:

     ```bash
     cd ~/Library/Application\ Support/app.nokoe/models/yt-dlp
     mv yt-dlp_macos yt-dlp_macos.real
     printf '#!/bin/sh\necho 2099.01.01\n' > yt-dlp_macos && chmod 755 yt-dlp_macos
     touch -t 202601010000 checked
     ```

  3. Open Nokoe and import any URL. The log (`~/Library/Logs/app.nokoe/`) says the latest release "is older than 2099.01.01: the installed one is kept". The import then fails, because the fake cannot download: that is expected. No `new-yt-dlp_macos` is left in the folder, and `checked` has today's date.
  4. Restore: `mv yt-dlp_macos.real yt-dlp_macos`, then `touch -t 202601010000 checked`, and import a URL again. The log says "yt-dlp is up to date" (same hash), and the import works as in §7b.
  5. First install: delete the whole `yt-dlp` folder and import a URL. yt-dlp is downloaded, its version is read (the "downloading yt-dlp" stage stays at 100% for a few seconds), and the import works. The log says "yt-dlp <version> installed".

## 8. Models and Catalan

- [ ] In Models, type "catala" in Languages you use and press Enter: Català is added, and its column appears, with "—" for Parakeet.
- [ ] In Languages you use, a click opens the list of languages; the arrow keys move through it, Escape closes it (a second Escape clears the text), and a click on a language adds it. Typing "català" with its accent (a dead key, then the letter) and pressing Enter adds Català. Adding two languages quickly keeps both, and the last language left has no ×. Removing one with its ×, by keyboard or with a click, leaves the cursor in the field with the list closed.
- [ ] Languages you use offers about 100 languages, each by its own name with its name in the app language beside it (change App language in Settings and look again). Add Nederlands: Parakeet v3 is still a model for your languages. Add Hawaiian (type "haw"): its column appears, and only the Whisper models know it. With a Whisper model in use, Transcription language lists your languages first, then the others.
- [ ] With nine languages or more in Languages you use, the names of the models are whole, the grades that do not fit go on more lines and the view does not scroll sideways, in the default window and in the narrowest one.
- [ ] Windows: the same languages are offered; one whose own name the system does not have shows its name in the app language, except Euskara and Galego. "castellano", "holandés", "vasco" and "valencià" find Español, Nederlands, Euskara and Català. With nine languages, the names of the models do not touch their grades (the font is not the Mac's; the same on Linux).
- [ ] Download Whisper Large v3 Turbo (574 MB) and press Use. The bottom bar changes to "Whisper Large v3 Turbo" once it has finished loading.
- [ ] Add Euskara to your languages too. Point at a grade in a model row: a tooltip shows at once with the language, the grade and what it means. Whisper Large v3 Turbo's Català B+ says "Some mistakes: expect to fix a word here and there.", Parakeet's "—" says it doesn't know the language, and Turbo's "✓" for Euskara says it knows it but is not graded in it. The speed bars say how soon the text appears live and how long an import takes, on a Mac with Apple Silicon. Press Tab until a grade has the focus: the same tooltip shows, and Escape hides it. Near the window's edges it stays inside the window. On Windows, the speed of a Whisper model adds that it uses the CPU here, so it is much slower. With VoiceOver on (Cmd+F5), a grade is read with its language, its grade and its meaning.
- [ ] The "?" next to the Models title opens "How models are graded", with every letter and every speed level; Escape (the focus goes back to the "?") or a click outside closes it. Look at it in light and dark mode, and with the window at its smallest.
- [ ] With Transcription language set to "Català", record a video in Catalan: it is transcribed in Catalan, live, and no made-up lines appear during silences.
- [ ] With Transcription language on "Automatic", record a few sentences in Catalan, then a few in Spanish, then Catalan again, each of more than 3 seconds: each one is written in the language it was said in. A shorter one can still come out in another language. On Windows, write down how long a sentence takes: one in the same language as the one before should take about half of what it took up to 0.28.1. The new time replaces the "about 30 seconds" in this section, in `faq.md` and in `building-windows.md`.
- [ ] In a recording that is already saved, Transcript tab → Re-transcribe with Whisper and "Català": the transcript changes, the voices are separated again and `transcript.anterior.jsonl` is left in the folder.
- [ ] Switch back to Parakeet. Deleting Whisper asks for confirmation, and the model in use can't be deleted.
- [ ] Windows: Whisper rows in Models, and the "Re-transcribe" panel when a Whisper model is chosen, say it runs on the CPU. On a Mac that note does not appear. Expect it to be slow: about 30 seconds per sentence with Large v3 Turbo, so try a short video (a minute or two) or the Small model.

## 9. Language

- [ ] With the system in Spanish, the window and the menu bar menu are in Spanish; with the system in English (or in a language the app doesn't have, such as German), in English. Settings → General → App language says "System (…)".
- [ ] Choose the other language in App language: the window changes right away, and the menu bar menu as soon as you open it again. After quitting and opening the app, it is still in that language.
- [ ] With the app in English, generate the notes of a Spanish recording: they come out in English, section titles included. Ask a question: the answer is in English too. With "Write the notes in the language of the recording" in the instructions, they come out in Spanish.
- [ ] A new recording is titled "Recording 2026-12-04 10:00" in English and "Grabación del 04/12/2026 10:00" in Spanish; generating the notes replaces it with the AI's title (also for old "Reunión del …" titles).
- [ ] An error from the core comes out in the app language: for example, start a recording while another one is being saved, or test a local model with Ollama closed.

## 10. Quick notes

- [ ] With nothing recording, press Quick note in the Recording tab (or Ctrl+⌥+K). The mic and system meters move, the status says "Quick note · 00:05" and there is no Start recording button. Say a few sentences and press Finish note (or the shortcut again).
- [ ] The note appears in the Notes list (not in Transcripts) with the default title "Quick note <date>". If AI notes are on, a few seconds later its title becomes the one the AI suggests and the list shows the bullet points; if they are off, it shows the start of the transcript.
- [ ] Open the note: Note and Transcript tabs, Copy notes (without AI notes, Copy transcript), Export, Ask and Delete work, and there are no participants, voices or templates. Its folder has `mic.wav`, `system.wav`, `transcript.jsonl` and `meeting.json` (with `"kind": "note"`).
- [ ] The Notes list search finds the note by a word from its transcript.
- [ ] The menu bar menu has Quick note (which turns into Finish quick note while one is open) and a Recent notes submenu that opens the note.
- [ ] **During a recording:** press Quick note while recording a call. The status says "Recording · … · quick note 00:07" and the recording goes on with no second capture. Press Finish note: a few seconds later the note exists, with only the sentences said between the two presses, and the recording's transcript is intact. Cancel note discards the start. The note's detail says "from a recording" and has no audio.
- [ ] Press Quick note and stop the recording without finishing the note: the note is saved with everything said since the start.
- [ ] Finish a fragment with nothing said in it: an error says there was no speech and no note is created.
- [ ] Press the shortcut while the model is still loading: a clear warning, no crash.

## 11. Meeting detection (macOS)

- [ ] In Settings, Meeting detection → Offer to record meetings is off by default. Turn it on: the apps appear, with only Microsoft Teams ticked.
- [ ] Join a Teams call (or open Teams' device test). A few seconds after Teams opens the microphone, a panel under the menu bar icon says "Looks like you're in a Teams meeting", without taking the focus from Teams. Write down whether it already appears on the pre-join screen.
- [ ] The log (`~/Library/Logs/app.nokoe/`) has "Watched apps on the microphone: [...]" with the Teams process that opened it (`com.microsoft.teams2`, `.helper` or `.modulehost`): write down which one.
- [ ] Not now hides it, and it doesn't come back during that call. Leave it alone instead: it hides on its own after a minute.
- [ ] Record starts the recording. Mute yourself in Teams for a while: the recording goes on.
- [ ] Hang up: the panel says "The Teams call has ended" and counts down from about 20 seconds; at 0 the recording stops and, with automatic notes on, the notes are generated. In another call, Keep recording cancels the stop.
- [ ] Start a recording by hand during a call: it also stops on its own when the call ends. A recording with no call (in person) never stops on its own.
- [ ] Share your screen in Teams while the panel is up: the others don't see it.
- [ ] Untick Teams, or turn the switch off: no panel in the next call.

## 11a. Meeting detection (Windows)

A build from `node scripts/build-windows.mjs --with-tests`, which also runs the core tests on Windows. The log is in `%LOCALAPPDATA%\app.nokoe\logs`.

- [ ] In Settings, Meeting detection → Offer to record meetings is off by default. Turn it on: Microsoft Teams, Zoom, Slack, Webex and Browsers appear (no FaceTime), with only Microsoft Teams ticked.
- [ ] Open Nokoe first, then join a Teams call (new Teams). A few seconds after Teams opens the microphone, a panel over the tray icon, inside the screen, says "Looks like you're in a Teams meeting". Windows' microphone indicator in the taskbar shows Teams too (hover it, or Settings → Privacy & security → Microphone → Recent activity). Write down whether the panel already appears on the pre-join screen.
- [ ] While the panel shows, keep typing in Teams' chat: the focus stays in Teams. If the panel takes it, write it down in the pull request.
- [ ] With Nokoe's icon hidden among the hidden icons (the ^ arrow, where Windows 11 puts a new app's icon), and again with the display at 150 % scale: the panel appears inside the screen, near the bottom right. If it shows anywhere else, write down where.
- [ ] With the call on, run `cd src-tauri && cargo test --lib detection::wasapi -- --ignored --nocapture` and write down which process holds the microphone (`ms-teams.exe`, or `msedgewebview2.exe` counted as `ms-teams.exe`). The log has `Watched apps on the microphone: ["ms-teams.exe"]`. If the test lists the call's process but the log never does, write it down: the app does not see sessions that start after it.
- [ ] Not now hides it, and it doesn't come back during that call. Leave it alone instead: it hides on its own after a minute.
- [ ] Record starts the recording with one click. Mute yourself in Teams for a while: the recording goes on.
- [ ] Hang up: the panel says "The Teams call has ended" and counts down from about 20 seconds; at 0 the recording stops and is saved. In another call, Keep recording cancels the stop.
- [ ] Share your screen in Teams while the panel is up: the others don't see it.
- [ ] With Browsers ticked, a call in a browser tab (Teams or Meet on the web, in Edge or Chrome) also offers to record. Windows' own apps that use WebView2 (Widgets, new Outlook) don't count as Edge.
- [ ] With a headset that is not the default microphone, chosen in Teams' settings: the call is still detected.
- [ ] Untick Teams, or turn the switch off: no panel in the next call.
- [ ] A recording started by hand in Nokoe with no call: no panel (Nokoe's own microphone never counts).

## 11b. From the command line (Shortcuts, Raycast)

- [ ] With the app open, run `"<the app>/Contents/MacOS/nokoe" --toggle-recording`: it starts recording without showing the window (the menu bar says ● REC). Run it again: it stops and saves.
- [ ] `--start-recording` while recording, or `--stop-recording` while not, does nothing. `--quick-note` takes a quick note; `--show` shows the window.
- [ ] With the app closed, `--start-recording` opens it and starts once the model has loaded, without showing the window.
- [ ] Opening the app again with no action still shows the window.
- [ ] `--start-recording` (or `--toggle-recording` when not recording) shows a notification "Recording started from the command line", in the app language. Stopping with `--toggle-recording` or `--stop-recording` shows none.
- [ ] `--quick-note` with nothing recording shows the notification; during a recording (it marks a fragment) it shows none.
- [ ] Starting from the menu bar menu, Ctrl+⌥+R, the window or the detection panel shows no notification.
- [ ] With Nokoe's notifications turned off in System Settings → Notifications, the command still records, and the log has "A recording was started from the command line". Write down whether macOS asked for permission the first time.

## 11d. Connect your AI (MCP)

- [ ] macOS: with the built `.app` in Applications, opened once, and some real meetings: Settings → Connect your AI shows `/Applications/Nokoe.app/Contents/MacOS/nokoe`. Copy the Claude Desktop entry into `claude_desktop_config.json`, restart Claude Desktop: Nokoe's four tools appear; "What meetings did I have this week?", "Summarize the notes of <a meeting>", "What did <someone> say about <a topic>?" get answers from `list_meetings`, `get_notes`, `search` and `get_transcript`.
- [ ] The same with Nokoe quit, and with Nokoe open and recording: no Nokoe window opens, nothing appears in the Dock, the running app is not disturbed, and the `nokoe --mcp` process ends when Claude Desktop quits (Activity Monitor).
- [ ] Claude Code: the copied command, then `claude mcp list` shows `nokoe` connected; a question about a meeting works. Codex and Gemini CLI, if at hand.
- [ ] The app opened from the disk image, or a downloaded copy opened from Downloads without moving it, which macOS runs from a temporary place (App Translocation: the path shown in Settings contains `AppTranslocation`): the temporary warning shows. The same copy moved to Applications: no warning. A copy that is not translocated (for example one built locally and copied to Downloads) shows no warning either; that is expected.
- [ ] `npx @modelcontextprotocol/inspector /Applications/Nokoe.app/Contents/MacOS/nokoe --mcp`: the tools list and calls work, and stderr shows nothing alarming.
- [ ] Windows (installed with the NSIS installer): Claude Desktop with the copied entry works; no console or Nokoe window flashes when Claude starts it; the Claude Code command works in Command Prompt.
- [ ] Windows: with Claude Desktop open and Nokoe's tools connected, install a newer Nokoe with the NSIS installer. Write down what the installer does with the running `nokoe.exe --mcp` (asks to close it, closes it, or fails); after the install, restarting Claude Desktop connects to Nokoe again.

## 12. What to write down if something fails

- Logs: `~/Library/Logs/app.nokoe/`, in local time. When each recording stops there is a summary line with the lines per channel, the ones flagged as echo and the engine's workload. If the share of recording time spent computing gets close to 100 %, the engine is saturated and drafts will arrive late. When notes are generated, the provider and how long it took are logged.
- If the transcript lags behind or lines are cut off, write down how long the meeting was and whether there was music or noise.
- The WAV files in the meeting folder let you reproduce the problem with the `transcribe_wav` example.
- [ ] **Report a problem and Suggest an idea (About, D83):** do not submit real issues; close the browser tab instead.
  - About → Report a problem… shows the version, the system (for example "Mac OS 15.x (aarch64)"), the setup and the last lines of the log with `~` for the home folder, and opens nothing until Open on GitHub. Pressing Open on GitHub opens the bug form with App version, System, Setup and Logs filled in.
  - Unticking Include the log leaves the Logs field on GitHub empty.
  - Signed out of GitHub: after signing in, the form is still filled in (no 414 error).
  - Suggest an idea opens the empty idea form.
  - Windows: the same; the Logs field ends with the last line shown in the app, and `C:\Users\<name>` shows as `~`.
