# Third-party software and models

Nokoe is MIT licensed ([LICENSE](LICENSE)). It is built on open source libraries, and it downloads models and tools from their own sources when you ask for them. This file says what they are and under which licenses.

## Models and tools downloaded at runtime

They are not included in the app or in this repository.

| What | Used for | Source | License |
|---|---|---|---|
| Parakeet TDT 0.6B v3, by NVIDIA, converted to ONNX by istupakov | Transcription (default) | [Hugging Face](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx) | CC-BY-4.0 |
| Whisper (ggml format), by OpenAI | Transcription in Catalan and other languages | [Hugging Face](https://huggingface.co/ggerganov/whisper.cpp) | MIT |
| Silero VAD v4 | Voice activity detection | [GitHub](https://github.com/snakers4/silero-vad) | MIT |
| pyannote segmentation 3.0 | Voice separation | [pyannote-rs releases](https://github.com/thewh1teagle/pyannote-rs) | MIT |
| WeSpeaker CAM++, trained on VoxCeleb | Voice separation | [pyannote-rs releases](https://github.com/thewh1teagle/pyannote-rs), from [WeSpeaker](https://github.com/wenet-e2e/wespeaker) | CC-BY-4.0: WeSpeaker's models follow their dataset's license, VoxCeleb's ([pretrained models](https://github.com/wenet-e2e/wespeaker/blob/master/docs/pretrained.md)); the model card on Hugging Face says Apache-2.0. Both allow it with attribution |
| yt-dlp | Import from a URL | [GitHub releases](https://github.com/yt-dlp/yt-dlp) | Unlicense |

## Libraries in the app

The Rust core and the window use several hundred open source libraries, listed in `src-tauri/Cargo.lock` and `package-lock.json`. Nearly all are MIT, Apache-2.0, BSD, ISC, Zlib or Unicode licensed. There is no GPL or AGPL code. These are under the **MPL-2.0** and are used unmodified, with their source available on crates.io:

- `symphonia` and its codec and format crates (audio decoding);
- `cssparser`, `cssparser-macros`, `selectors` and `dtoa-short` (through Tauri's HTML handling);
- `option-ext`.

Notable libraries: [Tauri](https://tauri.app), [cpal](https://github.com/RustAudio/cpal), [transcribe-rs](https://docs.rs/crate/transcribe-rs), [ONNX Runtime](https://onnxruntime.ai) through [`ort`](https://ort.pyke.io), [whisper.cpp](https://github.com/ggerganov/whisper.cpp), [sonora](https://github.com/dignifiedquire/sonora) (WebRTC echo cancellation), [rmcp](https://github.com/modelcontextprotocol/rust-sdk) (the MCP server; Apache-2.0), [React](https://react.dev), [i18next](https://www.i18next.com) and [Lucide](https://lucide.dev) icons.

To list every Rust library with its license:

```bash
cd src-tauri && cargo metadata --format-version 1 | jq -r '.packages[] | "\(.name) \(.version) \(.license)"' | sort
```

## The logo's fonts

The kanji in the logo (D73) are drawn with **Yuji Syuku** and **Shippori Mincho**, from Google Fonts, under the SIL Open Font License 1.1, which allows using them in a logo. They are only loaded to render the logo's images (`scripts/logo/`); the app does not include them.
