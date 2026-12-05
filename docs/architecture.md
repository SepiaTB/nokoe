# Arquitectura del código

> Estado a 4 de diciembre de 2026 (fases 0–4 implementadas, más los ajustes de D21). Para el porqué de cada elección, ver [decisions.md](decisions.md).

## Visión general

```
┌──────────────────────── App Tauri (un solo binario) ────────────────────────┐
│                                                                              │
│  Ventana (React + TS, src/)              Núcleo (Rust, src-tauri/src/)       │
│  · Grabación / Reuniones / Ajustes  ──invoke──►  commands.rs                 │
│  · api.ts (commands), hooks.ts      ◄──emit────  events.rs                   │
│                                                                              │
│  Icono de la barra de menús y atajos globales: shell.rs                      │
└──────────────────────────────────────────────────────────────────────────────┘
```

## Módulos del núcleo (`src-tauri/src/`)

| Módulo | Qué hace |
|---|---|
| `audio/capture.rs` | Abre el micro y el audio del sistema con `cpal`. En macOS, abrir un stream de entrada sobre el dispositivo de **salida** crea un Core Audio process tap (macOS 14.6+). Convierte a mono `f32` |
| `audio/resample.rs` | Remuestreo en streaming a 16 kHz: FIR paso bajo (sinc con ventana Blackman, 127 coeficientes) + interpolación lineal |
| `audio/wav.rs` | WAV de seguridad (16 kHz, 16 bits); actualiza la cabecera cada 5 s |
| `audio/import.rs` | Lee ficheros de audio para «Importar audio» (m4a, mp3, wav, flac, ogg) con `symphonia`, en mono y a 16 kHz (D39) |
| `audio/level.rs` | RMS → nivel 0..1 (−60..0 dBFS) para los medidores |
| `audio/aec.rs` | Cancelación de eco (AEC3 de WebRTC vía `sonora`): limpia el micro con el audio del sistema como referencia (D25) |
| `transcription/mod.rs` | Trait `SpeechEngine` y su implementación `ParakeetEngine` (Parakeet TDT v3 int8 vía `transcribe-rs`) |
| `transcription/segmenter.rs` | VAD Silero suavizado y troceo por frases: emite `Draft` cada 700 ms y `Final` al cerrar la frase |
| `transcription/offline.rs` | Transcribe un audio ya grabado: VAD y segmentador como en vivo, pero solo frases finales, con progreso. Lo usa «Importar audio» (D39) y lo usará «Volver a transcribir» (D40) |
| `transcription/mod.rs` | Trait `SpeechEngine` con Parakeet y, en macOS, Whisper (whisper.cpp con Metal, D40), que además limpia las alucinaciones típicas |
| `transcription/worker.rs` | Hilo único dueño del modelo. Descarta borradores obsoletos y procesa primero los finales. Si falla una frase final, lo comunica y la sesión avisa en la ventana (como mucho una vez por minuto) |
| `transcription/echo.rs` | Detección de eco: un segmento del micro cuyas palabras aparecen en el audio del sistema de ese momento (D20) |
| `session.rs` | Una grabación: hilos de captura, procesamiento por canal, colector, niveles y notas en vivo |
| `diarization/` | Separación de voces de «Otros» al terminar (D31): segmentación de pyannote, huellas CAM++ a partir de un fbank de Kaldi en Rust (`fbank.rs`), agrupamiento y asignación de una persona a cada frase |
| `meetings.rs` | Almacenamiento: una carpeta por reunión |
| `models.rs` | Descarga de Parakeet v3 y Silero VAD |
| `notes/prompts.rs` | Prompts de notas finales y en vivo, vocabulario, extracción del título |
| `notes/templates.rs` | Plantillas de notas por tipo de reunión (D32) y la «Automática», en la que la IA elige (D36) |
| `notes/providers.rs` | API de Claude (HTTP), modelo local y otros servicios compatibles con OpenAI, y Claude Code (`claude -p`). `check` comprueba el proveedor sin generar nada (D21) |
| `settings.rs` | Ajustes en JSON; API keys en el Llavero (`keyring`) |
| `state.rs` | Estado global y acciones: cargar el motor, empezar y parar, generar notas |
| `commands.rs` / `events.rs` | El contrato con la interfaz |
| `lib.rs` | Arranque: plugins (log, opener, portapapeles, diálogos e inicio automático con `--oculta`, que abre la app sin mostrar la ventana), estado y commands |
| `shell.rs` | Icono de la barra (con «● REC»), su menú y los atajos globales. El menú muestra la versión, el estado (con el tiempo de grabación), grabar o parar, las reuniones recientes, copiar las últimas notas, la carpeta, abrir la ventana, ajustes y salir; se rehace cuando cambian la grabación, el motor o las reuniones |

## Hilos durante una grabación

```
 hilo «captura» (cpal)          hilo «audio-mic» / «audio-system»       hilo «transcripcion»
 ┌──────────────────┐  RawChunk  ┌──────────────────────────────┐  Job   ┌──────────────────┐
 │ stream micro     │──────────► │ remuestreo 16 kHz            │──────► │ Parakeet (único, │
 │ stream sistema   │──────────► │ relleno de huecos (reloj)    │        │ compartido entre │
 └──────────────────┘            │ WAV de seguridad             │        │ grabaciones)     │
                                 │ micro: cancelación de eco    │        └────────┬─────────┘
                                 │   (referencia: el sistema)   │                 │ Transcribed
                                 │ niveles · VAD + segmentador  │                 ▼
                                 └──────────────────────────────┘        hilo «colector»
 hilo «niveles» ──► evento audio-level (10 Hz)                          · eco micro/sistema (texto)
 tarea «notas en vivo» (opcional, cada N min)                           · transcript.jsonl (cada 2 s)
                                                                        · eventos transcript-segment
```

**Parar** une todos los hilos en orden: suelta los streams, los canales vacían el segmentador (la última frase se cierra como final), el colector espera a que se transcriba lo pendiente y se guarda `meeting.json` con la duración. Después, si está activado, se generan las notas en segundo plano.

**Alineación de canales.** Cada canal cuenta sus muestras. Si un dispositivo deja de enviar audio más de 1 s, se rellena con silencio para que las marcas de tiempo de micro y sistema sigan alineadas con el reloj. Así funciona la detección de eco y los WAV tienen la misma duración.

## Ventana (`src/`)

- `App.tsx`: barra lateral con las secciones (Grabación, Reuniones, Modelos, Ajustes, Acerca de), el contenido y una barra inferior con el modelo y la versión (D46). Con la ventana estrecha, la barra lateral se queda en iconos.
- `components/settings/SettingRow.tsx`: `SettingsSection` (título en mayúsculas y tarjeta) y `SettingRow` (nombre, explicación en un ⓘ y control a la derecha), con los que se montan Ajustes y «Acerca de».
- «Abrir al iniciar sesión» usa el plugin `autostart` de Tauri desde la propia ventana (`GeneralSettings.tsx`); no se guarda en `settings.json`, sino en el sistema.

## Contrato interfaz ↔ núcleo

### Commands (`commands.rs` ↔ `src/api.ts`)

| Command | Devuelve |
|---|---|
| `get_app_info` | Nombre, versión, atajos, carpeta de reuniones |
| `get_model_status` / `download_models` | Estado de los modelos / descarga lo que falte |
| `get_engine_status` | `not-loaded`, `loading`, `ready` o `error` |
| `get_recording_status` | `idle`, `recording` o `stopping` + datos de la sesión |
| `start_recording` / `stop_recording` | `SessionInfo` / `MeetingMeta` |
| `list_meetings(query?)` / `get_meeting(id)` | Resúmenes (filtrados por título, notas y transcripción, sin tildes) / detalle con segmentos y notas |
| `rename_meeting(id, title)` | `MeetingMeta` |
| `set_participants(id, participants)` | `MeetingMeta` con los participantes, sin vacíos ni repetidos (D28) |
| `diarize_meeting(id)` | Separa las voces de una reunión guardada; número de personas o `null` si faltan los modelos (D31) |
| `set_speaker_name(id, speaker, name)` | `MeetingMeta` con el nombre de una persona detectada (vacío para quitarlo) |
| `accept_speaker_suggestions(id)` | `MeetingMeta` con los nombres que sugirió la IA ya aceptados (D35) |
| `dismiss_speaker_suggestion(id, speaker)` | `MeetingMeta` sin la sugerencia de nombre de esa persona |
| `get_questions` / `ask_meeting(id, question)` / `clear_questions(id)` | Conversación con la IA sobre una reunión (D33) |
| `export_meeting(id, path)` | Guarda la reunión en Markdown: cabecera YAML, notas y transcripción. Con `exportFolder` en los ajustes, el núcleo además la exporta solo al generar las notas, al renombrarla, al separar las voces y al cambiar sus nombres o los participantes (`state::auto_export`, D38) |
| `get_storage(days)` / `delete_meeting_audio(id)` / `delete_old_audio(days)` | Espacio de reuniones y modelos / audio a la Papelera, de una reunión o de las de más de N días (D34) |
| `list_templates` / `set_meeting_template(id, template)` | Plantillas de notas, de serie y propias (`customTemplates` de los ajustes, D37), con su estructura / elegir la de una reunión (`null`: la de por defecto) (D32) |
| `delete_meeting(id)` | Mueve la carpeta de la reunión a la Papelera (no deja borrar la que se está grabando) |
| `generate_notes(id)` | Markdown de las notas |
| `open_meeting_folder(id)` / `open_meetings_folder` | Abre la carpeta de una reunión / la de todas en el Finder |
| `import_audio(path)` / `import_extensions` | Importa un fichero de audio como reunión nueva y devuelve su id: se guarda como `system.wav`, se transcribe y sigue como al parar una grabación (voces y notas) / extensiones para el diálogo (D39) |
| `list_speech_models` / `download_speech_model(id)` / `delete_speech_model(id)` | Catálogo de modelos de transcripción con lo descargado / descargar uno (progreso en `model-download`) / borrar un Whisper que no esté en uso (D40). Cambiar `speechModel` o `transcriptionLanguage` en `save_settings` recarga el motor |
| `retranscribe_meeting(id, model, language)` | Vuelve a transcribir una reunión desde sus WAV con otro modelo o idioma; guarda `transcript.anterior.jsonl` y sigue con voces y notas (D40) |
| `open_logs_folder` | Abre la carpeta de los logs («Acerca de»). La ruta llega en `get_app_info` (`logsDir`) |
| `get_settings` / `save_settings(settings)` | `Settings` |
| `get_secrets_status` / `set_secret({kind, value})` | Qué claves hay en el Llavero (nunca su valor) |
| `check_notes_provider(settings)` | `ProviderCheck`: `ok`, `warning` o `error`, un mensaje y los modelos disponibles. No genera nada (D21) |

### Eventos (`events.rs` ↔ `EVENTS` en `src/api.ts`)

| Evento | Carga |
|---|---|
| `recording-state` | `RecordingStatus` |
| `audio-level` | `{ mic, system }` (0..1), ~10 Hz |
| `transcript-segment` | `{ meetingId, segment, isFinal }`: borradores y frases finales; también reenvía una frase cuando pasa a ser eco |
| `transcript-segment-removed` | `{ meetingId, id }`: borrador cuya frase final quedó vacía |
| `live-notes` | `{ meetingId, markdown }` |
| `notes-status` | `{ meetingId, status: generating/ready/error, error }` |
| `model-download` | `{ file, downloadedBytes, totalBytes }` |
| `engine-status` | `EngineStatus` |
| `app-warning` | Texto para mostrar como aviso |
| `meetings-changed` | — (recargar listas) |
| `navigate` | `{ view: settings/meetings/meeting, meetingId }`: el menú del icono pide mostrar una vista |
| `retranscribe-progress` | Igual que `import-progress`, con el nombre del modelo en `file`: progreso de «Volver a transcribir» |
| `import-progress` | `{ file, stage: decoding/transcribing/done/error, progress, meetingId, error }`: progreso de «Importar audio» |

## Datos en disco

```
~/Library/Application Support/com.meetingnotes.desktop/
  models/
    parakeet-tdt-0.6b-v3-int8/   encoder/decoder int8, nemo128.onnx, vocab.txt (~670 MB)
    silero_vad_v4.onnx           (~1,8 MB)
    diarizacion/                 segmentation-3.0.onnx y wespeaker_en_voxceleb_CAM++.onnx (~35 MB, opcionales)
  meetings/
    2026-12-04_173000/
      meeting.json      título, inicio, fin, duración, participantes y nombres de las voces
      transcript.jsonl  una frase final por línea (con canal, tiempos, marca de eco y persona)
      notes.md          notas finales
      live-notes.md     últimas notas en vivo
      preguntas.json    conversación con la IA sobre la reunión (si la hay)
      mic.wav           micrófono (16 kHz)
      system.wav        audio del sistema (16 kHz)
~/Library/Application Support/com.meetingnotes.desktop/settings.json   (carpeta de configuración)
Llavero: servicio «com.meetingnotes.desktop», cuentas anthropic-api-key / openai-api-key
~/Library/Logs/com.meetingnotes.desktop/                               logs
```

## Pruebas

La estrategia está en D22 y los comandos, en [development.md](development.md#tests). En resumen:

- `cd src-tauri && cargo test`: tests unitarios del núcleo y la prueba de integración del pipeline de grabación (audio sintético, motor falso, sin micro).
- `npm test`: tests de componentes de la interfaz con Vitest y un núcleo falso (`src/test/core.ts`).
- `cd src-tauri && cargo test --test real_model -- --ignored`: voz generada con `say` → Silero → Parakeet, con los modelos reales.
- `cargo run --release --example transcribe_wav -- fichero.wav [--notes claude-cli] [--vocabulary "…"]`: pipeline real sobre un WAV, sin interfaz.
- `npm run dev` y abrir http://localhost:1420: la interfaz con un **núcleo simulado** (`src/dev/mockCore.ts`) que imita una grabación. No se incluye en las builds.
- Pruebas manuales con audio real: [manual-testing.md](manual-testing.md).
