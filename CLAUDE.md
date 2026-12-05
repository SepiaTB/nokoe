# meeting-notes: contexto para Claude

- **Idioma:** de momento, documentación, commits, textos de la interfaz y comentarios en español. Está decidido pasar todo lo que queda en el repositorio a inglés, con la interfaz en inglés y castellano (D47, D48), de una vez en la fase 0 de la hoja de ruta; hasta entonces no se mezclan idiomas. La conversación, en el idioma de cada uno.
- **Qué es:** app Tauri v2 de barra de menús que transcribe en local el micro y el audio del sistema y genera notas con IA. Ver `README.md` (landing, en español y en inglés); el código, en `docs/arquitectura.md`; comandos, estructura y convenciones, en `docs/desarrollo.md`; compilar y publicar, en `docs/compilar-y-publicar.md`.
- **Antes de proponer cambios de arquitectura**, leer `docs/decisiones.md`. Si una decisión cambia, se marca como sustituida y se añade la nueva; no se borra.

## Decisiones cerradas

- El núcleo es nativo en Rust, sin Python.
- La captura se hace con `cpal` 0.18: micro, y audio del sistema abriendo un stream de entrada sobre el dispositivo de salida (D12). No usar `cidre`: necesita Xcode completo.
- Parakeet v3 int8 vía `transcribe-rs` es el motor por defecto y ya está validado: no proponer pruebas previas.
- Para catalán y otros idiomas se añadirá Whisper con whisper.cpp y Metal (D40), que necesita `cmake` para compilar. La separación de voces sigue en Rust puro.
- `ort` está fijado a `=2.0.0-rc.12` porque `transcribe-rs` 0.3.12 no compila con versiones posteriores (D13).
- La ventana es React + TypeScript (D11).
- Las voces de «Otros» se separan al terminar con los modelos de pyannote en Rust puro (D31). El modelo CAM++ solo da huellas fiables con ventanas de 2 s exactos.
- El eco se cancela con AEC3 de WebRTC (crate `sonora`, Rust puro) usando el audio del sistema como referencia (D25). `mic.wav` se guarda sin procesar.
- ownscribe está descartado como núcleo.

## Arquitectura

- La interfaz y el núcleo se comunican por commands (`src-tauri/src/commands.rs` ↔ `src/api.ts`) y eventos (`events.rs` ↔ `EVENTS`). Los tipos están duplicados en `src/types.ts` y deben coincidir con los de Rust (serde en camelCase).
- El motor de transcripción va detrás del trait `SpeechEngine`.
- Micro y sistema se procesan como canales separados y siempre se guardan dos WAV a disco.
- Los eventos de la sesión pasan por el trait `EventSink`, para poder probarla sin Tauri.

## Cómo comprobar los cambios

- `cd src-tauri && cargo test`: tiene que pasar sin avisos.
- `npm test` (tests de componentes con Vitest), `npx tsc --noEmit` y `npm run build`.
- Si se toca el pipeline de audio o el motor: `cd src-tauri && cargo test --test modelo_real -- --ignored` (necesita los modelos descargados).
- Estrategia de tests: D22. Los tests de componentes usan el núcleo falso de `src/test/core.ts`, no `mockCore.ts`.
- Interfaz: `npm run dev` abre la app con el núcleo simulado (`src/dev/mockCore.ts`). Si se añade un command o un evento, hay que añadirlo también allí.
- Pipeline real sin interfaz: `cargo run --release --example transcribe_wav -- fichero.wav`. Con `say -v "Eddy (Español (España))" -o x.aiff "…"` y `afconvert` se generan audios de prueba.

## Referencias de código

Meetily y Handy (MIT). Para consultarlos, clonarlos en una carpeta temporal, no dentro de este repositorio. Si se copia código, mantener la atribución MIT.

## Versiones

- **Cada tanda de cambios sube la versión, aunque no se publique** (D27): funciones o cambios visibles → 0.X.0; solo correcciones → 0.x.Y.
- En cada tanda: sección nueva en `CHANGELOG.md`, `npm run version:set -- X.Y.Z`, recompilar la app (`CI=true npm run tauri build -- --bundles app`), commit y **avisar al usuario de la versión nueva** para que sepa si tiene abierta la compilación correcta.
- Si el usuario tiene la app abierta, recompilar no la cambia: tiene que salir con «Salir» y volver a abrirla.
- **Funciones en paralelo** (D56): cada una en su rama y worktree, con su PR. La versión y la sección del CHANGELOG se ponen al fusionar en `main`, no en la rama, para que no choquen.

## Documentar sobre la marcha

- Las decisiones nuevas van a `docs/decisiones.md`.
- Los hallazgos de investigación, a `docs/investigacion/`.
- El estado de las fases, a `docs/requisitos-y-hoja-de-ruta.md`.
- Los cambios visibles para el usuario, a la sección de la versión nueva en `CHANGELOG.md`.
- Si cambia la interfaz, regenerar las capturas del README con `node scripts/capturas.mjs` (con `npm run dev` en marcha). Si cambia lo que hace la app, actualizar también `README.en.md`.

**Nunca subir a git** `archivo/` (exportaciones de conversaciones), modelos ni grabaciones.
