# Podcast test (December 4, 2026)

Second real test: about 12 minutes of a Spanish podcast with two people, played through speakers, no headphones. a USB microphone and output through a USB DAC. Notes generated on stop, with Claude Code.

The data comes from the meeting folder (`transcript.jsonl`, the two WAV files and `notes.md`), from the log, and from running the WAV files through the pipeline again without the app (`examples/transcribe_wav`).

## Summary

| Aspect | Result | What to do |
|---|---|---|
| Live pipeline | No audio lost: 2,156 words without the app and 2,140 live | — |
| Speed | 37 times faster than real time (without the app) | Measure it live too |
| Transcription | Good; errors are mostly proper names | Vocabulary (already exists) |
| 20 s cuts | 53% of the system phrases are force-cut and split words | ✅ Smart cutting (D26): from 30 forced cuts to 2 |
| Echo | Detected in 28 of 36 microphone segments (78%) | ✅ AEC3 echo cancellation (D25): 0 echo segments |
| Phantom phrases in English | "Yeah.", "Okay." in fragments shorter than 1 s | ✅ Gone: they were microphone echo |
| Voice separation | All podcast voices go to "Others" | Diarization, starting with naming participants |
| Notes | Very good: they fix names and tell host and guest apart from context | Small prompt tweaks |
| Logs | Time in UTC and no recording summary | Local time and a summary |

## 1. 20-second cuts

A podcast has almost no 600 ms pauses, which is what the segmenter needs to close a phrase. That is why 29 of the 55 system phrases hit the 20 s maximum and were simply cut.

Consequences:

- **Words split** between two phrases, transcribed badly in both: "en cualquier libre" (for "librería"), "Tendréis a | Pantalla".
- **Lost text.** Between 07:07 and 07:37, the live transcript is missing the phrase where the guest says which company they worked for. Running the WAV again without the app, with the same segmenter, it does appear. The difference is where the cuts fall: Parakeet is sensitive to where each chunk starts and ends. The same stretch, trimmed 50 ms earlier or later, sometimes loses a whole clause (3 of 12 variants of a stretch from the first test's video), and adding silence in front does not fix it. This is model variability; cutting at pauses reduces arbitrary cuts but does not remove it.
- **Several people in the same segment**, because the cut does not match the change of speaker.

**Done: smart cutting (D26).** From 10 s on, a 210 ms pause marks a possible cut, which is made if speech continues for 2 s afterwards. At 20 s the cut is made at that pause or at the quietest frame of the last 3 s. With this recording, forced cuts go from 30 to 2, with no split words, and 40 more words come out.

## 2. Echo

The microphone picked up the podcast for the whole recording. All 36 microphone segments are echo: there was no speech from the user.

Text-based detection (D20) flagged 28. It missed 8:

- **A 19.6 s one that the microphone transcribed in English.** With quiet, distant audio, Parakeet got the language wrong, and text in another language does not look like the system's.
- **Seven fragments of 0.5 to 1.1 s** ("Yeah.", "Okay.", "This gap."…). With fewer than 4 words, almost identical text is required.

The audio, on the other hand, separates all of them with no doubt. For each microphone segment we measured its level against the system's at the same moment, and the correlation of the energy envelopes (20 ms frames, 0 to 300 ms delay):

| | Level difference mic − system | Envelope correlation |
|---|---|---|
| Echo (this test, 36 segments) | −20 to −26 dB | 0.42 to 0.90 |
| Echo (first test, video) | about −27 dB | — |
| Own voice (first test) | above the system (−28 vs −32 dB) | — |

Waveform correlation, without the envelope, does not work: it gives 0.03–0.15 because of room reverb.

**Done: echo cancellation (D25).** Instead of detecting the echo, we remove it: the microphone goes through WebRTC's AEC3 (the one in Google Meet and Discord, crate `sonora`) with the system audio as reference. It is the technique video call apps use, and we already have the exact reference.

| | Before | With AEC3 |
|---|---|---|
| This podcast | 36 echo segments on the microphone | 0 |
| First test's video | echo at −45 dB | −88/−93 dB; the user's own phrase is kept intact |

On top of that, the engine stops wasting time transcribing echo: in this test it was about 5.5 minutes. Text-based detection stays as a safety net. Still to test: talking over the audio for a while.

## 3. Phantom phrases in English

In fragments shorter than 1 s with little content (noise, laughter, very quiet echo), Parakeet returns English filler words: "Yeah.", "Okay.". It also happens on the system channel, after laughter.

**Solved without a filter:** six of the seven were microphone echo and disappear with echo cancellation. With deferred cutting, the short chunks left on the system channel are all legitimate ("Hoy en día.", "Si no.", "Sin exagerar."). A filter for English filler words would delete real answers in English meetings, so we do not add one.

## 4. Does it help to set the meeting language?

**For transcription, no.** Parakeet v3 detects the language on its own and does not accept being told: `transcribe-rs` ignores the language hint for Parakeet. Over the 12 minutes, the system channel always came out in Spanish. It only got it wrong with very quiet echo and fragments shorter than 1 s, which echo cancellation already removes.

There is an engine that does accept it: **Canary 1B v2** (27 languages, also in `transcribe-rs`). It is about three times larger and slower, so it is not worth it for now. It could be added behind the `SpeechEngine` trait if it is ever needed.

A language setting would only help to filter phantom phrases in another language and to tell the notes AI, which already detects it. **Recommendation: do not add it for now.**

## 5. Voice separation

The whole podcast (host and guest) goes to "Others": we separate microphone and system, but not the people within the system audio. The notes AI told the host and guest apart from context, but in a work meeting we cannot count on that.

**Proposal, in two steps:**

1. **Participants per meeting:** a field with the names of the people taking part, passed to the notes prompt. It is simple and helps attribute by context.
2. **Diarization at the end of the meeting** on `system.wav`, with [`pyannote-rs`](https://crates.io/crates/pyannote-rs): pyannote segmentation plus voice embeddings, in ONNX and compatible with our `ort` (it asks for `^2.0.0-rc.10`). It would assign "Speaker 1", "Speaker 2"… to each phrase. Then, in the meeting, each person could be given a name and the notes would use it.
   - A test is needed first: quality in Spanish, processing time and model licenses.
   - Live diarization would be a later step.

## 6. Notes

Very good:

- They fixed the names the transcription got wrong: the guest and the podcast's name.
- They told host and guest apart.
- They noticed that the English "Me" lines were echo, not participation.
- The automatic title describes the content well.

Possible tweaks:

- Have them fix obvious transcription errors without commenting on them ("the transcript writes it as…"), unless the doubt affects the content.
- For podcasts or talks, the meeting structure (decisions, tasks) is unnecessary: this fits the per-meeting-type templates, already in the backlog.

## 7. Logs

- **Time is shown in UTC** (20:18 for a recording at 21:18). `tauri-plugin-log` has a local time option.
- **No summary on stop:** phrases, discarded drafts, engine time, segments flagged as echo, and notes duration with the provider used. Without it we cannot tell whether the engine is saturated live, with drafts every 700 ms of phrases up to 20 s on both channels.
- System capture takes about 2 s to start after the microphone's (creating the tap). It does not matter, because recording starts when both are ready.

## Second live test, with 0.2.0

Another stretch of the same kind of podcast (10 min, through speakers) with echo cancellation and smart cutting already in the app:

| | First test (0.1.0) | With 0.2.0 |
|---|---|---|
| Microphone phrases | 36, all echo | 2, both from the user |
| Echo that slipped in as "Me" | 8 | 0 |
| System phrases force-cut at 20 s | 29 of 55 | 0 of 61 |

One of the user's own phrases (7 s) was spoken over the podcast and was transcribed correctly.
