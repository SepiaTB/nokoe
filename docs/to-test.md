# To test

What is built but still needs a real try, in the order that gives the most for the least time. Each line links to its steps in [manual-testing.md](manual-testing.md). Tick it here when done, and write down anything odd as the last section of that guide says.

Last updated: December 23, 2026, with version 0.28.1. Quit the app with "Quit" from the menu bar and open it again first, so the version at the bottom of the window is 0.28.1.

## New in 0.28.1

- [ ] **A long recording with the window closed:** record 25 minutes with the window closed, stop, open it: it responds at once and has the whole transcript. If it hangs, run `sample "$(pgrep -x nokoe)" 3` before forcing it to quit, and add the result to [#35](https://github.com/SepiaTB/nokoe/issues/35) after taking out anything from the meeting. [Section 4](manual-testing.md#4-real-meeting)

## New in 0.28.0

- [ ] **No freeze during a recording:** press Quick note and Cancel note thirty times while recording, and rename a transcript: nothing freezes. [Section 4](manual-testing.md#4-real-meeting)
- [ ] **Leaving the setup during a download:** add Català, Download, then Skip setup: the Recording view names Whisper Large v3 Turbo with its progress, then shows Start recording. [Section 2](manual-testing.md#2-first-run-setup)

## New in 0.25.0

- [ ] **Quitting after Whisper:** with a Whisper model in use, quit with Quit and with Cmd+Q: no "quit unexpectedly" report. Quit with Cmd+Q during a recording: it is saved. [#5](https://github.com/SepiaTB/nokoe/issues/5)
- [ ] **The permission prompts' language:** reset them (`tccutil reset Microphone app.nokoe` and `tccutil reset AudioCapture app.nokoe`) and start a recording with macOS in English, then in Spanish. [Section 3](manual-testing.md#3-permissions-and-capture)
- [ ] **A recording from the command line** (Shortcuts, Raycast or `--start-recording`) shows a notification; one from the menu bar does not. [#8](https://github.com/SepiaTB/nokoe/issues/8)
- [ ] **Every view still works** after the per-window permissions: click through Recording, Transcripts, a transcript, Notes, Models, Settings and About, and the detection panel. [#9](https://github.com/SepiaTB/nokoe/issues/9)
- [ ] **A long import** over 6 hours gives a clear message and no transcript. [#7](https://github.com/SepiaTB/nokoe/issues/7)

## New in 0.24.0

- [ ] **Notes with Codex** after turning its tools off (S14): generate the notes of a short recording with Codex as the connector. They come out as before; if Codex is too old, the app says to update it. [Section 5](manual-testing.md#5-ai-notes)
- [ ] **A link in the notes** shows its site next to it, in grey, and the full address on hover.
- [ ] **The release on Windows and Linux**, by someone with those systems: [#1](https://github.com/SepiaTB/nokoe/issues/1) and [#2](https://github.com/SepiaTB/nokoe/issues/2).

## New in 0.21.0

- [ ] **The rename to Nokoe:** quit meeting-notes, open Nokoe. Your transcripts, notes, settings and models are there; Settings shows your API keys as saved (macOS may ask once to allow the Keychain); macOS asks again for the microphone and system audio. Then delete meeting-notes from Applications. If something is missing, the log (`~/Library/Logs/app.nokoe/`) says what was moved and what was left.

## New in 0.20.0

- [ ] **Microphone:** Settings → Transcription → Microphone. Record with another microphone (the built-in one instead of a USB microphone, for example), then with the chosen one unplugged: the recording warns and uses the default. [Section 3](manual-testing.md#3-permissions-and-capture)
- [ ] **Corrections:** add `Ikker = Iker` (or a name your meetings get wrong) and record a short meeting: the transcript, the export and Ask use the right spelling. [Section 5](manual-testing.md#5-ai-notes)
- [ ] **Templates:** regenerate the notes of an imported video and a podcast with "Automatic": they should get "Class or training", "Talk or presentation" or "Podcast or conversation", not "Meeting". A team meeting should still get "Daily".
- [ ] **Transcript buttons:** the template and "Regenerate notes" under the Notes tab, "Re-transcribe" in the Transcript tab. Does it read clearly now?
- [ ] **Subtitles:** export the imported video as `.srt`, open it in a video player or QuickTime. [Section 7b](manual-testing.md#7b-import-from-a-url)
- [ ] **Shortcuts or Raycast:** `…/Nokoe.app/Contents/MacOS/nokoe --toggle-recording` with the app open and closed. [Section 11b](manual-testing.md#11b-from-the-command-line-shortcuts-raycast)
- [ ] **Codex or Claude installed with npm under nvm** (if you have one installed that way): Test connection finds it.

## From earlier versions

- [ ] **Meeting detection in a real Teams call** (0.17.0): turn it on in Settings, join a call, check the panel, Record, hang up and the countdown; and write down which Teams process the log names. [Section 11](manual-testing.md#11-meeting-detection-macos)
- [ ] **Whisper in Catalan** with a real meeting: Models → Whisper Large v3 Turbo → Use, language Català, record or re-transcribe one. [Section 8](manual-testing.md#8-models-and-catalan)
- [ ] **Quit after using Whisper** (fixed in the next version): on a Mac with macOS 15 or later, use Whisper Large v3 Turbo, then Quit from the menu bar: no "quit unexpectedly" report, and the log ends with "Transcription engines freed before exiting". On Windows, nobody has checked whether it crashed before (D71): try the same.
- [ ] **Notes with Codex:** you tested the connection; generate the notes of a meeting with it and compare them with Claude's. [Section 5](manual-testing.md#5-ai-notes)
- [ ] **TED import** after the fix in 0.15.1. [Section 7b](manual-testing.md#7b-import-from-a-url)
- [ ] **A quick note during a real call**, not only on its own. [Section 10](manual-testing.md#10-quick-notes)

## Someone else

- [ ] **Windows:** someone with Windows builds and runs it with [building-windows.md](building-windows.md) and goes through [manual-testing.md](manual-testing.md), URL import included.
- [ ] **Meeting detection on Windows in a real Teams call**: [Section 11a](manual-testing.md#11a-meeting-detection-windows).
