# Desarrollo

Todo lo necesario para trabajar en el código. Para compilar la app y publicar versiones, ver [building.md](building.md); en Windows, [building-windows.md](building-windows.md).

## Requisitos

- macOS 14.6 o posterior con Apple Silicon.
- Rust (stable), Node.js 22, las Xcode Command Line Tools y `cmake` (`brew install cmake`), que compila whisper.cpp para los modelos Whisper (D40). No hace falta Xcode completo.
- Para los ejemplos y el test con el modelo real: los modelos descargados desde la app (en `~/Library/Application Support/com.meetingnotes.desktop/models/`).

## Comandos

| Comando | Para qué |
|---|---|
| `npm install` | Dependencias de la interfaz y de Tauri |
| `npm run tauri dev` | La app completa en modo desarrollo. Los permisos de macOS se piden para la terminal desde la que se lanza, no para la app |
| `npm run dev` y abrir http://localhost:1420 | Solo la interfaz, con un **núcleo simulado** que imita una grabación: sin micro, sin permisos y sin compilar Rust (D17) |
| `npm test` | Tests de componentes de la interfaz (Vitest) |
| `npx tsc --noEmit` | Comprobación de tipos |
| `cd src-tauri && cargo test` | Tests del núcleo, incluida la prueba de integración del pipeline de grabación. Tiene que pasar sin avisos |
| `cd src-tauri && cargo test --test real_model -- --ignored` | Voz generada con `say` → Silero → Parakeet, con los modelos reales |
| `cd src-tauri && cargo test --test voice_separation -- --ignored` | Separación de voces de punta a punta con dos voces de `say` (necesita los modelos de voces) |
| `cd src-tauri && cargo run --release --example diarize_wav -- <carpeta de reunión>` | Separa las voces de una reunión y muestra quién dice cada frase (`--umbral`, `--personas`, `--turnos` para diagnóstico) |
| `cd src-tauri && cargo run --release --example transcribe_wav -- audio.wav [--notes claude-cli]` | Pipeline real sobre un WAV y, opcionalmente, las notas. Sirve para reproducir problemas con los WAV de una reunión |
| `node scripts/screenshots.mjs` | Regenera las capturas del README (con `npm run dev` en marcha y Chrome instalado) |
| `swift scripts/icon.swift src-tauri/icons/app-icon.png` y `npx tauri icon src-tauri/icons/app-icon.png` | Regenera el icono de la app |
| `node scripts/version.mjs` | Versión de la app en cada fichero |
| `npm run release -- X.Y.Z [--ensayo]` | Release desde tu Mac: comprueba, pasa los tests, compila y sube un borrador a GitHub (ver [building.md](building.md)) |
| `npm run landing` y abrir http://localhost:4321 | La página de descarga (`landing/`), con las capturas del README. `npm run landing:build` la deja en `landing/dist` para GitHub Pages, cuando el repositorio sea público (D45) |
| `node scripts/build-windows.mjs [--comprobar] [--con-tests]` | En un PC con Windows: comprueba los requisitos y compila el instalador `.exe` (ver [building-windows.md](building-windows.md)) |

Para generar audio de prueba en español:

```bash
say -v "Eddy (Español (España))" -o prueba.aiff "Mañana revisamos el presupuesto."
afconvert -f WAVE -d LEI16@16000 -c 1 prueba.aiff prueba.wav
```

## Estructura

```
src-tauri/            núcleo en Rust (detalle en architecture.md)
  src/audio/          captura, remuestreo, WAV y niveles
  src/transcription/  segmentador (VAD), motor Parakeet, cola de transcripción y eco
  src/notes/          prompts y proveedores de IA
  src/session.rs      orquestación de una grabación
  src/commands.rs     commands que llama la interfaz
  tests/              test con el modelo real
  examples/           transcribe_wav
src/                  ventana en React + TypeScript
  components/         vistas (grabación, reuniones, ajustes)
  api.ts, types.ts    contrato con el núcleo (tipos duplicados de Rust, en camelCase)
  dev/mockCore.ts     núcleo simulado para npm run dev
  test/               núcleo falso y datos para los tests de componentes
scripts/              versión, capturas del README e icono
docs/                 documentación (en español)
```

## Tests

La estrategia está en D22 de [decisions.md](decisions.md). En resumen:

- **Núcleo:** tests unitarios en cada módulo y una prueba de integración del pipeline de grabación con audio sintético (`session.rs`).
- **Interfaz:** tests de componentes con Vitest y Testing Library. `src/test/core.ts` sustituye a `invoke` y `listen` de Tauri: cada test declara los commands que necesita con `core.on(...)` y lanza eventos con `core.emit(...)`.
- **Modelo real:** `tests/real_model.rs`, ignorado por defecto porque necesita los modelos.
- **Manual:** permisos y audio real, con [manual-testing.md](manual-testing.md).

## Convenciones

- Todo en español: código, comentarios, interfaz, documentación y commits. El README tiene además una versión en inglés.
- Commits atómicos con prefijo (`feat`, `fix`, `docs`, `test`, `ci`…) y el ámbito entre paréntesis: `fix(eco): …`.
- Si se añade un command o un evento, hay que añadirlo también en `src/api.ts`, `src/types.ts` y el núcleo simulado.
- Cada tanda de cambios sube la versión y tiene su sección en `CHANGELOG.md`, aunque no se publique (D27). Ver [building.md](building.md#1-versiones-durante-el-desarrollo).
- Las decisiones nuevas van a [decisions.md](decisions.md); si una cambia, se marca como sustituida y se añade la nueva.
- `CLAUDE.md` tiene el contexto para trabajar con Claude Code.

## Documentación

| Documento | Contenido |
|---|---|
| [decisions.md](decisions.md) | Qué se ha decidido, por qué y qué se descartó |
| [roadmap.md](roadmap.md) | Estado de cada requisito y fase, y pendientes |
| [architecture.md](architecture.md) | Módulos, hilos, contrato interfaz ↔ núcleo y datos en disco |
| [building.md](building.md) | Compilar, workflows de GitHub y publicar versiones |
| [manual-testing.md](manual-testing.md) | Lista de comprobación para probar con audio real |
| [research/01-how-it-works.md](research/01-how-it-works.md) | Cómo funcionan los tomadores de notas, el flujo y los costes |
| [research/02-audio-capture.md](research/02-audio-capture.md) | Captura del sistema y del micro en macOS, Windows y Linux |
| [research/03-existing-solutions.md](research/03-existing-solutions.md) | Meetily, ownscribe y compañía: comparativa |
| [research/04-live-transcription.md](research/04-live-transcription.md) | Niveles de «en vivo» y motores de transcripción |
| [research/05-desktop-app.md](research/05-desktop-app.md) | Tauri, dónde vive el núcleo y el contrato |
| [research/06-podcast-test.md](research/06-podcast-test.md) | Prueba con un podcast: cortes, eco, idioma, separación de voces y notas |
| [research/07-mobile.md](research/07-mobile.md) | App en el móvil: qué haría falta y la alternativa de importar audio |
| [research/08-windows.md](research/08-windows.md) | Qué falta para la versión de Windows |
| [research/09-catalan-and-other-models.md](research/09-catalan-and-other-models.md) | Catalán y selector de modelos de transcripción |
| [research/10-disk-space.md](research/10-disk-space.md) | Cuánto ocupan las reuniones y opciones de limpieza |
| [faq.md](faq.md) | Micro compartido con Teams, auriculares, privacidad, idiomas |
| [references.md](references.md) | Todos los enlaces |
