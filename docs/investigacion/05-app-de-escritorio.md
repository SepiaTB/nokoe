# 5. La app de escritorio

> Investigación del 4 de diciembre de 2026.

## Patrón: un núcleo, varias formas de usarlo

La app es una capa fina que dispara acciones y muestra el estado; debajo va el núcleo, que graba, transcribe y genera las notas. Así la CLI y la app pueden convivir usando el mismo motor. La única regla es que **la lógica vive en el núcleo, no en la interfaz**.

### Caso estudiado: lightnovel-crawler (lncrawl)

[lncrawl](https://github.com/lncrawl/lightnovel-crawler) pasó de ser una CLI a tener una "app de escritorio". Lo hace así, según su código:

- El mismo motor en Python, más un servidor **FastAPI**.
- `lncrawl app` arranca ese servidor en segundo plano, en un puerto libre de la máquina, y abre la interfaz web en Chrome/Chromium en **"modo app"** (una ventana sin barra de direcciones). Si no encuentra Chromium, usa el navegador normal (`server/webview.py`).
- La interfaz es una web que vive en otro repositorio (lncrawl-web) y se compila dentro del paquete.
- Lo empaquetan en un único ejecutable con **PyInstaller** (`setup_pyi.py`), y en Windows añaden un instalador con Inno Setup (`installer/installer.iss`).

Es decir: una aplicación web local metida en una ventana. Lo **descartamos** porque no se integra bien con el sistema: no hay icono en la barra de menús, ni atajos globales, ni permisos propios.

## Opciones para la interfaz

| Enfoque | Cómo funciona | A favor | En contra | Ejemplos |
|---|---|---|---|---|
| **Servidor local + ventana web** | El núcleo expone una API HTTP y la interfaz es una web | Reutiliza conocimientos web; todo en Python | Sin integración nativa | lncrawl |
| **Tauri** ✅ | Una capa en Rust con interfaz web, usando el motor web del propio sistema | Ligero; icono en la barra de menús, atajos globales, notificaciones, auto-actualización, binarios externos ("sidecar") | Hay que aprender algo de Rust | Handy, Meetily |
| **Electron** | Como Tauri, pero con Node y su propio Chromium | Todo en JavaScript | Pesado (más de 150 MB, mucha RAM) | VS Code, Slack |
| **SwiftUI nativo** | App de barra de menús en Swift | La mejor integración con macOS | Solo Mac, otro lenguaje | — |

**Por qué Tauri:**

- La interfaz se hace con la tecnología web que ya conocemos.
- Handy tiene justo el tamaño y la forma buscados (atajo global, icono en la barra, ventana de ajustes) y es MIT: sirve de plantilla.
- Permite llevar todo el núcleo a Rust, como han hecho Handy y Meetily.

## Dónde vive el núcleo

| | **A. Rust dentro de Tauri** ✅ | **B. Ayudante en Swift** | **C. Ayudante o servidor en Python** |
|---|---|---|---|
| **Piezas** | `cidre` (taps) + `cpal` (micro) + `silero_rs` (VAD) + `transcribe-rs` (Parakeet). Al implementarlo: `cpal` para las dos fuentes (D12) y el VAD de `transcribe-rs` | SpeechAnalyzer o FluidAudio, que manda eventos JSON a Tauri | `audiotee`/`catap` + Silero + parakeet-mlx, o WhisperLiveKit |
| **En vivo** | Nivel 2,5 | Nivel 3 de serie | Nivel 3 |
| **Un solo binario** | ✅ | ❌ (Rust + Swift) | ❌ (y un Python pesado) |
| **Windows en el futuro** | ✅ | ❌ | Depende |
| **Esfuerzo** | Medio-alto, con Meetily como plantilla MIT | Medio | El prototipo más rápido |
| **Riesgo** | Más Rust (hilos de audio, async) | Dos lenguajes, solo Mac | Empaquetado y consumo de recursos |

Elegimos **A**. B queda como posible "plugin" de motor en el futuro (por ejemplo, para usar Apple SpeechAnalyzer).

## Contrato entre la interfaz y el núcleo

Se define antes de programar, para que la interfaz no dependa del motor que haya debajo.

**Órdenes (interfaz → núcleo):**

- `start_recording` / `stop_recording`
- `transcribe_file(ruta)`
- `summarize(reunión, plantilla)`
- `list_meetings` / `get_meeting(id)`

**Eventos (núcleo → interfaz):**

- `recording_started` / `recording_stopped`
- `audio_level` (micro y sistema)
- `segment` (borrador o final, con canal y marcas de tiempo)
- `progress`
- `notes_updated` / `summary_ready`
- `error`

En Tauri, las órdenes son *commands* (`invoke` desde el frontend) y los eventos se emiten con `emit`. El motor de transcripción va detrás de un trait de Rust para poder cambiarlo (Parakeet, Whisper, Apple SpeechAnalyzer, Voxtral…).

## Permisos, firma y empaquetado

- Los permisos los pide la app. Su `Info.plist` debe declarar el uso del micrófono y del audio del sistema.
- Durante el desarrollo, macOS puede volver a pedir los permisos tras cada recompilación.
- Con un núcleo nativo en Rust no hay que empaquetar Python: es un solo binario. Los modelos (Parakeet v3 int8, unos cientos de MB) se descargan en el primer arranque, como hace Handy.

## Configuración de la IA para las notas

Una pantalla de ajustes con tres tipos de proveedor:

- **Modelo local:** Ollama u otro servidor compatible con OpenAI.
- **API key:** por ejemplo la de Claude, guardada en el Llavero de macOS y no en un fichero.
- **Sesión de Claude:** llamar a Claude Code en modo no interactivo (`claude -p`), que usa la sesión iniciada del usuario.
