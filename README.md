# meeting-notes

> Nombre provisional.

App de escritorio que transcribe **en local** cualquier reunión o audio del ordenador (Teams, Google Meet, Slack, YouTube, Twitch…) y genera notas con IA. Sin bots que se unan a la llamada y sin conectores por plataforma.

**Estado:** fase 0 (esqueleto). La app arranca en la barra de menús con una ventana de Grabación y otra de Ajustes, todavía sin funcionalidad.

## La idea

- Captura dos fuentes: tu micrófono ("Yo") y el audio del sistema ("Otros").
- Transcribe en local con **Parakeet v3**, frase a frase, mientras se habla.
- Genera notas con el proveedor que elijas: API de Claude, un modelo local (Ollama) o tu sesión de Claude Code (`claude -p`).
- Vive en la barra de menús, pide sus propios permisos a macOS y guarda todo en local.

## Stack previsto

- **App:** Tauri v2, con núcleo en Rust y ventana en React + TypeScript (Vite)
- **Captura:** `cidre` (Core Audio taps) para el sistema, `cpal` para el micro
- **Segmentación:** `silero_rs` (Silero VAD)
- **Transcripción:** `transcribe-rs` (Parakeet TDT v3 en ONNX; Whisper como alternativa)
- **Plataforma inicial:** macOS con Apple Silicon

## Desarrollo

Requisitos: Rust (stable), Node.js y Xcode Command Line Tools.

```bash
npm install
npm run tauri dev
```

- La app aparece como icono en la barra de menús, no en el Dock.
- **Clic izquierdo** en el icono o **Ctrl+⌥+N**: muestra u oculta la ventana.
- **Clic derecho** en el icono: menú con «Abrir» y «Salir».
- Cerrar la ventana solo la oculta. Para salir de verdad, usa «Salir» en el menú del icono.

Estructura:

- `src-tauri/`: núcleo en Rust (barra de menús, atajos y, más adelante, captura y transcripción).
- `src/`: ventana en React (`components/` para las vistas y `types.ts` para los tipos compartidos con el núcleo).

## Documentación

| Documento | Contenido |
|---|---|
| [docs/decisiones.md](docs/decisiones.md) | Qué se ha decidido, por qué y qué se descartó |
| [docs/requisitos-y-hoja-de-ruta.md](docs/requisitos-y-hoja-de-ruta.md) | Requisitos y fases del proyecto |
| [docs/investigacion/01-como-funciona.md](docs/investigacion/01-como-funciona.md) | Cómo funcionan los tomadores de notas, el flujo y los costes |
| [docs/investigacion/02-captura-de-audio.md](docs/investigacion/02-captura-de-audio.md) | Captura del sistema y del micro en macOS, Windows y Linux |
| [docs/investigacion/03-soluciones-existentes.md](docs/investigacion/03-soluciones-existentes.md) | Meetily, ownscribe y compañía: comparativa |
| [docs/investigacion/04-transcripcion-en-vivo.md](docs/investigacion/04-transcripcion-en-vivo.md) | Niveles de "en vivo" y motores de transcripción |
| [docs/investigacion/05-app-de-escritorio.md](docs/investigacion/05-app-de-escritorio.md) | Tauri, dónde vive el núcleo y el contrato interfaz ↔ núcleo |
| [docs/referencias.md](docs/referencias.md) | Todos los enlaces |
