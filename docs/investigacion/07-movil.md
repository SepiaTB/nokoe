# App en el móvil para reuniones en persona

Análisis para decidir (4 de diciembre de 2026). Pregunta: ¿podemos tener la app en el móvil para grabar reuniones y conversaciones en persona y sacar notas?

## Respuesta corta

No es «un comando más». Tauri 2 sí compila para iOS y Android, pero hay que montar un entorno de compilación distinto por plataforma, comprobar que el motor de transcripción funciona en el móvil y resolver la distribución. Es un proyecto aparte de varios días, no una opción del de escritorio.

Hay un camino mucho más barato que cubre la necesidad: **grabar con la app de notas de voz del móvil e importar el audio en la app del Mac**.

## Qué haría falta para una app móvil de verdad

| Pieza | Escritorio (ahora) | Móvil |
|---|---|---|
| Interfaz (React) | ✅ | ✅ Tauri 2 la reutiliza, con ajustes de diseño para pantalla pequeña |
| Entorno de compilación | Rust + Command Line Tools | **iOS:** Xcode completo (no lo tenemos) y cuenta de Apple Developer para instalar en el iPhone más de 7 días. **Android:** Android Studio, SDK, NDK y Java |
| Captura | Micro + audio del sistema | Solo micro, que es justo lo necesario en persona. `cpal` funciona en iOS y Android |
| Cancelación de eco | Necesaria sin auriculares | No hace falta: no hay audio del sistema |
| Motor (Parakeet + ONNX Runtime) | ✅ | **Por comprobar.** `ort` necesita una compilación de ONNX Runtime para iOS y Android; no está claro que `transcribe-rs` funcione allí sin cambios |
| Modelo | 670 MB descargados | Los mismos 670 MB en el teléfono. Cabe, pero la memoria y la batería en reuniones largas son un riesgo |
| Grabar en segundo plano | — | iOS exige el modo de audio en segundo plano; si no, se para al bloquear el teléfono |
| Distribución | `.dmg` | App Store y Google Play, o instalación de desarrollo |

Alternativa intermedia: grabar en el móvil y transcribir en la nube (sin Parakeet en el teléfono). Es más simple, pero rompe la idea de transcribir en local.

## Propuesta: importar audio en la app del Mac

1. **Grabar** con la app de notas de voz del iPhone o la grabadora de Android, que ya están optimizadas para grabar horas en segundo plano.
2. **Pasar el fichero** al Mac (AirDrop, iCloud, Drive…).
3. **En la app, «Importar audio»:** decodifica el fichero (m4a, mp3, wav…), lo transcribe con el mismo pipeline (VAD + Parakeet) y crea una reunión normal, con notas, participantes y separación de voces.

Para decodificar basta con [`symphonia`](https://crates.io/crates/symphonia), que es Rust puro (AAC/m4a, MP3, FLAC, WAV), sin herramientas nuevas. Además, sirve para reprocesar cualquier grabación. En una reunión en persona todo llega por un solo canal, así que la separación de voces es justo lo que la hace útil.

**Para decidir:**
- ¿Hacemos la importación de audio (pequeño, encaja ya)?
- ¿Dejamos la app móvil nativa para cuando la importación se quede corta?

**Decidido (5 de diciembre, D39):** se hace la importación de audio. La app móvil nativa queda para cuando se quede corta.
