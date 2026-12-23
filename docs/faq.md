# FAQ

## Does recording with Nokoe leave Teams (or Meet, Zoom…) without a microphone?

No. On macOS several apps can use the same microphone at once: Core Audio shares it, and Nokoe doesn't ask for exclusive access. Teams can still hear you while you record. Windows works the same way: `cpal` opens the mic in WASAPI shared mode.

Watch out for **Bluetooth headphones** (AirPods and similar): when any app uses their microphone, macOS switches them to a call mode with worse sound quality. If you listen over Bluetooth but speak into another mic (the Mac's or a USB one), choose that one as the input in System Settings → Sound. That way Nokoe doesn't wake up the headphones' mic.

## Do I need headphones?

No. Without headphones, the mic picks up what plays through the speakers, but the app cancels it the way a video call does (D25). In tests with a podcast playing through the speakers, nothing slipped through as Me, and your own voice was transcribed correctly, even when talking over the podcast.

## Does my audio leave my Mac?

No. Transcription runs locally with Parakeet. Only the text is sent to the notes AI, and only if you turn notes on. With a local model (Ollama, LM Studio), nothing leaves your Mac. The only thing the app downloads on its own besides the models is yt-dlp, if you import from a URL, and what that sends is the address you typed to the site you chose.

## Does meeting detection listen to my microphone?

No. When it is on (Settings → Meeting detection, off by default, on macOS and Windows), the app asks the system every second and a half (Core Audio on macOS, WASAPI on Windows) which apps are using the microphone, by their identifier (Teams is `com.microsoft.teams2` on a Mac and `ms-teams.exe` on Windows), not what they hear. It needs no permission and records nothing: if Teams opens the microphone, a small panel offers to record, and nothing is recorded unless you click Record. When the call ends, the recording stops on its own about 20 seconds later, and Keep recording cancels that. The panel does not show up when you share your screen (D64).

## How much disk space does it use?

About 220 MB per hour of meeting, almost all of it the audio in the two WAV files. See [research/10-disk-space.md](research/10-disk-space.md).

## Which languages does it understand?

With Parakeet v3, the default model, the 25 European languages, including Spanish, English, French, German, Italian and Portuguese. Not Catalan.

For Catalan, Basque, Galician and almost 100 other languages, download a Whisper model in the **Models** section (the recommended one is Large v3 Turbo, 574 MB) and use it, or choose Re-transcribe in the Transcript tab of a meeting you already recorded. If the whole meeting is in one language, set it in Transcription language: on short sentences, Whisper can mistake Catalan for Spanish. On Windows Whisper runs on the CPU, so it is much slower than on a Mac: with Large v3 Turbo, about 30 seconds per sentence on a laptop (the Small model is about three times quicker, with a worse Catalan).

The app itself is in English, Spanish and Catalan: it follows the system's language, and App language in Settings → General changes it. The AI writes the notes in that language; to get them in the language of the meeting, add "Write the notes in the language of the recording" to the instructions for the AI.

## What about in-person meetings?

Record with your phone's voice memo app and move the file to the Mac (AirDrop, iCloud…). In Transcripts, Import audio transcribes it like any other meeting: it separates the voices, and you can generate the notes (or they come on their own, with Generate automatically when a recording ends) and ask questions about it. It reads m4a (iPhone voice memos), mp3, wav, aiff, caf, flac and ogg. Files up to 6 hours long can be imported. Opus, the format some Android recorders use, isn't supported yet.

## Can I transcribe a video or a podcast?

Yes. In Transcripts, Import from URL: paste the address of a YouTube or Vimeo video, a podcast episode or any of the hundreds of sites that [yt-dlp](https://github.com/yt-dlp/yt-dlp) supports. The app downloads the audio, transcribes it like any other import, and keeps the address in the transcript. The first time it downloads yt-dlp (about 37 MB), checks it against the release's checksums and keeps it up to date by itself; you don't need to install anything. Downloading content is your responsibility, under each site's terms. Videos that need a login, are private or are live streams don't work. Videos longer than 6 hours are refused once downloaded.

## Is there a Windows or Linux version?

Yes, each release has a Windows installer, and a `.deb` and an AppImage for Linux ([Releases](https://github.com/SepiaTB/nokoe/releases/latest), [nokoe.app](https://nokoe.app)). The Mac is where the app is used every day. On Windows it works, meeting detection included, and is still being tried in depth. On Linux it is experimental: capturing the computer's audio there is unchecked.

## The first time, the system says it can't verify the app

Nokoe is not signed with a paid certificate (D76). On macOS, open it once, then go to System Settings → Privacy & Security and click "Open Anyway". On Windows, SmartScreen says "Windows protected your PC": click "More info" → "Run anyway".

## Why does the app version change so often?

Every batch of changes bumps the version, even if it isn't released (D27). That way, the version shown at the bottom of the window tells you whether you have the latest build open. Only some versions are published as releases: the latest one is on the [Releases](https://github.com/SepiaTB/nokoe/releases/latest) page and on [nokoe.app](https://nokoe.app).

## How is a quick note different from a recording?

A quick note is for one moment: a brainstorm, some feedback, someone explaining how to write a prompt. Press Quick note (or Ctrl+⌥+K), speak, and press it again: the app transcribes it and, if AI notes are on, turns it into a title and a few bullet points. It goes to Notes, a list of its own, not to Transcripts. It doesn't separate voices or use templates.

If you are already recording a meeting, Quick note doesn't start a second capture: the first press marks where the note starts and the second saves the sentences said in between as a note. The meeting keeps its whole transcript.

## Can I start a recording from Shortcuts, Raycast or a script?

Yes: run the app with an action, `--toggle-recording`, `--start-recording`, `--stop-recording`, `--quick-note` or `--show` (for example `/Applications/Nokoe.app/Contents/MacOS/nokoe --toggle-recording`). In Shortcuts, use "Run Shell Script"; in Raycast, a script command. If the app is open it does it in the background; if not, it opens and does it once the transcription model has loaded. When it starts a recording or a quick note, a notification says so, so a program cannot record without you noticing. There is deliberately no `Nokoe://` link: any web page could open one and start a recording.
