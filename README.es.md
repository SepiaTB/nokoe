<p align="center">
  <img src="docs/images/icon.png" width="128" height="128" alt="Icono de Nokoe">
</p>

<h1 align="center">Nokoe</h1>

<p align="center">
  <strong>Reuniones, vídeos y notas de voz, transcritos en tu Mac y con las notas ya escritas.</strong><br>
  Teams, Meet, Zoom, un enlace de YouTube o una nota de voz. Sin bots en la llamada, desde la barra de menús.
</p>

<p align="center">
  <img alt="macOS 14.6 o posterior" src="https://img.shields.io/badge/macOS-14.6%2B-1d1d1f?logo=apple&logoColor=white">
  <img alt="Apple Silicon" src="https://img.shields.io/badge/Apple%20Silicon-arm64-555">
  <img alt="Transcripción en local" src="https://img.shields.io/badge/transcripci%C3%B3n-en%20local-2e8540">
  <a href="https://github.com/SepiaTB/nokoe/releases/latest"><img alt="Última versión publicada" src="https://img.shields.io/github/v/release/SepiaTB/nokoe?label=versi%C3%B3n%20publicada&color=c8432b"></a>
  <img alt="Versión 0.26.0, en main" src="https://img.shields.io/badge/versi%C3%B3n-0.26.0%20(main)-8a4fd8">
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>Español</strong> · <a href="README.ca.md">Català</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/es/meeting-dark.png">
    <img src="docs/images/es/meeting-light.png" width="720" alt="Una transcripción guardada con sus notas: resumen, decisiones y tareas">
  </picture>
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/es/recording-dark.png">
    <img src="docs/images/es/recording-light.png" width="236" alt="Grabación: frases de «Yo» y «Otros» apareciendo mientras se habla">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/es/notes-dark.png">
    <img src="docs/images/es/notes-light.png" width="236" alt="Notas: una nota rápida con su título y viñetas">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/es/settings-dark.png">
    <img src="docs/images/es/settings-light.png" width="236" alt="Ajustes: elegir la IA que genera las notas">
  </picture>
</p>

> [!NOTE]
> Proyecto en sus inicios: la app se usa a diario en el Mac. En Windows compila y funciona, y en Linux es experimental. Se descarga desde [Releases](../../releases/latest) o [nokoe.app](https://nokoe.app). El resto de la documentación está en inglés.

## Qué hace

- 🎙️ **Separa quién habla sin configurar nada.** Graba tu micrófono («Yo») y el audio del ordenador («Otros») por separado, así que funciona con cualquier app de videollamadas, sin bots ni conectores.
- ⚡ **Transcribe mientras se habla.** Ves cada frase en borrador y se fija en cuanto hay una pausa.
- 🔒 **El audio no sale de tu Mac.** La transcripción la hace Parakeet v3 en local, unas 30 veces más rápido que el tiempo real, en 25 idiomas europeos. Para catalán y otros idiomas, descarga un modelo Whisper desde la propia app.
- 📝 **Notas con la IA que prefieras.** Cuando las pides, o solas al terminar cada reunión si lo activas (o en vivo, cada pocos minutos): resumen, decisiones, tareas y preguntas abiertas. Con Claude Code, Codex, Antigravity, Claude por API, un modelo local (Ollama, LM Studio) o Gemini, OpenRouter, Groq u OpenAI.
- 🔁 **Sin auriculares también.** Cancela el eco de los altavoces, como Teams o Meet, para que lo que dicen los demás no aparezca como tuyo.
- 👥 **Quién dijo qué.** Al terminar, separa las voces de los demás («Persona 1», «Persona 2»…) y la IA te sugiere sus nombres por el contexto.
- 💬 **Pregúntale a la reunión.** «¿Qué tareas me tocan?», «¿qué se decidió sobre…?»: la IA responde con la transcripción y las notas, citando el minuto.
- 🤖 **Pregunta a tu propia IA por tus reuniones.** Conecta Claude Desktop, Claude Code, Codex o Gemini CLI en Ajustes → Conecta tu IA: pueden listar, buscar y leer tus transcripciones y notas, solo lectura, incluso con Nokoe cerrada. Lo que leen va a su proveedor.
- 🗒️ **Notas rápidas.** Para capturar solo un momento (una lluvia de ideas, un comentario, alguien explicando cómo escribir un prompt) sin transcribir toda la reunión: pulsa Ctrl+⌥+K, habla y vuelve a pulsarlo. Obtienes una nota con título y unas viñetas, en su propia lista. Durante una grabación, toma solo ese fragmento.
- 🔔 **Se da cuenta de tus reuniones.** Activa Detección de reuniones en Ajustes: cuando Teams (o Zoom, Slack, Webex, FaceTime o el navegador, los que marques) empieza a usar el micrófono, un panel pequeño ofrece grabar, y cuando la llamada termina la grabación se para sola. Solo mira qué app usa el micrófono, nunca graba sin tu clic y no aparece si compartes pantalla. En Mac y Windows (FaceTime solo en Mac).
- 📱 **También en persona.** Graba con el móvil e importa el audio: se transcribe como una reunión más.
- 🔗 **También vídeos y podcasts.** Pega una URL (YouTube, Vimeo, podcasts y cientos de sitios más): la app descarga el audio con yt-dlp, que ella misma descarga y mantiene al día, y lo transcribe. Descargar contenido es responsabilidad tuya, según las condiciones de cada sitio.
- 🗂️ **Todas tus transcripciones a mano.** Historial con búsqueda, plantillas de notas (la IA elige la que encaja, o creas las tuyas), exportación a Markdown, también automática a tu carpeta de Obsidian, subtítulos (.srt o .vtt) para los vídeos, y una carpeta por transcripción con el audio.
- 🌍 **En español, catalán o inglés.** La app usa el idioma del sistema, o el que elijas en Ajustes, y la IA escribe las notas en él.

## Cómo funciona

```mermaid
flowchart LR
  mic["🎙️ Micrófono<br>«Yo»"] --> vad["Silero VAD<br>corta en frases"]
  sys["🔊 Audio del sistema<br>«Otros»"] --> vad
  vad --> asr["Parakeet v3<br>en tu Mac"]
  asr --> tr["Transcripción<br>en vivo"]
  tr --> ia["La IA que elijas<br>solo recibe texto"]
  ia --> notas["Notas<br>resumen · decisiones · tareas"]
```

La app vive en la barra de menús. Ctrl+⌥+R empieza y para la grabación desde cualquier sitio, Ctrl+⌥+K toma una nota rápida y Ctrl+⌥+N muestra u oculta la ventana.

También la pueden manejar Atajos, Raycast o un script, abriendo la app con una acción: `--toggle-recording`, `--start-recording`, `--stop-recording`, `--quick-note` o `--show`. Por ejemplo:

```bash
/Applications/Nokoe.app/Contents/MacOS/nokoe --toggle-recording
```

Si la app está abierta, lo hace sin mostrar la ventana; si no, se abre y lo hace en cuanto carga el modelo. Solo lo puede hacer un programa de tu Mac: no hay ningún enlace que pueda usar una página web. Cuando una de estas acciones empieza una grabación o una nota rápida, una notificación lo avisa, por si no has sido tú.

## Privacidad

- **El audio nunca sale de tu Mac.** Se transcribe en local y se guarda en `~/Library/Application Support/app.nokoe/meetings/`.
- **Importar desde una URL descarga yt-dlp** de sus versiones en GitHub la primera vez, lo comprueba con las sumas y la firma de la versión y solo lo ejecuta con la dirección que escribes. Nada de tu audio se envía a ningún sitio.
- **A la IA solo le llega el texto** de la transcripción, y solo cuando se generan las notas: al pulsar «Generar notas», o tras cada grabación si lo activas. Con un modelo local, no sale nada.
- **Tu propia IA, si la conectas,** lee solo lo que pide y lo envía a su proveedor. Nokoe no abre ningún puerto de red para ello.
- **Las API keys se guardan en el Llavero** de macOS, nunca en ficheros.

## Uso responsable

Nokoe es una herramienta, y cómo se usa depende de quien la usa:

- **Grabar a otras personas.** En muchos sitios hay que avisar a quienes están en una llamada, o pedirles permiso, antes de grabarla. Mira qué se aplica donde estáis y avísales.
- **Servicios de IA.** Las notas las escribe el servicio que conectes, con tu cuenta, sus costes y sus condiciones. Vigila el uso si es de pago.
- **Contenido descargado.** Importar desde una URL está sujeto a las condiciones de cada sitio y a los derechos de autor.

El software se ofrece «tal cual», sin garantía, como dice la [licencia](LICENSE). Los detalles de privacidad están en [PRIVACY.md](PRIVACY.md) (en inglés).

## Instalación

Necesitas un Mac con Apple Silicon y macOS 14.6 o posterior. También hay un instalador para Windows, y paquetes para Linux todavía experimentales.

Descarga el `.dmg` de la última versión desde [Releases](../../releases/latest), ábrelo y arrastra Nokoe a Aplicaciones. La app no está firmada (D76), así que la primera vez macOS dice que no puede comprobar el desarrollador: ve a Ajustes del Sistema → Privacidad y seguridad → «Abrir igualmente». En Windows, SmartScreen avisa igual: «Más información» → «Ejecutar de todas formas».

Para compilarla tú, necesitas Rust, Node.js, las Xcode Command Line Tools y `cmake` (`brew install cmake`):

```bash
npm ci
npm run tauri build -- --bundles app,dmg
open src-tauri/target/release/bundle/dmg/*.dmg
```

Arrastra la app a Aplicaciones. Más detalles, incluida la firma y los permisos, en [Compilar en macOS](docs/building-macos.md).

## Primeros pasos

1. **Abre Nokoe** desde Aplicaciones o Spotlight. Aparece en la barra de menús, no en el Dock.
2. **Sigue la configuración breve** la primera vez: el idioma de la app, los idiomas que se hablan en tus reuniones (descarga el modelo de transcripción que los conoce, unos 670 MB para Parakeet), una prueba de sonido para que macOS pida los permisos del micrófono y del audio del sistema, qué IA escribe las notas, si quieres, y la detección de reuniones. Cada paso se puede saltar y cambiar después en Ajustes.
3. **Pulsa «Empezar a grabar»** o Ctrl+⌥+R.
4. **Para generar notas**, elige una IA en la configuración o después en Ajustes. Después pulsa «Generar notas» en una transcripción, o activa «Generar automáticamente al terminar una grabación».

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/es/setup-dark.png">
    <img src="docs/images/es/setup-light.png" width="480" alt="Configuración inicial: elegir el idioma de la app">
  </picture>
</p>

La app usa el idioma del sistema (español, catalán o inglés; si es otro, inglés). Para cambiarlo, ve a «Idioma de la app» en Ajustes.

## Hoja de ruta

- [x] Captura de micro y sistema, transcripción en vivo y cancelación de eco
- [x] Notas con IA, proveedores intercambiables y vocabulario propio
- [x] Historial con búsqueda, plantillas de notas, preguntar a una reunión y exportar a Markdown
- [x] Separación de voces de «Otros»
- [x] Nombres de las voces sugeridos por la IA, plantilla automática, plantillas propias y exportar a una carpeta
- [x] Nueva estética, con barra lateral
- [x] Importar audio grabado con el móvil
- [x] Importar desde una URL (YouTube, Vimeo, podcasts…) con yt-dlp
- [x] Elegir el modelo de transcripción, con Whisper para catalán (en Mac y Windows)
- [x] Interfaz en español, catalán e inglés
- [x] Notas rápidas, con su propia lista
- [x] Detección de reuniones: ofrece grabar cuando Teams abre el micrófono (en Mac y Windows)
- [x] Repositorio público, la primera versión para Mac, Windows y Linux, y la página [nokoe.app](https://nokoe.app)
- [ ] Actualizaciones desde la app
- [ ] Notas con IA bajo demanda, un asistente para la primera vez e informar de un problema desde la app
- [ ] Conectar tu propia IA (Claude, Codex, Gemini…) a tus reuniones, con MCP
- [ ] Windows probado a fondo, con detección de reuniones

El estado completo está en la [hoja de ruta](docs/roadmap.md), las tareas con su plan en el [backlog](https://github.com/SepiaTB/nokoe/issues?q=is%3Aissue+is%3Aopen+label%3Aready) y lo que ha cambiado, en el [CHANGELOG](CHANGELOG.md).

## Desarrollo

Comandos, estructura del código y tests: [docs/development.md](docs/development.md); toda la documentación, según para quién es: [docs/README.md](docs/README.md). Cómo avisar de un fallo o proponer un cambio: [CONTRIBUTING.md](CONTRIBUTING.md) (en inglés); tareas listas para coger, cada una con su plan, también para agentes de IA: el [backlog](https://github.com/SepiaTB/nokoe/issues?q=is%3Aissue+is%3Aopen+label%3Aready) y [AGENTS.md](AGENTS.md); los problemas de seguridad: [SECURITY.md](SECURITY.md). Dudas de uso (micro compartido con Teams, auriculares, idiomas): [docs/faq.md](docs/faq.md). Las decisiones de diseño, con sus porqués, están en [docs/decisions.md](docs/decisions.md).

Hecho con [Tauri](https://tauri.app) (núcleo en Rust, ventana en React + TypeScript), [`cpal`](https://github.com/RustAudio/cpal) para el audio y [`transcribe-rs`](https://docs.rs/crate/transcribe-rs) para Silero VAD y Parakeet.

## Créditos

- [Meetily](https://github.com/Zackriya-Solutions/meetily) y [Handy](https://github.com/cjpais/Handy) (MIT) sirvieron de referencia para la captura, el VAD y la transcripción. No se ha copiado código de ninguno de los dos.
- Parakeet TDT v3 es de NVIDIA; la conversión a ONNX es de [istupakov](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx).
- [Silero VAD](https://github.com/snakers4/silero-vad).
- Las librerías, modelos y herramientas que usa, con sus licencias: [THIRD_PARTY.md](THIRD_PARTY.md) (en inglés).

## Licencia

[MIT](LICENSE).
