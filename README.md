# meeting-notes

> Nombre provisional.

App de escritorio para macOS que transcribe **en local** cualquier reunión o audio del ordenador (Teams, Google Meet, Slack, YouTube, Twitch…) y genera notas con IA. Sin bots que se unan a la llamada y sin conectores por plataforma.

**Estado:** fases 0–4 implementadas, con historial, búsqueda y borrado. La captura con audio y permisos reales está **pendiente de probar**: ver [docs/pruebas.md](docs/pruebas.md).

## Qué hace

- Vive en la **barra de menús**: clic para abrir la ventana, Ctrl+⌥+N para mostrarla u ocultarla y **Ctrl+⌥+R para empezar o parar** la grabación (aparece «● REC»).
- Captura **dos fuentes por separado**: tu micrófono («Yo») y el audio del sistema («Otros»). Así sabe quién habla sin diarización.
- Transcribe **en local con Parakeet v3**, frase a frase mientras se habla, con un borrador en vivo que se fija en cada pausa.
- Guarda siempre **dos WAV de seguridad**: si algo falla, no se pierde la reunión.
- Detecta el **eco** cuando no usas auriculares (las frases de los demás captadas por tu micro).
- Genera **notas con IA** al terminar (resumen, decisiones, tareas, preguntas abiertas) y, si quieres, **notas en vivo** cada pocos minutos. Proveedores:
  - **Claude** con tu API key (guardada en el Llavero).
  - **Claude Code** con tu sesión (`claude -p`).
  - Un **modelo local** (Ollama, LM Studio…).
- **Vocabulario**: una lista de nombres propios y términos para que la IA corrija lo que Parakeet no reconoce.
- **Historial** de reuniones con búsqueda (título, notas y transcripción), título editable, copiar notas, abrir la carpeta y borrar (a la Papelera).

## Requisitos

- macOS 14.6 o posterior, con Apple Silicon.
- Para compilar: Rust (stable), Node.js y las Xcode Command Line Tools.
- La primera vez, la app descarga el modelo Parakeet v3 (~670 MB).

## Uso

```bash
npm install
npm run tauri dev
```

Para generar una app instalable:

```bash
npm run tauri build -- --bundles app
open src-tauri/target/release/bundle/macos/meeting-notes.app
```

- La primera grabación pedirá permiso para el **micrófono** y para **grabar el audio del sistema**.
- Cerrar la ventana solo la oculta. Para salir de verdad, usa «Salir» en el menú del icono.
- Las reuniones se guardan en `~/Library/Application Support/com.meetingnotes.desktop/meetings/`, una carpeta por reunión.

## Desarrollo

| Comando | Para qué |
|---|---|
| `npm run tauri dev` | La app completa en modo desarrollo |
| `npm run dev` y abrir http://localhost:1420 | Solo la interfaz, con un **núcleo simulado** que imita una grabación (sin micro ni Rust) |
| `cd src-tauri && cargo test` | Tests del núcleo, incluida una prueba de integración del pipeline de grabación |
| `cd src-tauri && cargo run --release --example transcribe_wav -- audio.wav [--notes claude-cli]` | Pipeline real (VAD + Parakeet y, opcionalmente, notas) sobre un fichero WAV |

Estructura:

- `src-tauri/src/`: el núcleo en Rust. Detalle en [docs/arquitectura.md](docs/arquitectura.md).
- `src/`: la ventana en React + TypeScript.
  - `components/`: las vistas.
  - `api.ts`: los commands.
  - `types.ts`: los tipos compartidos con el núcleo.
  - `dev/mockCore.ts`: el núcleo simulado.

## Stack

- **App:** Tauri v2, con núcleo en Rust y ventana en React + TypeScript (Vite).
- **Captura:** `cpal` 0.18 para el micro y el audio del sistema (Core Audio process taps).
- **Segmentación:** Silero VAD (`transcribe-rs`).
- **Transcripción:** Parakeet TDT 0.6B v3 int8 en ONNX (`transcribe-rs`).
- **Notas:** API de Claude por HTTP, servidor compatible con OpenAI o `claude -p`.

## Documentación

| Documento | Contenido |
|---|---|
| [docs/decisiones.md](docs/decisiones.md) | Qué se ha decidido, por qué y qué se descartó (D1–D18) |
| [docs/requisitos-y-hoja-de-ruta.md](docs/requisitos-y-hoja-de-ruta.md) | Estado de cada requisito y fase, y pendientes |
| [docs/arquitectura.md](docs/arquitectura.md) | Módulos, hilos, contrato interfaz ↔ núcleo y datos en disco |
| [docs/pruebas.md](docs/pruebas.md) | Lista de comprobación para probar con audio real |
| [docs/investigacion/01-como-funciona.md](docs/investigacion/01-como-funciona.md) | Cómo funcionan los tomadores de notas, el flujo y los costes |
| [docs/investigacion/02-captura-de-audio.md](docs/investigacion/02-captura-de-audio.md) | Captura del sistema y del micro en macOS, Windows y Linux |
| [docs/investigacion/03-soluciones-existentes.md](docs/investigacion/03-soluciones-existentes.md) | Meetily, ownscribe y compañía: comparativa |
| [docs/investigacion/04-transcripcion-en-vivo.md](docs/investigacion/04-transcripcion-en-vivo.md) | Niveles de «en vivo» y motores de transcripción |
| [docs/investigacion/05-app-de-escritorio.md](docs/investigacion/05-app-de-escritorio.md) | Tauri, dónde vive el núcleo y el contrato |
| [docs/referencias.md](docs/referencias.md) | Todos los enlaces |

## Créditos

- [Meetily](https://github.com/Zackriya-Solutions/meetily) (MIT) y [Handy](https://github.com/cjpais/Handy) (MIT) sirvieron de referencia para la arquitectura de captura, VAD y transcripción. No se ha copiado código de ninguno de los dos.
- Parakeet TDT v3 es de NVIDIA; la conversión a ONNX es de [istupakov](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx).
- [Silero VAD](https://github.com/snakers4/silero-vad).
