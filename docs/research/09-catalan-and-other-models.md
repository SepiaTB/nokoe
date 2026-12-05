# Catalan and a transcription model picker

Analysis for a decision (December 4, 2026). Question: can we pick another model depending on the language or the hardware? Specifically, is there anything for Catalan?

## Parakeet does not know Catalan

Parakeet v3 covers 25 European languages and Catalan is not one of them. I checked it with the macOS Catalan voice:

- **Spoken (Montse):** "Bon dia a tothom. Avui revisarem el pressupost del segon trimestre…"
- **Transcribed by Parakeet:** "Bon dia to Tom, a voi ravvisarem al prasu postal secondo trimestre…"

For Spanish and English, which is what we have tested, it works very well.

## Which models do know Catalan

| Option | Catalan quality | Local | How it fits |
|---|---|---|---|
| **Whisper** (large-v3 or turbo), by OpenAI | Good: Catalan is well represented in its data | ✅ | `transcribe-rs` offers it in two ways, and both have a catch (below) |
| Whisper fine-tuned for Catalan ([projecte-aina](https://huggingface.co/projecte-aina), BSC) | Better | ✅ | Same engine as Whisper, with a different model |
| Canary 1B v2 (NVIDIA) | Does not include Catalan | — | Ruled out |
| Whisper in the cloud (OpenAI, Groq) | Good | ❌ | Easy, but the audio leaves the Mac |

The two ways to use Whisper locally with `transcribe-rs`:

1. **`whisper-cpp`** compiles whisper.cpp, which **needs `cmake`**. That clashes with the rule of building without extra tools; it is the same decision as with voice separation, where we chose pure Rust.
2. **`whisperfile`**: runs a prebuilt whisper binary (a single executable, from llamafile) as a separate process. Nothing to compile, but the executable and the model have to be downloaded: turbo, about 800 MB; large-v3, about 1.6 GB.

Whisper is slower than Parakeet and, without a GPU, the live draft would be tighter. For Catalan, transcribing per phrase without a draft, or at the end of the meeting, might be enough.

## What a picker would look like

The engine is already behind the `SpeechEngine` trait, so adding one is a contained change:

- **Settings → Transcription → Model:** "Parakeet (fast; Spanish, English and 23 more)" or "Whisper (Catalan and almost 100 languages; slower)".
- With Whisper, a **language** option appears, which Whisper does accept. That brings back the language question, which made no sense with Parakeet.
- Each model is downloaded from the app the first time, as now.

**To decide:**
- Do we really need Catalan (meetings in Catalan)?
- If so, `whisperfile` (nothing to compile, more downloads) or `cmake` for whisper.cpp?

**Decided (December 5, D40):** yes, it is needed, for the occasional meeting. There will be a models section like Handy's (you choose your languages and it suggests models), with Whisper via whisper.cpp and Metal, which needs `cmake`. It will work live, and an already recorded meeting can be transcribed again with another model.

**Verified (December 5, 0.10.0):** with Whisper Large v3 Turbo (q5_0) and the language set to Catalan, Montse's sentence above comes out exactly, "Bon dia a tothom. Avui revisarem el pressupost del segon trimestre.", in 1.2 s (`cargo test --test real_model -- --ignored`).
