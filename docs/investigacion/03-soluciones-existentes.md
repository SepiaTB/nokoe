# 3. Soluciones existentes

> Investigación del 4 de diciembre de 2026. Meetily y ownscribe se revisaron leyendo su código, no solo los README.

## Panorama

| Proyecto | Tipo | Resumen |
|---|---|---|
| [Meetily](https://github.com/Zackriya-Solutions/meetily) | App de escritorio (Tauri: Rust + Next.js) | La más parecida a nuestra idea. Open core |
| [ownscribe](https://github.com/paberr/ownscribe) | CLI en Python + ayudante en Swift | Graba, transcribe al final y resume. 100 % gratis |
| [Hyprnote](https://www.ycombinator.com/launches/OEu-hyprnote-open-source-ai-notetaker-for-enterprises) | App de escritorio, GPL-3 | Local-first. Parece que se ha renombrado; estado incierto |
| [Handy](https://github.com/cjpais/Handy) | App de dictado (Tauri), MIT | Push to talk con el micro. **No** captura el audio del sistema ni toma notas |
| [call-copilot](https://pypi.org/project/call-copilot/) (`rec`) | CLI | Core Audio taps + faster-whisper |
| [minutes](https://github.com/silverstein/minutes) | CLI en Rust | Parakeet/Whisper, pero desde la CLI necesita BlackHole para el audio del sistema |
| [MacParakeet](https://github.com/moona3k/macparakeet) | App (GPL-3) con CLI | Parakeet, sistema + micro, solo Apple Silicon |
| [Recap](https://github.com/RecapAI/Recap) | App | WhisperKit + Ollama/OpenRouter |
| [meetcap](https://pypi.org/project/meetcap/) | CLI | Depende de BlackHole |
| [AudioCap](https://github.com/insidegui/AudioCap) | Código de ejemplo | Para aprender la API de taps |
| [audiotee](https://github.com/makeusabrew/audiotee) | Pieza suelta | Saca el audio del sistema por la salida estándar |

## Comparativa detallada: Meetily vs. ownscribe

| | **Meetily** | **ownscribe** |
|---|---|---|
| **Qué es** | App de escritorio (Tauri: Rust + Next.js) | CLI en Python (~4.000 líneas) + ayudante en Swift (~1.000) |
| **Instalación** | Instalador .dmg | `uvx ownscribe`; descarga varios GB (PyTorch, WhisperX, modelos) |
| **Plataformas** | macOS, Windows, Linux | Solo macOS con Apple Silicon para capturar el audio del sistema |
| **Captura en macOS** | Core Audio taps por defecto (crate `cidre`); ScreenCaptureKit como alternativa | ScreenCaptureKit (el README dice Core Audio taps, pero el código no). La terminal necesita permiso de grabación de pantalla |
| **¿Yo vs. otros?** | Mezcla micro y sistema en un solo flujo antes de transcribir (`pipeline.rs`). Saber quién habla es de Pro | Graba micro y sistema por separado, pero los fusiona antes de transcribir |
| **Transcripción en vivo** | ✅ Por frases, con Silero VAD | ❌ Transcribe el WAV completo al parar |
| **Motor de voz** | Parakeet (ONNX con `ort`) o Whisper (`whisper-rs`) | Solo Whisper (WhisperX, modelo `base` por defecto) |
| **Diarización** | De pago | Gratis (pyannote, requiere token de HuggingFace) |
| **LLM para resumen** | Ollama, Claude directo, Groq, OpenRouter, endpoint compatible con OpenAI | Modelo local Phi-4-mini, Ollama, endpoint compatible con OpenAI. Claude no viene integrado |
| **Plantillas** | JSON en `~/Library/Application Support/Meetily/templates/` + campo de prompt libre (gratis). El editor de plantillas es de Pro | En `config.toml` (`system_prompt` + `prompt` con `{transcript}`), gratis |
| **Datos** | SQLite interna (`meeting_minutes.db`) | Carpetas `~/ownscribe/fecha_titulo/` con Markdown o JSON |
| **Exportar** | Copiar al portapapeles. PDF, DOCX y Markdown son de Pro | Los ficheros ya están en disco |
| **Extras** | Importar audio y re-transcribir | `ask`, `resume`, `transcribe`, corte automático por silencio |
| **Telemetría** | PostHog, desactivado por defecto | Ninguna |

### Modelo de negocio y mantenimiento (a 4 de diciembre de 2026)

**Meetily** es *open core*:

- La edición Community es MIT y gratis.
- **Meetily Pro** cuesta 10 $/usuario/mes en pago anual (14 días de prueba) e incluye identificación de quién habla, editor de plantillas, exportación PDF/DOCX/Markdown, detección automática de reuniones e integraciones por MCP, CLI, webhooks y API. Calendario y "chatear con reuniones" están anunciados como próximamente.
- No hay bloqueos de licencia dentro del código gratuito: Pro es un producto aparte.
- Lo mantiene sobre todo la empresa Zackriya: sus dos cuentas principales suman unos 540 commits.
- Cifras: 33.200 estrellas, 3.700 forks, 431 issues abiertos, v0.5.0 del 14 de noviembre de 2026.
- El repositorio arrastra código antiguo: un backend en Python sin soporte y ficheros `_old` y `.backup`.

**ownscribe** es 100 % gratis (MIT):

- Lo mantiene prácticamente una persona (74 de unos 97 commits).
- Cifras: 110 estrellas, v0.15.0 del 14 de agosto de 2026.
- Interfaces limpias: un `Transcriber` con `transcribe(audio_path)` y un `Summarizer` con `_complete`, `chat`, `generate_title` e `is_available`.

### Capacidad de extenderlos

- **Meetily:** la personalización ligera es gratis (plantillas, prompt, elegir proveedor). Para construir encima, las vías oficiales (API, CLI, MCP, webhooks) son de Pro. En la versión gratuita solo queda leer su SQLite, con un esquema que puede cambiar, o hacer un fork de una app grande en Rust + Next.js.
- **ownscribe:** fácil de modificar (añadir Parakeet o Claude es un fichero cada uno), pero está pensado para "grabar y luego procesar".

## Conclusión

- **ownscribe queda descartado como núcleo.** Toda su arquitectura es por lotes: `recorder.start()` → espera → `recorder.stop()` → `transcriber.transcribe(fichero_completo)`. Convertirlo a transcripción por bloques supondría reescribir la grabación, la transcripción y el pipeline. Sigue siendo útil como inspiración para las plantillas, el resumen de reuniones largas por trozos y el comando `ask`.
- **Meetily es nuestra referencia de código** para la captura (`core_audio.rs`), la segmentación (`vad.rs`, `pipeline.rs`) y la transcripción (`audio/transcription/`). Su licencia MIT permite copiar código manteniendo la atribución.
- Ver las decisiones en [../decisiones.md](../decisiones.md).
