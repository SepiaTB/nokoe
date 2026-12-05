# 1. How meeting note-takers work

> Research from December 4, 2026.

## Two families

| Family | How it works | Examples | Problem for us |
|---|---|---|---|
| **Bots that join the call** | They join the meeting as one more participant and receive the platform's audio | Otter, Fireflies, Fathom, Recall.ai API | They need a connector per platform (Teams, Meet, Zoom…): coupling |
| **Local capture, no bot** | They record the microphone and whatever comes out of the speakers on your computer | Granola, Meetily, Hyprnote, interview copilots | None: it works with any app that plays sound on the computer |

This project belongs to the second family: **we hook into the operating system, not into Teams**. That way it works the same for Teams, Google Meet, Slack, YouTube, Twitch or anything else.

## The typical flow

```
Microphone ──► "Me"     ─┐
                         ├─► 16 kHz mono ─► VAD ──────► Parakeet ─► segments
System    ──► "Others" ──┘   (resampling)   (splits     (local)    {channel, t0, t1, text}
audio                                       into                      │
                                            phrases)                  ▼
                        Live notes   ◄── LLM every 2–5 min ◄── transcript
                        Final notes  ◄── LLM at the end    ◄── (JSONL / SQLite)
```

1. **Two separate channels.** If the mic and the system are captured separately, we know who is speaking for free: "Me" versus "Others". There is no need to mix them.
2. **VAD (voice activity detection)**, for example Silero VAD: splits the audio into phrases using the silences. Parakeet TDT transcribes in chunks, so the usual approach is to hand it each phrase as soon as it ends. See [04-live-transcription.md](04-live-transcription.md).
3. **Diarization (optional).** The "Others" channel mixes all the other participants. Telling one person from another requires diarization (pyannote, Sortformer, LS-EEND). It is not needed to start with: the LLM gets by fairly well with the context.
4. **The LLM steps in at two points:**
   - **Live:** every few minutes it receives the notes so far plus the new segments, and returns the updated notes (incremental summary). That way the whole transcript does not have to be resent each time.
   - **At the end:** it receives the full transcript and generates a summary, decisions, action items with owner and date, and open questions.

### Tricks that greatly improve the notes

- Give the LLM the meeting's **title and attendees** (from the calendar) so it can fix mistranscribed names.
- Let the user write **quick notes** during the meeting and have the LLM fill them in with the transcript. This is what Granola does.

## LLM cost

A 1-hour meeting is about 9,000 spoken words, roughly 15,000 input tokens. It fits whole in the context of any current model, with no chunking. With ~2,000 output tokens for the notes:

| Model (prices as of December 2026) | Input / output per million tokens | Approx. cost per 1-hour meeting |
|---|---|---|
| Claude Opus 5.5 | $4 / $20 | ~$0.10 |
| Claude Sonnet 5.5 | $2 / $10 | ~$0.05 |
| Claude Haiku 5.5 | $0.10 / $0.50 | < $0.01 |
| Local model (Ollama) | — | $0 |

Incremental notes add little if only the current notes and the new segments are sent.

## Privacy and use at work

- Tell the attendees that the meeting is being transcribed (consent, GDPR).
- The audio and the transcript always stay local. At most the text leaves the machine, and only if a cloud provider is chosen.
