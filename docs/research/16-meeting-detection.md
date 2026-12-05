# Detecting that a meeting starts and ends

Research for D64 (December 5, 2026). The question: can the app notice that a call starts, offer to record it, and stop when it ends, without a calendar?

## Short answer

Yes, on macOS, and per app. Core Audio says which processes are using the microphone right now, with their bundle id. So the app can tell "Teams opened the microphone" from "Brave is playing a video", and see when Teams lets go of it.

## What macOS exposes

Since macOS 14.0, Core Audio has one object per process that uses audio (the same list as the per-app audio research, [12-per-app-audio.md](12-per-app-audio.md)):

- `kAudioHardwarePropertyProcessObjectList` on the system object: the processes.
- For each one: `kAudioProcessPropertyPID`, `kAudioProcessPropertyBundleID`, and two flags, `kAudioProcessPropertyIsRunningInput` (it is capturing from an input device, the microphone) and `kAudioProcessPropertyIsRunningOutput` (it is playing).

The app's minimum is macOS 14.6, so it is always available. Reading it needs no permission: it says *who* uses the microphone, not *what* it hears. From Rust it is `objc2-core-audio`, which `cpal` already compiles, so no full Xcode is needed.

**Tried on the user's Mac** with a 40-line Swift probe: 38 audio processes listed. One was in use, `com.brave.Browser.helper` playing (`speakers=1`), and nobody was using the microphone.

The older `kAudioDevicePropertyDeviceIsRunningSomewhere` (mentioned in [02-audio-capture.md](02-audio-capture.md)) only says that *someone* is using a device. That includes this app while it records, so it cannot tell which app started a call.

## Bundle ids of the meeting apps

Audio often runs in a helper process, so the match is on a prefix:

| App | Bundle id (prefix) | Notes |
|---|---|---|
| Microsoft Teams | `com.microsoft.teams` | New Teams is `com.microsoft.teams2`, with `.helper` and `.modulehost` helpers (read from the installed app). The prefix also covers classic Teams |
| Zoom | `us.zoom.xos` | |
| Slack (huddles) | `com.tinyspeck.slackmacgap` | Read from the installed app |
| Webex | `Cisco-Systems.Spark` | |
| FaceTime | `com.apple.FaceTime` | The audio may run in a system daemon: to check |
| Browsers | `com.google.Chrome`, `com.brave.Browser`, `com.microsoft.edgemac`, `org.mozilla.firefox`, `com.apple.WebKit.GPU` (Safari) | Only the browser is known, not the tab: any website that uses the microphone counts |

Still to check in a real Teams call: which of the three Teams processes shows `IsRunningInput`, and whether the pre-join screen (with its microphone meter) already opens the microphone. If it does, the notice comes a few seconds before joining, which is fine. Muting yourself in Teams does not close the microphone, so it does not look like the end of the call.

## Behaviour this allows

- **Start.** A watched app keeps the microphone open for a few seconds (debounce, so a device test or a glitch does not count). The app then offers to record.
- **End.** The app that was in the call lets go of the microphone and does not take it back within about 20 seconds. The app then stops the recording, which runs the normal end-of-meeting steps: final transcript, voices and notes.
- **Polling.** Polling the list every 1–2 seconds is enough and simple. Property listeners would react faster, but they have to follow processes as they come and go.

## Windows

WASAPI exposes the same through audio sessions (`IAudioSessionManager2` on the capture endpoint, with the PID of each active session). Not done until the Windows version has been tested (D41).
