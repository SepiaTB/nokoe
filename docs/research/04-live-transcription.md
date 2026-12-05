# 4. Live transcription: levels and engines

> Research from December 4, 2026.

## Requirement

We want the text to appear **while people are speaking**, not at the end. The "push to talk" mode (like Handy) or "record and process" mode (like ownscribe) has two problems: you see nothing until the end and, if something fails, everything can be lost or cut off.

## The three levels of "live"

| Level | How it works | What you see | Who does it |
|---|---|---|---|
| **1. At the end** | Records everything and transcribes on stop | Nothing until the end | ownscribe, Handy |
| **2. Per phrase** | A VAD splits the audio at each pause and transcribes each chunk when it closes | Each phrase appears 1–2 s after it ends | Meetily |
| **3. True streaming** | The model returns provisional text that keeps being corrected and is then finalized | Word by word, like Claude's mic dictation | Apple dictation, streaming models |

### How Meetily chunks audio (level 2)

It does not split into fixed-length time blocks but at natural pauses, with Silero VAD (`silero_rs` crate; the implementation ended up using the Silero bundled with `transcribe-rs`, see `transcription/segmenter.rs`):

- Speech thresholds: 0.50 to start considering it speech, 0.35 to stop (Silero's defaults).
- 300 ms of padding before each phrase and 400 ms after.
- Minimum duration of 250 ms, to avoid tiny fragments.
- Configurable silence timeout (redemption) and a cap for when someone talks without pausing.
- Audio comes in at 48 kHz and segments are sent at 16 kHz to the transcription workers.
- Parakeet does not give partial results (`is_partial: false`).

### Our approach: "level 2.5"

Parakeet is extremely fast: in a test on an M2 Pro it transcribed 7.5 minutes of audio in about 2 seconds. That makes it possible to:

1. Re-transcribe the **current phrase** every ~0.5 s and show it as a draft.
2. **Finalize it** when the VAD detects the pause.

Visually it looks like true streaming, but with a regular, robust model.

### Robustness

We always record **two WAV files to disk** in parallel (mic and system). If something fails, nothing is lost, and at the end the meeting can be re-transcribed with a better model or with diarization.

## Engines that allow level 2 or 3 locally

| Engine | Level | Spanish | Used from | Notes |
|---|---|---|---|---|
| **Parakeet TDT v3** via [`transcribe-rs`](https://docs.rs/crate/transcribe-rs) | 2 (2.5 with the trick) | ✅ | Rust | **Chosen.** Multi-engine crate: Parakeet (ONNX), Whisper (whisper.cpp), Moonshine, SenseVoice… Tied to Handy |
| **Apple SpeechAnalyzer / SpeechTranscriber** (macOS 26+) | 3 (provisional + final results) | ✅ | Swift | No model downloads, and designed for long meetings. Some tests put it on par with Whisper and others behind; there is no data for Spanish |
| [**parakeet-mlx**](https://pypi.org/project/parakeet-mlx/) `transcribe_stream` | 3 (draft + final tokens) | ✅ (v3) | Python | For Apple Silicon |
| [**FluidAudio**](https://github.com/FluidInference/FluidAudio) | 2–3 | ✅ | Swift | Parakeet v3 on the Neural Engine; streaming with Parakeet EOU (English) and multilingual Nemotron streaming; live diarization (Sortformer, LS-EEND) |
| [**Voxtral Realtime**](https://mistral.ai/news/voxtral-transcribe-2) (Mistral) | 3 (~480 ms) | ✅ | Python / server | Open weights (Apache 2.0), 4B parameters, 13 languages. v1 is deprecated; still to check whether the new one has open weights |
| [**WhisperLiveKit**](https://github.com/QuentinFuxa/WhisperLiveKit) | 3 | ✅ | Python server with WebSocket | Whisper with SimulStreaming or LocalAgreement, Qwen3-ASR, diarization. It does not capture audio: you send it |
| [**sherpa-onnx**](https://docs.rs/sherpa-onnx) | 2–3 | ⚠️ | Rust / C | Rust examples of streaming with VAD; only English Parakeet (v2) is confirmed |

**Parakeet v3 languages:** 25 European languages with auto-detection (Spanish, English, French, German, Italian, Portuguese…). It does not include Catalan or Basque; for those languages, Whisper.

**Validation:** Parakeet v3 has already been used with good quality in Handy, so no prior test is needed.
