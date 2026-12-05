# Registro de decisiones

Cada decisión indica la fecha, qué se decidió, por qué y qué se descartó. Si una decisión cambia, no se borra: se marca como sustituida y se añade la nueva.

## D1 · Captura local a nivel de sistema operativo

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** capturar el micrófono y el audio del sistema en el propio ordenador.
- **Por qué:** funciona con cualquier app (Teams, Meet, Slack, YouTube, Twitch…) sin conectores por plataforma.
- **Descartado:**
  - Bots que se unen a la llamada: acoplados a cada plataforma.
  - Extensión de navegador: solo captura pestañas, no las apps de escritorio.
- **Más detalle:** [investigacion/01-como-funciona.md](investigacion/01-como-funciona.md), [investigacion/02-captura-de-audio.md](investigacion/02-captura-de-audio.md)

## D2 · App de escritorio con Tauri v2 en la barra de menús

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** la app vive en la barra de menús y pide sus propios permisos al sistema.
- **Por qué:** integración nativa (icono, atajos globales, notificaciones), interfaz con tecnología web, y Handy y Meetily demuestran que funciona.
- **Descartado:**
  - Servidor local + ventana web (estilo lncrawl): sin integración nativa.
  - Electron: pesado.
  - SwiftUI: solo Mac y otro lenguaje.
- **Más detalle:** [investigacion/05-app-de-escritorio.md](investigacion/05-app-de-escritorio.md)

## D3 · Núcleo nativo en Rust, sin Python

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** la captura, la segmentación y la transcripción van en Rust, dentro de la propia app Tauri.
- **Por qué:** un solo binario, eventos en tiempo real hacia la interfaz, sin empaquetar Python, y puerta abierta a Windows.
- **Descartado:**
  - **ownscribe** como núcleo: solo transcribe al final y adaptarlo sería reescribirlo.
  - Ayudante en Swift: queda como posible motor intercambiable en el futuro.
  - Ayudante o servidor en Python.
- **Más detalle:** [investigacion/03-soluciones-existentes.md](investigacion/03-soluciones-existentes.md)

## D4 · Parakeet TDT v3 como motor por defecto

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** Parakeet v3 (int8, ONNX) a través de la crate `transcribe-rs`, con Whisper como alternativa (catalán, euskera).
- **Por qué:** muy rápido, 25 idiomas europeos con español incluido, y calidad ya comprobada en el uso diario con Handy. **No hace falta validarlo antes de empezar.**

## D5 · Transcripción por frases con borrador en vivo ("nivel 2,5")

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** Silero VAD corta el audio por frases. La frase en curso se vuelve a transcribir cada ~0,5 s como borrador y se fija al llegar la pausa.
- **Por qué:** el texto aparece mientras se habla y, si algo falla, no se pierde la reunión.
- **Más detalle:** [investigacion/04-transcripcion-en-vivo.md](investigacion/04-transcripcion-en-vivo.md)

## D6 · Canales separados y grabación de seguridad

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** el micro ("Yo") y el sistema ("Otros") se procesan por separado, y siempre se guardan dos WAV a disco.
- **Por qué:** distinguir quién habla sin diarización, no perder audio nunca y poder volver a transcribir.

## D7 · Proveedor de IA intercambiable para las notas

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** las notas se generan con el proveedor que elija el usuario: API de Claude, modelo local (Ollama o compatible con OpenAI) o Claude Code (`claude -p`).
- **Por qué:** cada contexto (personal, trabajo, sin conexión) puede necesitar uno distinto.

## D8 · Contrato entre interfaz y núcleo; motor detrás de un trait

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** la interfaz y el núcleo se comunican por órdenes y eventos definidos (commands y events de Tauri). El motor de transcripción implementa un trait de Rust.
- **Por qué:** poder cambiar el motor (Whisper, Apple SpeechAnalyzer, Voxtral…) sin tocar la interfaz.

## D9 · Meetily como referencia de código

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** usar el código de Meetily (MIT) como guía para la captura, el VAD y la transcripción en Rust.
- **Por qué:** resuelve exactamente nuestro problema con las mismas librerías. Si se copia código, se mantiene la atribución MIT.

## D10 · Plataforma inicial: macOS con Apple Silicon

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** primero macOS; no cerrar la puerta a Windows.

## D11 · Frontend con React + TypeScript (Vite)

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** la ventana se hace con React y TypeScript sobre Vite, la plantilla oficial de Tauri.
- **Criterio acordado:** Svelte solo si es igual de sencillo, va claramente más rápido y tiene documentación y soporte de IA suficientes. Si falla alguna de esas condiciones, React + TS.
- **Por qué React:**
  - **Velocidad:** en Tauri la diferencia es mínima. El bundle se carga desde disco y la memoria la consume sobre todo el WebView del sistema. Una lista de frases que se actualiza un par de veces por segundo va fluida en ambos.
  - **IA y documentación:** React tiene mucho más material. Svelte 5 cambió mucho su sintaxis en 2024 (runes) y las IAs aún mezclan la nueva con la antigua.
  - **Librerías:** el ecosistema de React es mayor. Por ejemplo, BlockNote, el editor de notas que usa Meetily, es de React.
  - Handy y Meetily usan React, así que también podemos reutilizar ideas de su interfaz.
- **Descartado:**
  - Svelte 5 + SvelteKit: más ligero, pero sin una ventaja de rendimiento apreciable en este caso. Llegó a montarse y se deshizo antes del primer commit.
  - Frontends en Rust (Leptos, Yew, Dioxus): ecosistema menos maduro y peor para iterar el diseño.

## Pendientes de decidir

- Nombre definitivo del proyecto. `meeting-notes` es provisional.
- Plantillas de notas por tipo de reunión (daily, 1:1, cliente…). De momento hay una plantilla fija más instrucciones adicionales (D16).
- Si las reuniones deben poder guardarse en una carpeta elegida por el usuario (por ejemplo, dentro de Obsidian).
- Licencia, si el repositorio se hace público (Meetily y Handy son MIT).

---

Las decisiones D12–D18 se tomaron durante el desarrollo autónomo del 4 de diciembre de 2026 (tarde), al implementar las fases 1–4.

## D12 · Captura con `cpal` en lugar de `cidre` (sustituye la elección de librería de D3)

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** usar `cpal` 0.18 para el micro **y** para el audio del sistema. En macOS, `cpal` crea por dentro un Core Audio process tap y un dispositivo agregado privado cuando se abre un stream de entrada sobre el dispositivo de salida.
- **Por qué:**
  - `cidre`, la crate que usa Meetily, necesita Xcode completo para compilar, y solo están instaladas las Command Line Tools.
  - `cpal` resuelve las dos fuentes con la misma API, que además funciona en Windows (WASAPI loopback) y Linux.
- **Consecuencia:** macOS mínimo 14.6 (`bundle.macOS.minimumSystemVersion`).

## D13 · VAD Silero de `transcribe-rs`; `ort` fijado a 2.0.0-rc.12

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** usar `SileroVad` y `SmoothedVad` de `transcribe-rs` (feature `vad-silero`) en lugar de `silero_rs` o `earshot`.
- **Por qué:** comparte el mismo ONNX Runtime que Parakeet. Dos versiones de `ort` en el mismo binario chocarían, porque las dos enlazan la misma librería nativa.
- **Nota:** `transcribe-rs` 0.3.12 no compila con `ort` posteriores a rc.12, así que se fija con `ort = "=2.0.0-rc.12"`. Hay que revisarlo al actualizar `transcribe-rs`.

## D14 · Remuestreo propio

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** remuestrear a 16 kHz con un filtro FIR paso bajo más interpolación lineal escritos a mano (~80 líneas con tests), en lugar de `rubato` 5.
- **Por qué:** la API nueva de `rubato` 5 exige adaptadores de buffers que complican el uso en streaming. Para voz a 16 kHz basta con un filtro sencillo, y los tests comprueban la longitud, la banda de paso y la atenuación del aliasing.

## D15 · Datos en carpetas, en Application Support

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** una carpeta por reunión en `~/Library/Application Support/com.meetingnotes.desktop/meetings/`, con `meeting.json`, `transcript.jsonl`, `notes.md`, `live-notes.md` y los dos WAV a 16 kHz. Sin base de datos.
- **Por qué:** fácil de inspeccionar, copiar o sincronizar, y de usar desde otras herramientas. Los WAV a 16 kHz bastan para volver a transcribir y ocupan un tercio que a 48 kHz.
- **Detalles:** la transcripción se reescribe de forma atómica como mucho cada 2 s. El WAV actualiza su cabecera cada 5 s, así que sigue siendo legible aunque la app se cierre de golpe.

## D16 · Notas: formato fijo, Claude Opus 5.5 por defecto, título automático

- **Fecha:** 4 de diciembre de 2026
- **Decisión:**
  - Las notas siguen una estructura fija en Markdown (título, resumen, decisiones, tareas en tabla, preguntas abiertas y temas), con un campo de instrucciones adicionales.
  - El primer encabezado se usa como título de la reunión si aún tiene el título por defecto.
  - Con la API de Claude, el modelo por defecto es `claude-opus-5-5` con `effort: medium`. Se activa además el reintento automático en otro modelo si Claude se niega (`fallbacks: "default"`, beta `server-side-fallback-2026-07-01`), solo en los modelos que lo admiten. El modelo se puede cambiar en Ajustes.
  - Claude Code se invoca con `/bin/zsh -lc "claude -p --output-format text"`, para que encuentre el binario aunque la app se abra desde el Finder.

## D17 · Núcleo simulado para desarrollar la interfaz

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** `src/dev/mockCore.ts` imita los commands y eventos del núcleo cuando la interfaz se abre en un navegador normal (`npm run dev`). Solo se carga en desarrollo y fuera de Tauri.
- **Por qué:** permite iterar la interfaz sin micro, sin permisos y sin compilar Rust. También permitió revisarla visualmente durante el desarrollo autónomo.

## D18 · Vocabulario para corregir nombres propios

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** ajuste «Vocabulario» con nombres y términos habituales, que se añade a los prompts de notas.
- **Por qué:** Parakeet no admite pistas de vocabulario y falla sobre todo con nombres propios. Que los corrija el LLM al redactar es sencillo y funciona: en la prueba, «usar para que estén local» pasó a «usar Parakeet en local».

## D19 · Repositorio privado en la cuenta personal

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** el código está en GitHub como repositorio **privado** en la cuenta personal del usuario, no en una organización: `SepiaTB/meeting-notes`.
- **Por qué:** es un proyecto personal y todavía experimental. Se puede hacer público más adelante si se decide.
- **Detalles:** `archivo/`, los modelos y las grabaciones siguen fuera de git (`.gitignore`).

## D20 · Eco: buscar la frase del micro dentro del audio del sistema

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** en la primera prueba real (un vídeo por altavoces, sin auriculares), el micro captó el vídeo durante toda la grabación, unos 27 dB por debajo del audio del sistema. Un duplicado no se marcó como eco: la frase del sistema duraba 18 s (40 palabras) y el micro solo captó 10 s (22 palabras). La comparación anterior dividía las palabras en común entre las de la frase más larga y daba 0,43, por debajo del umbral de 0,6.
- **Decisión:** un segmento del micro es eco si sus palabras aparecen, en orden y con pocos cambios, dentro del texto de los segmentos del sistema que se solapan con él (±1,5 s), unidos en orden.
  - Es una distancia de edición por palabras contra el tramo del sistema que mejor encaja, sin tildes, y las palabras parecidas («fresa» y «presa») cuentan como medio acierto.
  - Umbral: 0,6. Con menos de 4 palabras, 0,85, para no confundir un «sí, vale» propio con el eco.
  - Cuando llega un segmento nuevo del sistema, se vuelven a evaluar los del micro de alrededor.
- **Resultado con la grabación de la prueba:** el duplicado da 0,74 (eco) y la frase propia, 0,14.
- **Pendiente (sustituido por D25):** que el micro deje de transcribir el eco directamente, comparando su volumen con el del sistema en cada momento. En la prueba, el eco llegaba 27 dB por debajo y la voz propia, por encima del sistema. Depende del volumen de los altavoces, así que hace falta probarlo con más grabaciones antes de fijar un umbral.
- **Hallazgo:** después de hablar, el VAD dejó de detectar el eco del vídeo aunque seguía llegando igual de fuerte. Se reproduce pasando el VAD sin la app sobre el `mic.wav`. No hay que contar con ello: es comportamiento del VAD, no una protección.

## D21 · Ajustes de notas: interruptor, cuatro proveedores y comprobación sin gastar tokens (amplía D7)

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** en la primera prueba, la pestaña de Ajustes no resultaba intuitiva. «Sin IA» era una opción más del desplegable de proveedores, había que acordarse de pulsar «Guardar» y no había forma de saber si el proveedor funcionaba hasta generar unas notas.
- **Decisión:**
  - Un interruptor «Notas con IA» (`notesEnabled`) separado del proveedor. Apagado, solo se transcribe.
  - Cuatro proveedores en tarjetas: **Claude Code** (por defecto), **Claude por API**, **Modelo local** (Ollama o LM Studio, sin clave) y **Otro servicio** (Gemini, OpenRouter, Groq, OpenAI o cualquier URL, con API key).
  - Los servicios con la API de OpenAI son accesos directos a una URL, no código por proveedor: todos usan el mismo cliente.
  - «Probar conexión» (`check_notes_provider`) no genera nada: lista los modelos del proveedor (`GET /models`) o mira si `claude --version` responde. Se lanza sola al cambiar de proveedor o de campos, y la lista de modelos se ofrece como desplegable.
  - Los ajustes se guardan solos medio segundo después del último cambio. Las API keys siguen guardándose aparte, con su botón, en el Llavero.
- **Migración:** un `settings.json` anterior con `"notesProvider": "none"` pasa a `notesEnabled: false`.

## D22 · Estrategia de tests

- **Fecha:** 4 de diciembre de 2026
- **Criterio:** probar la lógica propia que se puede romper, sin simular servicios externos porque sí.
- **Decisión:**

| Nivel | Qué | Dónde | En CI |
|---|---|---|---|
| Unitarios (Rust) | Remuestreo, WAV, niveles, segmentador, eco, cola de transcripción, reuniones, ajustes, prompts y lectura de respuestas de los proveedores | `cargo test` | Sí |
| Integración (Rust) | Pipeline de grabación completo con audio sintético, motor falso y sin micro | `session.rs` | Sí |
| Componentes (interfaz) | Grabación (borrador → frase final, eco), detalle de reunión (generar, renombrar, borrar) y Ajustes (interruptor, proveedores, modelos, guardado) | `npm test` (Vitest + Testing Library, con un núcleo falso en `src/test/core.ts`) | Sí |
| Modelo real (local) | Voz en español generada con `say` → VAD → Parakeet → palabras esperadas | `cargo test --test modelo_real -- --ignored` | No: necesita los modelos y macOS |
| Manual | Permisos, audio real, eco en llamadas | [pruebas.md](pruebas.md) | — |

- **Descartado:**
  - E2E de la app real: el driver de WebDriver de Tauri no funciona en macOS.
  - Tests contra las APIs reales de los proveedores: cuestan dinero y fallan por motivos ajenos.
  - Simular las respuestas HTTP de los proveedores más allá de lo que ya cubren los tests de lectura de respuestas.
- **Comprobación de que los tests sirven:** al quitar a propósito el filtro del eco o la confirmación de borrado, fallan los tests correspondientes.

## D23 · Workflows de GitHub: tests apagados, compilar y release a mano

- **Fecha:** 4 de diciembre de 2026
- **Decisión:** tres workflows independientes. Compilar no implica publicar, pero publicar sí implica compilar:
  - **Tests:** en cada push y pull request, pero solo si la variable del repositorio `CI_ON_PUSH` vale `true`. De momento está apagado. La interfaz se prueba en Linux y el núcleo en macOS (usa Core Audio, el Llavero y AppKit).
  - **Compilar:** a mano. Pasa los tests y deja el `.dmg` y la `.app` como artefacto de la ejecución.
  - **Release:** a mano, con la versión. Comprueba que coincide en los cinco ficheros y que tiene su sección en `CHANGELOG.md`, compila con el workflow anterior y crea una release **en borrador**. Publicarla, y con ello crear el tag, es una decisión manual después de probar el `.dmg`.
- **Por qué:**
  - Al principio del desarrollo no compensa gastar cuota de Actions en cada push, sobre todo en runners de macOS. Pero los workflows existen y se encienden con una variable, sin commits.
  - El borrador separa «está compilado y pasa los tests» de «lo damos por bueno».
- **Detalles:** `scripts/version.mjs` cambia y comprueba la versión. La firma sigue siendo ad hoc: una app descargada de una release necesita «Abrir igualmente» la primera vez. La guía está en [compilar-y-publicar.md](compilar-y-publicar.md).

## D24 · Release desde el Mac con un script (complementa D23)

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** en la primera prueba del workflow Compilar, GitHub no consiguió un runner de macOS arm64 en 15 minutos y canceló el trabajo del núcleo («The job was not acquired by Runner of type hosted even after multiple attempts», por falta de capacidad). El reintento falló igual. El trabajo de la interfaz, en Linux, pasó en 22 s.
- **Decisión:** de momento, las releases se hacen desde el Mac del desarrollador con `npm run release -- X.Y.Z` (`scripts/release.mjs`). El script hace lo mismo que el workflow Release: comprueba la versión y el repositorio, pasa los tests, compila y sube a GitHub una release en borrador con el `.dmg` y la `.app` comprimida. Publicarla sigue siendo un paso manual después de probarla.
- **Se mantienen los workflows de GitHub** (D23) como alternativa: no necesitan el Mac y están listos si algún día compensa usarlos.
- **Detalles:** `--ensayo` hace todo menos subir y convierte las comprobaciones que fallan en avisos, para probar el proceso con cambios sin commit.

## D25 · Cancelación de eco con AEC3 de WebRTC (`sonora`)

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** en la prueba del podcast, la detección por texto (D20) dejó pasar 8 de 36 segmentos de eco. Uno, porque el micro lo transcribió en inglés. El usuario preguntó cómo lo hacen Teams o Meet: con **cancelación de eco acústico** (AEC). Meet y Discord usan el AEC3 de WebRTC; Teams, uno propio; en Apple, el «Voice Processing» del sistema.
- **Decisión:** el micro pasa por AEC3 antes del VAD y del motor, con el audio del sistema como referencia. Usamos [`sonora`](https://github.com/dignifiedquire/sonora), un port a Rust puro del procesado de audio de WebRTC (licencia BSD-3, sin compilar C++).
  - Tenemos ventaja sobre una app de videollamadas: ya capturamos exactamente lo que sonaba, para todas las apps a la vez.
  - El hilo del sistema envía su audio (16 kHz) al hilo del micro, que lo empareja por posición; los dos cuentan muestras desde el inicio y se alinean con el reloj al empezar con una tolerancia de 20 ms.
  - El medidor «Yo» muestra el micro ya limpio. `mic.wav` se sigue guardando sin procesar, para poder volver a procesarlo.
  - La detección por texto (D20) se mantiene como red de seguridad.
- **Resultados con las grabaciones reales** (`examples/aec_wav`):

| Grabación | Antes | Con AEC3 |
|---|---|---|
| Vídeo por altavoces + una frase propia | eco a −45 dB, transcrito como «Yo» | eco a −88/−93 dB; solo queda la frase propia, intacta (−28,4 → −29,0 dB) |
| Podcast, 12,6 min | 36 segmentos de eco en el micro | 0 segmentos |

  - Coste: 12,6 minutos en 2,6 s (unas 300 veces más rápido que el tiempo real).
- **Descartado:**
  - Voice Processing de Apple: obliga a dejar `cpal` para el micro, y su referencia es lo que reproduce la propia app, no las demás.
  - `webrtc-audio-processing`: necesita meson y ninja para compilar el C++.
  - SpeexDSP: un cancelador más antiguo y menos eficaz.
- **Prueba en vivo (0.2.0, podcast de 10 min por altavoces):** el micro solo tuvo 2 frases, las dos del usuario, y ningún eco (en la prueba anterior, 36). Una de ellas, de 7 s, la dijo por encima del podcast y se transcribió bien como «Yo». En el sistema, 61 frases y ninguna cortada a la fuerza a los 20 s.
- **Pendiente:** más rato hablando por encima del audio y con volúmenes altos.

## D26 · Corte inteligente de frases (amplía D5)

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** en el podcast, 30 de 54 frases del sistema llegaban al máximo de 20 s y se cortaban a la fuerza, partiendo palabras. En una conversación fluida casi no hay pausas de 600 ms, que es lo que espera el VAD para cerrar una frase.
- **Decisión:**
  - A partir de 10 s, una pausa corta (210 ms) marca un posible corte. Solo se corta ahí si después se sigue hablando al menos 2 s. Si la frase termina antes, se queda entera.
  - Si la frase llega a 20 s, se corta en la última pausa marcada o, si no la hay, en la trama más silenciosa de los últimos 3 s. Lo que viene después empieza la frase siguiente, sin perder audio.
  - Al parar la grabación, solo se recorta el silencio real del final; antes se quitaban siempre 450 ms, aunque fueran voz.
- **Por qué esperar 2 s:** cortar en la pausa en cuanto aparece dejaba trozos finales de medio segundo, que Parakeet transcribe vacíos por falta de contexto. Pasó en el vídeo de la primera prueba con «Claro, hay que ranquear».
- **Resultados con el podcast** (sin la app, `examples/transcribe_wav`):

| | Antes | Corte inmediato | Corte aplazado (elegido) |
|---|---|---|---|
| Frases | 54 | 76 | 71 |
| Cortadas a la fuerza a los 20 s | 30 | 1 | 2 |
| Trozos de menos de 1,5 s | 4 | 6 | 4 (todos legítimos) |
| Palabras | 2.156 | 2.219 | 2.196 |

- **Límite conocido:** Parakeet es sensible a dónde empieza y acaba cada trozo. El mismo tramo, recortado 50 ms antes o después, a veces pierde una cláusula entera: pasó en 3 de 12 variantes de un tramo del vídeo, y añadir silencio delante no lo arregla. Cortar en pausas evita las palabras partidas, pero no elimina esta variabilidad del modelo.

## D27 · Cada tanda de cambios sube la versión (cambia D23 y D24)

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** la app mostraba v0.1.0 en todas las compilaciones de desarrollo, así que el usuario no podía saber si tenía abierta la última o una anterior.
- **Decisión:** cada tanda de cambios sube la versión y añade su sección al CHANGELOG, aunque no se publique como release:
  - funciones nuevas o cambios visibles → sube la segunda cifra (0.2.0 → 0.3.0);
  - solo correcciones → sube la tercera (0.3.0 → 0.3.1).
- **Además:** se recompila la app y se avisa al usuario de la versión nueva.
- **Cambia el proceso de release (D23, D24):** ya no se pasa de «Sin publicar» a una versión al publicar. Publicar es subir a GitHub una versión que ya existe. `npm run release` y el workflow siguen comprobando que la versión coincide en todos los ficheros y tiene su sección en el CHANGELOG. `version:set` actualiza también el badge de versión de los dos README.
- La primera versión con esta regla es la **0.2.0** (cancelación de eco y corte inteligente).

## D28 · Participantes por reunión y nombre del usuario para las notas

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** sin diarización, la IA de las notas solo ve «Yo» y «Otros». El usuario propuso indicarle cómo se llaman quienes participan.
- **Decisión:**
  - Cada reunión guarda sus **participantes** en `meeting.json`. Se añaden como etiquetas durante la grabación (así las notas automáticas al parar ya los usan) o después, en el detalle de la reunión (y se regeneran las notas).
  - En Ajustes, **«Tu nombre»** sustituye a «Yo» en las notas.
  - El prompt indica quién es quién y pide usar los nombres solo cuando el contexto deje claro quién habla (se presentan, alguien les nombra, hablan de su parte), sin atribuir nada por suposición. Lo mismo en las notas en vivo, que leen los participantes en cada actualización.
  - De paso, el prompt pide corregir los errores evidentes de transcripción sin comentar cómo los escribía. En el podcast, las notas decían «la transcripción lo escribe…».
- **Siguiente paso:** la diarización de «Otros» (`pyannote-rs`) daría «Persona 1, 2…» por frase, y esta lista de participantes serviría para ponerles nombre.

## D29 · Borradores más espaciados en frases largas

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** cada borrador vuelve a transcribir la frase entera desde el principio, así que su coste crece con la longitud de la frase. Midiendo con el segundo podcast (10 min, `transcribe_wav --borradores`), los borradores retranscribían unas 10 veces la duración de la grabación: 196 s de motor frente a 18 s de las frases finales. Solo el canal del sistema tenía el motor ocupado el 35 % del tiempo.
- **Decisión:** borrador cada 0,7 s durante los primeros 5 s de una frase y cada 1,5 s a partir de ahí. El borrador sigue mostrando la frase entera.
- **Resultado:** el motor pasa del 35 % al 20 % del tiempo de grabación (un 42 % menos de trabajo), con las mismas frases finales.
- **Confirmado en vivo:** con la 0.3.0, un podcast de 19 min tuvo el motor ocupado el 38 % del tiempo (434 s de cálculo, 1.548 borradores), en línea con la estimación sin la app.
- **Descartado:** transcribir solo los últimos segundos en cada borrador. Ahorra parecido en frases de 10 s y obliga a mostrar el borrador recortado («…y entonces…»).

## D30 · Descartar frases fantasma en inglés en reuniones en español

- **Fecha:** 4 de diciembre de 2026
- **Contexto:** en las tres pruebas con podcasts, Parakeet devolvió muletillas en inglés en fragmentos muy cortos con risas, ruido o la música de entrada: «Yeah.», «Hey.», «I then», «Pop in the aid.». En D26 se descartó un filtro de muletillas porque borraría respuestas reales en reuniones en inglés.
- **Decisión:** se descarta un fragmento solo si se cumplen las tres condiciones:
  - dura menos de 1,5 s y tiene 4 palabras o menos;
  - es claramente inglés: contiene palabras como «the», «in» o «yeah», ninguna española, y no lleva tildes, eñes ni signos de apertura;
  - el resto de la reunión está claramente en español: al menos 10 palabras funcionales españolas y más del triple que inglesas.
  - Se comprueba al llegar cada frase y otra vez al terminar, con toda la reunión. Así cae también un fantasma del principio, cuando todavía no se sabía el idioma.
  - «Okay» no cuenta como inglés: se usa mucho hablando en español.
- **Resultado con las cuatro grabaciones:** descarta «Pop in the aid.», «Hey.», «I then», tres «Yeah.», «This gap.» y «But you said that.», y conserva todas las frases cortas en español («Tonto.», «Siempre», «Eh.», «Si no.»). En una reunión en inglés no descarta nada.

## D31 · Separación de voces en Rust puro con los modelos de pyannote

- **Fecha:** 4 de diciembre de 2026 (noche). El usuario eligió Rust puro frente a instalar `cmake` para usar `pyannote-rs`.
- **Decisión:** separar las voces del canal del sistema al terminar la reunión, con los mismos modelos que `pyannote-rs` (MIT) y el ONNX Runtime que ya usamos. No hacen falta herramientas nuevas.
  - **Segmentación** (`segmentation-3.0.onnx`, 5,7 MB) en ventanas de 10 s: voz o silencio y cuál de hasta tres personas locales habla en cada trama. Se cortan turnos donde cambia la persona o hay silencio.
  - **Huella de voz** (`wespeaker_en_voxceleb_CAM++.onnx`, 27,9 MB) de cada turno de al menos 2 s, a partir del fbank de Kaldi. El fbank está reescrito en Rust (`diarization/fbank.rs`) y comprobado contra el código de `kaldi-native-fbank`; ese crate es justo el que necesitaba `cmake`.
  - **Agrupamiento** jerárquico por similitud coseno (enlace medio, umbral 0,5) en lugar del voraz de `pyannote-rs`. Las personas con menos de 4 s de voz se unen a la más parecida. Si hay participantes, su número sirve de tope.
  - Cada frase de la transcripción recibe la persona que más habla durante ella.
- **Hallazgo importante:** el modelo CAM++ exportado a ONNX solo da huellas fiables con ciertas longitudes exactas de entrada. Con 2, 4 o 6 s las voces distintas salen a ~0,1 de similitud; con 2,5, 3 o 7 s todas salen a ~0,9, es decir, iguales. Probablemente se debe a cómo se exportó su agrupamiento interno en bloques de 100 tramas. Por eso cada turno se trocea en ventanas de exactamente 2 s y se promedian las huellas.
- **Resultados** (`examples/diarize_wav`):
  - Conversación sintética con tres voces de `say` (Eddy, Mónica y Grandpa): con umbral 0,6, el 100 % de los turnos bien. Con 0,5 se juntan Eddy y Grandpa, dos voces sintéticas parecidas (similitud 0,5–0,65); entre personas reales, la similitud medida es de ~0,3.
  - Los tres podcasts: 2 personas principales, presentador e invitado. El anuncio del libro, grabado aparte, queda con el presentador, y sus preguntas y comentarios caen en la persona correcta.
  - Coste: unos 7 s por cada 12 minutos de audio.
- **Límites:**
  - Una frase con dos personas se atribuye entera a la que más habla.
  - El mismo locutor con acústica muy distinta (otro micro, otra sala) puede salir como dos personas.
- **Integración en la app (misma noche):**
  - Los dos modelos (35 MB) se descargan con los de transcripción, pero son opcionales: si faltan, se graba igual. En Ajustes → Transcripción hay un botón para descargarlos y un interruptor para desactivar la separación.
  - Al parar una grabación se separan las voces antes de generar las notas automáticas, que así ya reciben «Persona 1», «Persona 2»…
  - En el detalle de cada reunión, la sección «Voces» permite poner nombre a cada persona (con la lista de participantes como sugerencia) y volver a separar. En las reuniones anteriores aparece un botón para separar sus voces.
  - La transcripción muestra el nombre o «Persona N», con un color por persona. El prompt de notas explica que las voces se han separado automáticamente.

## D32 · Plantillas de notas por tipo de reunión

- **Fecha:** 5 de diciembre de 2026 (de madrugada). Venía de pendientes y de los apuntes del usuario («skills, instrucciones, plantillas… para tomar notas, hacer resumen, FAQs»).
- **Decisión:** seis plantillas incluidas en la app (`notes/templates.rs`). Cada una es solo la estructura que se pide a la IA; las reglas comunes (cómo leer la transcripción, quién es quién, el vocabulario, no inventar) son las mismas para todas.

| Plantilla | Para |
|---|---|
| Reunión (por defecto) | Resumen, decisiones, tareas, preguntas abiertas y temas |
| Daily o seguimiento | Por persona: hecho, siguiente y bloqueos; acuerdos y tareas |
| 1:1 | Temas, feedback, acuerdos y tareas, y temas para la próxima |
| Entrevista | Puntos clave, preguntas y respuestas, señales y siguientes pasos |
| Charla, clase o podcast | Ideas clave, datos destacados, temas y para profundizar |
| Preguntas frecuentes | Cada pregunta con su respuesta, y las que quedaron sin responder |

- Todas empiezan con un título `# …`, que se sigue usando como título de la reunión.
- **Dónde se elige:** la plantilla por defecto, en Ajustes → Personalizar. Cada reunión puede usar otra desde el selector junto a «Generar notas»; volver a la de por defecto la quita de `meeting.json`.
- **Para decidir más adelante:** plantillas propias escritas por el usuario.

## D33 · Preguntar a una reunión

- **Fecha:** 5 de diciembre de 2026 (de madrugada). Venía de los apuntes del usuario: evitar copiar la transcripción y las notas a otro chat para preguntar sobre ellas.
- **Decisión:** una pestaña «Preguntar» en el detalle de cada reunión, con la misma IA de las notas.
  - La IA recibe la transcripción (con las voces separadas y sus nombres), las notas si las hay, los participantes y la conversación previa. Las instrucciones: responder solo con lo que aparece y decirlo si no está, indicar el minuto `[mm:ss]` y tener en cuenta que la transcripción puede tener errores.
  - Respuestas breves, porque se leen en un panel estrecho: al grano, sin encabezados y, en preguntas amplias, una línea por persona o por tema (0.6.2, después de que una respuesta ocupara 62 líneas).
  - La conversación se guarda en `preguntas.json` dentro de la carpeta de la reunión, para retomarla, y se puede borrar.
  - Sin IA configurada, la pestaña lleva a Ajustes.
- **Por qué dentro de la app:** con el proveedor de notas ya resuelto, era casi gratis. La alternativa, abrir Claude Code en la carpeta de la reunión, sigue siendo una idea para quien quiera más (que lea ficheros, cruce reuniones…).
- **De paso:** participantes y voces pasan a una sección plegable, «Personas», con un resumen en una línea («2 participantes · 2 voces (1 sin nombre)»), para dejar sitio a las notas.

## D34 · Ver y liberar espacio a mano

- **Fecha:** 5 de diciembre de 2026 (de madrugada). Análisis en [investigacion/10-espacio-en-disco.md](investigacion/10-espacio-en-disco.md): unos 220 MB por hora, casi todo audio.
- **Decisión:** de momento, solo a mano y sin perder nada definitivamente.
  - Ajustes → Datos muestra cuántas reuniones hay, cuánto ocupan y qué parte es audio, y cuánto ocupan los modelos.
  - Un botón manda a la Papelera el audio de las reuniones de más de 7, 30 o 90 días, tras confirmar. Las transcripciones y las notas se conservan.
  - En cada reunión, junto a la duración, aparece el tamaño del audio con un enlace para borrarlo, también con confirmación. No se puede borrar el de la reunión que se está grabando.
  - Sin audio no se pueden volver a separar las voces; la app lo dice si se intenta.
- **Para decidir:** borrado automático del audio pasados N días o compresión a FLAC (ver el análisis).
- **Revisado el 5 de diciembre de 2026:** se queda a mano. Se vuelve a mirar cuando haya un par de meses de uso.

## D35 · Nombres de las voces sugeridos por la IA

- **Fecha:** 5 de diciembre de 2026. Viene de una prueba: la IA de las notas dedujo por el contexto el nombre de la mayoría de las voces, pero solo quedaban en el texto de las notas.
- **Decisión:** al generar las notas, la IA devuelve también, aparte, el nombre que deduce para cada «Persona N», solo cuando el contexto lo deja claro.
  - En «Personas» aparece como sugerencia junto a cada voz. Un clic la guarda, y hay un botón para aceptarlas todas.
  - No se guarda ningún nombre que el usuario no haya visto.
- **Descartado:** guardarlos directamente. Un error de la IA se arrastraría a las notas regeneradas y a «Preguntar».

## D36 · Plantilla «Automática» por defecto

- **Fecha:** 5 de diciembre de 2026. En una prueba, con la plantilla de reunión, la IA improvisó un apartado por persona.
- **Decisión:** nueva opción de plantilla, «Automática», que pasa a ser la de por defecto.
  - La IA recibe las estructuras de todas las plantillas, también las propias (D37), y usa la que encaja con la reunión.
  - La reunión guarda qué plantilla se usó. Se puede cambiar y regenerar, como ahora.
- **Descartado:**
  - Sugerir «Regenerar como Daily» según el título: un paso más y una llamada extra.
  - Recordar la plantilla de cada reunión recurrente: necesita saber qué reunión es, es decir, el calendario.
  - Elegirla siempre a mano.

## D37 · Plantillas propias en Ajustes

- **Fecha:** 5 de diciembre de 2026.
- **Decisión:** en Ajustes se duplica una plantilla y se edita su nombre y su estructura en un campo de texto. Las propias aparecen junto a las seis de serie, en cada reunión y en «Automática».
- **Descartado:** ficheros Markdown en una carpeta de la app. Van bien para versionarlas, pero se ven menos.

## D38 · Exportar automáticamente a una carpeta

- **Fecha:** 5 de diciembre de 2026.
- **Decisión:** en Ajustes se puede elegir una carpeta, por ejemplo una bóveda de Obsidian. Si hay carpeta, el Markdown de la reunión se escribe al generar las notas y se actualiza al regenerarlas o al cambiar el nombre de una voz. El botón «Exportar» de cada reunión se queda.

## D39 · Importar audio grabado con el móvil

- **Fecha:** 5 de diciembre de 2026. Análisis en [investigacion/07-movil.md](investigacion/07-movil.md).
- **Decisión:** «Importar audio» en la app del Mac. Decodifica m4a, mp3 o wav con `symphonia` (Rust puro) y crea una reunión normal, con transcripción, voces separadas y notas. Para las reuniones en persona se graba con la app de notas de voz del móvil.
  - Comparte la transcripción sin grabación con «Volver a transcribir» (D40).
- **Descartado por ahora:** una app móvil nativa. Es un proyecto aparte: Xcode completo o Android Studio, comprobar el motor en el móvil y distribuirla.
- **Hecho en la 0.9.0.** El audio importado se guarda como `system.wav` (canal «Otros»), así que se separan las voces de todos, también la del usuario, que puede ponerse nombre. La fecha de la reunión es la del fichero. Opus (algunas grabadoras de Android) queda fuera: `symphonia` no lo decodifica.

## D40 · Elegir el modelo de transcripción, con Whisper para catalán

- **Fecha:** 5 de diciembre de 2026. Análisis en [investigacion/09-catalan-y-otros-modelos.md](investigacion/09-catalan-y-otros-modelos.md). El usuario tiene de vez en cuando reuniones en catalán, y Parakeet no lo sabe.
- **Decisión:**
  - **Sección de modelos, como en Handy.** Indicas los idiomas que usas y la app te propone modelos según el idioma, la velocidad, la calidad y el tamaño. Se descargan desde la app.
  - **Parakeet sigue por defecto.** Whisper se añade para catalán y otros idiomas, y con él se puede indicar el idioma.
  - **Cambiar de modelo** antes de una reunión y **«Volver a transcribir con…»** una reunión ya grabada, a partir de su audio. Así sirve aunque se olvide cambiarlo antes.
  - **En vivo también con Whisper**, aunque los borradores vayan más espaciados.
  - **Whisper con whisper.cpp** (la opción `whisper-cpp` de `transcribe-rs`, con Metal), como Handy.
- **Por qué whisper.cpp:** usa la GPU del Mac. Es lo más rápido, lo que permite transcribir en vivo, y Handy ya lo usa.
- **Cambia:** compilar pasa a necesitar `cmake` (`brew install cmake`; los runners de GitHub ya lo traen). La separación de voces sigue en Rust puro (D31).
- **Comprobado:** whisper.cpp con Metal compila con las Command Line Tools y `cmake`, sin Xcode completo.
- **Hecho en la 0.10.0.**
  - Sección Modelos con tus idiomas, notas por idioma, velocidad y tamaño, como Handy. Catálogo: Parakeet v3 y Whisper Large v3 Turbo (recomendado), Small y Large v3, en `ggml` de whisper.cpp.
  - Cambiar de modelo recarga el motor (no durante una grabación). Con Whisper se puede fijar el idioma.
  - «Volver a transcribir con…» en cada reunión: quita el eco del micro como en vivo, guarda la transcripción anterior y vuelve a separar las voces.
  - Whisper, de momento, solo en macOS: en Windows necesitaría además LLVM.
  - Se quitan las alucinaciones típicas de Whisper con silencio («Subtítulos realizados por la comunidad de Amara.org») y las etiquetas de sonido.
- **Descartado:**
  - Whisper en ONNX escrito por nosotros: sin `cmake`, pero por CPU, más lento y con la decodificación por hacer.
  - `whisperfile`: un ejecutable aparte, con más descargas y menos control.

## D41 · Windows: compilar en un PC con guía y script

- **Fecha:** 5 de diciembre de 2026. Análisis en [investigacion/08-windows.md](investigacion/08-windows.md).
- **Decisión:** una guía para compilar en Windows y un script que lo haga. Lo compila y lo prueba alguien con Windows, siguiendo [pruebas.md](pruebas.md).
  - De momento no se añade al workflow Compilar ni se firma el instalador: SmartScreen avisará la primera vez.

## D42 · Primera release: la 0.6.2, para probar

- **Fecha:** 5 de diciembre de 2026.
- **Decisión:** publicar ya la 0.6.2 como versión de prueba, sin firma de Apple. Se sube en borrador con el script (D24); el usuario prueba el `.dmg` y después se publica como prerelease.

## D43 · Licencia MIT

- **Fecha:** 5 de diciembre de 2026.
- **Decisión:** licencia MIT a nombre de SepiaTB, la misma que Handy y Meetily. El fichero `LICENSE` se añade ya, aunque el repositorio sigue siendo privado.

## D44 · Audio por aplicación: por ahora no

- **Fecha:** 5 de diciembre de 2026. Análisis en [investigacion/12-audio-por-aplicacion.md](investigacion/12-audio-por-aplicacion.md).
- **Decisión:** se sigue grabando todo el audio del sistema. Incluir o excluir aplicaciones es posible (el tap de Core Audio que crea `cpal` admite una lista de procesos), pero queda para más adelante.
- **Por qué:** esfuerzo medio, una copia de `cpal` que mantener y un segundo tap para no romper la cancelación de eco, para un caso que de momento no molesta.

## D45 · Repositorio público, actualizaciones y página de descarga: más adelante

- **Fecha:** 5 de diciembre de 2026. Análisis en [investigacion/13-actualizaciones-y-descargas.md](investigacion/13-actualizaciones-y-descargas.md).
- **Decisión:** el objetivo es que este repositorio sea público y de código abierto (MIT, D43), con actualizaciones desde la app (plugin `updater` de Tauri sobre las releases de GitHub) y una página de descarga en GitHub Pages. Pero no todavía: cuando la app esté más avanzada, más probada y revisada en seguridad.
  - Mientras tanto, el repositorio sigue privado y la página de descarga se desarrolla en local, sin publicar.
- **Descartado:** un repositorio público solo para las descargas. Se irá directamente a hacer público el código.
- **Hecho:** la página está en `landing/` (HTML y CSS estáticos con Vite; `npm run landing`). Usa las capturas del README y, cuando GitHub responde, enlaza directamente al `.dmg` de la última release.

## D46 · Rediseño con barra lateral, tomando como referencia Handy

- **Fecha:** 5 de diciembre de 2026. Análisis en [investigacion/14-estetica.md](investigacion/14-estetica.md).
- **Decisión:**
  - Ventana algo más ancha (unos 760 × 600) con barra lateral: Grabación, Reuniones, Modelos, Ajustes y Acerca de. Con la ventana estrecha, la barra se queda en iconos.
  - Ajustes en filas con ⓘ, agrupados en tarjetas con títulos en mayúsculas.
  - Detalle de la reunión con un botón principal y el resto de acciones como iconos.
  - Un acento propio y una barra inferior con el modelo activo y la versión.
  - Va después de la 0.7.0, y empieza por una maqueta navegable con el núcleo simulado para ajustarla antes de pasarla a la app.
- **Descartado:** mantener la ventana estrecha con pestañas y solo pulir el estilo.
- **Hecho en la 0.8.0.** Sin maqueta aparte: la propia ventana con el núcleo simulado (`npm run dev`) hizo de maqueta. La sección «Modelos» llegará con D40.

## D47 · Código, documentación y commits en inglés

- **Fecha:** 5 de diciembre de 2026. Para abrir el repositorio (D45).
- **Decisión:** código y comentarios, documentación, CLAUDE.md, mensajes de commit, CHANGELOG y notas de release, en inglés. `README.md` en inglés, con `README.es.md` (y otros idiomas si se quiere). El historial de git no se reescribe.
  - Cada uno puede hablar con su asistente en el idioma que quiera; lo que queda en el repositorio va en inglés.
  - Se hace de una vez, en la fase 0 de la hoja de ruta, para no mezclar idiomas. Hasta entonces, lo nuevo sigue en castellano.
- **Sustituye** a la regla de idioma de CLAUDE.md («todo en español») cuando termine la fase 0.

## D48 · Interfaz en inglés y castellano

- **Fecha:** 5 de diciembre de 2026.
- **Decisión:** los textos de la interfaz pasan a ficheros de traducción. Inglés y castellano; usa el idioma del sistema y se cambia en Ajustes, como en Handy. Añadir un idioma es añadir un fichero.
  - Al traducir se generalizan los textos de «Reuniones», porque habrá notas rápidas y vídeos (por ejemplo, «Transcripciones»). El código y la carpeta de datos no cambian hasta el nombre nuevo (D49).

## D49 · El nombre nuevo, cuando la app esté madura

- **Fecha:** 5 de diciembre de 2026.
- **Decisión:** se sigue con meeting-notes, que se queda corto. El nombre se piensa cuando se vea para qué se usa la app, y se cambia antes de hacer público el repositorio. Renombrar cambia el identificador y la carpeta de datos: habrá que migrarla.

## D50 · Notas rápidas

- **Fecha:** 5 de diciembre de 2026. Para capturar un momento concreto (una lluvia de ideas, un feedback, una explicación) sin grabar toda la reunión.
- **Decisión:** un botón y un atajo graban micro y sistema hasta que se paran, y lo convierten en una nota: transcripción y, si se quiere, viñetas con IA. Las notas van en una lista propia, como Notas de Apple, para copiarlas o consultarlas.
  - Si ya hay una grabación en marcha, la nota toma ese fragmento de su transcripción.

## D51 · Conectores de IA

- **Fecha:** 5 de diciembre de 2026. La interfaz de proveedores no es la mejor, y se quieren más.
- **Decisión:** los proveedores de notas pasan a ser conectores declarativos. Cada uno dice de qué tipo es (línea de comandos o API), qué necesita (clave, URL, modelo, nivel de razonamiento) y qué modelos ofrece, y la interfaz se monta a partir de eso. Añadir uno no toca los demás.
  - Primeros conectores nuevos: **Codex CLI** y **Antigravity (agy)**, junto a los que ya hay.
  - Cada conector deja elegir modelo y razonamiento, con un valor por defecto que vaya bien. Para Claude Code: **Sonnet con razonamiento bajo**, más rápido; para una reunión importante se regenera con otro modelo.

## D52 · Transcribir desde una URL (YouTube y otras webs)

- **Fecha:** 5 de diciembre de 2026. Para usar la herramienta también con vídeos: transcribir, resumir, tomar notas y preguntar.
- **Decisión:** «Importar» acepta también una URL. La app baja el audio con **yt-dlp**, que descarga la primera vez como los modelos (el ejecutable oficial, sin Python) y mantiene al día. Sirve para YouTube, Vimeo, podcasts y cientos de webs. Después sigue como «Importar audio» (D39).
  - Bajar contenido es responsabilidad de quien lo usa, según las condiciones de cada web.

## D53 · Flujos de trabajo como skills de Claude Code

- **Fecha:** 5 de diciembre de 2026. Para que versión, changelog, compilación, tests, release y documentación se hagan siempre igual, desde cualquier ordenador y sin contexto previo.
- **Decisión:** una skill por flujo en `.claude/skills/`, que explica los pasos y llama a los scripts que ya hay (`version.mjs`, `release.mjs`, `capturas.mjs`…).

## D54 · Compilar: un índice y una guía por sistema

- **Fecha:** 5 de diciembre de 2026.
- **Decisión:** `compilar-y-publicar.md` pasa a ser un índice que enlaza a una guía por sistema (Mac, Windows y, más adelante, Linux) y a la de publicar.

## D55 · Linux, más adelante

- **Fecha:** 5 de diciembre de 2026.
- **Decisión:** de momento, Mac y Windows. Tauri compila en Linux, pero no está comprobado que `cpal` capture el audio del sistema (PipeWire o PulseAudio).

## D56 · Trabajo en paralelo: rama y PR por función

- **Fecha:** 5 de diciembre de 2026. Para ir más rápido con las funciones que no dependen unas de otras.
- **Decisión:** cada función va en su rama y su worktree (una sesión de Claude por pista), con su PR en GitHub. La versión se sube al fusionar, así `main` siempre compila y se ve qué entra en cada versión. Las dependencias entre funciones están en la hoja de ruta.
