# Including or excluding apps from system audio

Analysis for a decision (December 5, 2026). The user's question: can we exclude apps from the recorded audio (for example, YouTube) or record only one (for example, Teams)? Do we have that control?

## Short answer

Yes, per app (not per browser tab). Both macOS and Windows allow it. On macOS we already use the mechanism without knowing it: all that's missing is passing it the list of apps.

## macOS: the Core Audio tap already accepts a list of processes

`cpal` 0.18 captures system audio by creating a Core Audio *process tap* (`CATapDescription`, macOS 14.2 or later; our minimum is 14.6). It creates it in `host/coreaudio/macos/loopback.rs` like this:

- an **empty process list**;
- `exclusive = true`, which means "all except those in the list". With an empty list, that's all of them.

The same call can request:

| Mode | `CATapDescription` |
|---|---|
| All audio (as now) | empty list, `exclusive = true` |
| All except these apps | list with their processes, `exclusive = true` |
| Only these apps | list with their processes, `exclusive = false` |

The processes come from Core Audio: the list of processes using audio (`kAudioHardwarePropertyProcessObjectList`), with their PID, their *bundle id* and whether they're playing at that moment. All of it with `objc2-core-audio`, which we already compile (it's what `cpal` uses), without full Xcode.

**What it would take:** `cpal` doesn't let us pass the list, so we'd have to use a copy of `cpal` with that parameter added (the change is in `loopback.rs`, 260 lines; Apache-2.0 license, keeping the attribution) or propose it to `cpal`.

## Windows: WASAPI "process loopback"

Windows 10 (build 20348) and Windows 11 can capture the audio of a process tree, or everything except that tree (`AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS`, with `INCLUDE` or `EXCLUDE_TARGET_PROCESS_TREE`). `cpal` doesn't expose it either, so it would also be our own code with the `windows` crate.

## Details that matter

- **Per app, not per tab.** YouTube in Chrome is Chrome audio. Excluding Chrome also excludes a Meet call open in Chrome. If the meeting is in the Teams desktop app and YouTube is playing in the browser, it does work.
- **Helper processes.** Audio isn't always played by the main process: Chrome plays it from a helper process and Teams from its WebView. We'd have to group by *bundle id* (for example, `com.google.Chrome` and `com.google.Chrome.helper`) and add the processes that show up mid-meeting, rebuilding the tap.
- **Echo cancellation needs all the audio.** AEC3 uses system audio as the reference for what's playing through the speakers. If YouTube is removed from that reference and plays through the speakers, the microphone picks it up and it isn't cancelled: it would show up as "Me". The solution is **two taps**: one with all the audio, as the echo reference, and a filtered one, which is the one that gets transcribed and saved to `system.wav`. With headphones it's not a problem.

## What it would look like

In Settings → Recording, "System audio":

- **Everything** (the default, as now).
- **Only these apps**, for example Teams.
- **Everything except these apps**, for example Spotify or Music.

The apps are picked from a list of those currently using audio, with their icons.

**Effort:** medium. For the Mac: the copy of `cpal`, the list of apps, the second tap for echo and the UI. Windows is separate.

**To decide:** do we do it, and when?

**Decided (December 5, D44):** not for now. It stays under "Later".
