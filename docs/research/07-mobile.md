# Mobile app for in-person meetings

Analysis for a decision (December 4, 2026). Question: can we have the app on the phone to record in-person meetings and conversations and get notes?

## Short answer

It is not "one more command". Tauri 2 does build for iOS and Android, but each platform needs its own build environment, we have to check that the transcription engine works on the phone, and distribution has to be solved. It is a separate project of several days, not an option of the desktop one.

There is a much cheaper path that covers the need: **record with the phone's voice memos app and import the audio into the Mac app**.

## What a real mobile app would take

| Piece | Desktop (now) | Mobile |
|---|---|---|
| Interface (React) | ✅ | ✅ Tauri 2 reuses it, with layout tweaks for a small screen |
| Build environment | Rust + Command Line Tools | **iOS:** full Xcode (we do not have it) and an Apple Developer account to install on the iPhone for more than 7 days. **Android:** Android Studio, SDK, NDK and Java |
| Capture | Microphone + system audio | Microphone only, which is exactly what in-person meetings need. `cpal` works on iOS and Android |
| Echo cancellation | Needed without headphones | Not needed: there is no system audio |
| Engine (Parakeet + ONNX Runtime) | ✅ | **To be checked.** `ort` needs an ONNX Runtime build for iOS and Android; it is not clear that `transcribe-rs` works there unchanged |
| Model | 670 MB downloaded | The same 670 MB on the phone. It fits, but memory and battery in long meetings are a risk |
| Background recording | — | iOS requires the background audio mode; otherwise it stops when the phone locks |
| Distribution | `.dmg` | App Store and Google Play, or a development install |

Middle-ground alternative: record on the phone and transcribe in the cloud (no Parakeet on the phone). It is simpler, but it breaks the idea of transcribing locally.

## Proposal: import audio in the Mac app

1. **Record** with the iPhone's Voice Memos app or the Android recorder, which are already optimized to record for hours in the background.
2. **Move the file** to the Mac (AirDrop, iCloud, Drive…).
3. **In the app, "Import audio":** decode the file (m4a, mp3, wav…), transcribe it with the same pipeline (VAD + Parakeet) and create a normal meeting, with notes, participants and voice separation.

[`symphonia`](https://crates.io/crates/symphonia), which is pure Rust (AAC/m4a, MP3, FLAC, WAV), is enough for decoding, with no new tools. It also lets us reprocess any recording. In an in-person meeting everything arrives on a single channel, so voice separation is exactly what makes it useful.

**To decide:**
- Do we build audio import (small, fits now)?
- Do we leave the native mobile app for when import falls short?

**Decided (December 5, D39):** we build audio import. The native mobile app waits until import falls short.
