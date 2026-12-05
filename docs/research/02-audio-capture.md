# 2. Capturing system audio and the microphone

> Research from December 4, 2026.

The key to making the app generic is capturing audio **at the operating system level**, not per application.

## macOS

| Option | What it captures | Permission | Verdict |
|---|---|---|---|
| **Core Audio process taps** (`AudioHardwareCreateProcessTap` + `CATapDescription`, macOS 14.2+) | The whole system or only certain apps (for example, only Teams and Chrome), excluding the app itself | "System audio recording" (`NSAudioCaptureUsageDescription`), lighter than the screen recording one | **Chosen.** It is what Meetily uses by default |
| **ScreenCaptureKit** (macOS 13+) | System audio or one app's audio (and video) | Full screen recording | Works, but the permission is more intrusive. It is what ownscribe uses |
| **Virtual drivers** (BlackHole, Loopback) | Whatever is routed to the virtual device | Nothing special | The old method: fragile, and outputs have to be configured by hand |

**Microphone:** handled separately, with AVAudioEngine or, from Rust, with `cpal`.

### Things to keep in mind with process taps

- **If the user denies the permission there is no error:** silent buffers (all zeros) simply arrive. There is also no public API to check whether the app has the permission, so it is worth detecting total silence and warning the user.
- The permission prompt seems to appear when recording starts from the aggregate device that contains the tap, not when the tap is created. This needs checking on our macOS version.
- If the capturing process is launched from a terminal, macOS attributes the permission to the terminal. If our app launches it, it attributes it to our app. That is why the app has to declare in its `Info.plist` the usage texts for the microphone (`NSMicrophoneUsageDescription`) and for system audio (`NSAudioCaptureUsageDescription`).
- During development, macOS may ask for the permissions again after each rebuild, because the binary's signature changes.
- From Rust, Meetily uses the [`cidre`](https://github.com/yury/cidre) crate for the taps (see its `core_audio.rs`). This project uses `cpal` 0.18, which creates the tap when opening an input stream on the output device: `cidre` requires full Xcode (D12).

## Windows and Linux (for later)

- **Windows:** WASAPI loopback for the whole system, and "process loopback" (Windows 10 2004+) for a specific app. `cpal` supports loopback.
- **Linux:** PipeWire/PulseAudio "monitor" sources. Meetily does it with the PulseAudio protocol, which also works on top of PipeWire.

## What about a browser extension?

Ruled out as a foundation. A Chrome extension can only capture a tab's audio (`chrome.tabCapture`). It would work for Meet, Teams web, YouTube or Twitch in the browser, but **not for the desktop apps** of Teams or Slack.

## Real problems to solve

- **Echo without headphones.** The mic picks up what comes out of the speakers, and another person's sentence appears twice: in "Others" and in "Me". There are three solutions:
  1. Use headphones (the simplest).
  2. Echo cancellation (for example WebRTC AEC) using the system channel as the reference.
  3. Discard mic segments that are almost identical to a system segment in the same time window.
- **Starting the recording automatically.** The usual approach is to detect when another app starts using the microphone (Core Audio exposes whether a device is in use, `kAudioDevicePropertyDeviceIsRunningSomewhere`) or to check the calendar.

## Useful tools for experimenting

- [AudioCap](https://github.com/insidegui/AudioCap): minimal process taps example in Swift.
- [audiotee](https://github.com/makeusabrew/audiotee): CLI that uses the taps and writes system audio as PCM to standard output.
- [catap](https://pypi.org/project/catap/): Python bindings for the taps.
- [Recall.ai article on Core Audio taps](https://www.recall.ai/blog/core-audio-taps).
