# 4. Transcripción en vivo: niveles y motores

> Investigación del 4 de diciembre de 2026.

## Requisito

Queremos que el texto vaya apareciendo **mientras se habla**, no al final. El modo "push to talk" (como Handy) o "grabar y procesar" (como ownscribe) tiene dos problemas: no ves nada hasta el final y, si algo falla, se puede perder o cortar todo.

## Los tres niveles de "en vivo"

| Nivel | Cómo funciona | Qué ves | Quién lo hace |
|---|---|---|---|
| **1. Al final** | Graba todo y transcribe al parar | Nada hasta el final | ownscribe, Handy |
| **2. Por frases** | Un VAD corta el audio en cada pausa y transcribe cada trozo al cerrarse | Cada frase aparece 1–2 s después de terminarla | Meetily |
| **3. Streaming real** | El modelo devuelve texto provisional que se va corrigiendo y luego se fija | Palabra a palabra, como el dictado del micro de Claude | Dictado de Apple, modelos de streaming |

### Cómo trocea Meetily (nivel 2)

No corta en bloques de tiempo fijo, sino en las pausas naturales, con Silero VAD (crate `silero_rs`; al implementarlo se usó el Silero que trae `transcribe-rs`, ver `transcription/segmenter.rs`):

- Umbrales de voz: 0,50 para empezar a considerar voz, 0,35 para dejar de hacerlo (los valores por defecto de Silero).
- 300 ms de margen antes de cada frase y 400 ms después.
- Duración mínima de 250 ms, para no generar fragmentos diminutos.
- Tiempo de espera de silencio (redemption) configurable y un tope para cuando alguien habla sin pausa.
- El audio entra a 48 kHz y los segmentos se envían a 16 kHz a los workers de transcripción.
- Parakeet no da resultados parciales (`is_partial: false`).

### Nuestro enfoque: "nivel 2,5"

Parakeet es rapidísimo: en una prueba en un M2 Pro transcribió 7,5 minutos de audio en unos 2 segundos. Eso permite:

1. Volver a transcribir la **frase en curso** cada ~0,5 s y mostrarla como borrador.
2. **Fijarla** cuando el VAD detecta la pausa.

Visualmente se parece al streaming real, pero con un modelo normal y robusto.

### Robustez

Siempre grabamos en paralelo **dos WAV a disco** (micro y sistema). Si algo falla, no se pierde nada, y al final se puede volver a transcribir la reunión con un modelo mejor o con diarización.

## Motores que permiten nivel 2 o 3 en local

| Motor | Nivel | Español | Desde dónde se usa | Notas |
|---|---|---|---|---|
| **Parakeet TDT v3** vía [`transcribe-rs`](https://docs.rs/crate/transcribe-rs) | 2 (2,5 con el truco) | ✅ | Rust | **Elegido.** Crate multimotor: Parakeet (ONNX), Whisper (whisper.cpp), Moonshine, SenseVoice… Ligada a Handy |
| **Apple SpeechAnalyzer / SpeechTranscriber** (macOS 26+) | 3 (resultados provisionales + finales) | ✅ | Swift | Sin descargar modelos y pensado para reuniones largas. Hay pruebas que lo ponen a la altura de Whisper y otras por detrás; no hay datos en español |
| [**parakeet-mlx**](https://pypi.org/project/parakeet-mlx/) `transcribe_stream` | 3 (tokens borrador + finales) | ✅ (v3) | Python | Para Apple Silicon |
| [**FluidAudio**](https://github.com/FluidInference/FluidAudio) | 2–3 | ✅ | Swift | Parakeet v3 en el Neural Engine; streaming con Parakeet EOU (inglés) y Nemotron streaming multilingüe; diarización en vivo (Sortformer, LS-EEND) |
| [**Voxtral Realtime**](https://mistral.ai/news/voxtral-transcribe-2) (Mistral) | 3 (~480 ms) | ✅ | Python / servidor | Pesos abiertos (Apache 2.0), 4B parámetros, 13 idiomas. La v1 está deprecada; falta comprobar si la nueva tiene pesos abiertos |
| [**WhisperLiveKit**](https://github.com/QuentinFuxa/WhisperLiveKit) | 3 | ✅ | Servidor Python con WebSocket | Whisper con SimulStreaming o LocalAgreement, Qwen3-ASR, diarización. No captura audio: se lo envías tú |
| [**sherpa-onnx**](https://docs.rs/sherpa-onnx) | 2–3 | ⚠️ | Rust / C | Ejemplos en Rust de streaming con VAD; solo está confirmado Parakeet en inglés (v2) |

**Idiomas de Parakeet v3:** 25 idiomas europeos con autodetección (español, inglés, francés, alemán, italiano, portugués…). No incluye catalán ni euskera; para esos idiomas, Whisper.

**Validación:** Parakeet v3 ya se ha usado con buena calidad en Handy, así que no hace falta una prueba previa.
