# Requisitos y hoja de ruta

## Requisitos funcionales

| # | Requisito | Estado |
|---|---|---|
| 1 | **Captura:** micro y audio del sistema por separado (Yo / Otros). La app pide sus propios permisos a macOS | ✅ Implementado · ⏳ falta probar con permisos reales |
| 2 | **Grabación de seguridad:** los dos WAV a disco durante toda la reunión | ✅ |
| 3 | **Troceo por frases:** Silero VAD, con corte inteligente en frases largas (D26) | ✅ Probado con un podcast de 12 min |
| 4 | **Transcripción local:** Parakeet v3, con borrador en vivo y texto final | ✅ Probado con un WAV (≈30× tiempo real) |
| 5 | **Eco:** quitar duplicados cuando no se usan auriculares | ✅ Cancelación de eco AEC3 (D25), probada en vivo con un podcast, también hablando por encima · ⏳ falta una llamada real |
| 6 | **Notas con IA:** finales y en vivo, con interruptor y cuatro proveedores (Claude Code, API de Claude, modelo local, otros compatibles con OpenAI) y «Probar conexión» (D21) | ✅ Probado con `claude -p` · ⏳ API key, Ollama y Gemini sin probar |
| 7 | **Guardado:** una carpeta por reunión con `transcript.jsonl`, `notes.md` y el audio | ✅ |
| 8 | **Separación de voces** dentro de «Otros» al terminar cada reunión (D31) | ✅ Probado con voces sintéticas y tres podcasts · ⏳ falta una reunión real |
| 9 | **Más adelante:** detección automática de reuniones, calendario, preguntar a reuniones pasadas, Windows | ⬜ |

## Hoja de ruta

| Fase | Objetivo | Estado |
|---|---|---|
| **0. Esqueleto** | App Tauri en la barra de menús, ventana, atajo global | ✅ |
| **1. Captura** | Micro + sistema a dos WAV, Iniciar/Parar, medidores | ✅ · ⏳ prueba real |
| **2. Transcripción por frases** | VAD + Parakeet, frases en la ventana y en `transcript.jsonl` | ✅ |
| **3. Borrador en vivo y eco** | Borradores cada 700 ms; detección de eco | ✅ · ⏳ prueba real del eco |
| **4. Notas con IA** | Notas finales y en vivo, proveedores, API key en el Llavero, vocabulario | ✅ |
| **5. Historial** | Lista, detalle, renombrar, abrir carpeta, buscar y borrar ✅ · exportar y preguntar a las reuniones ⬜ | 🟡 Parcial |
| **Calidad y publicación** | Tests de componentes (D22), workflows de tests, compilar y release (D23), README tipo landing, icono propio | ✅ · tests en cada push apagados de momento |
| **Después** | Ver lista de pendientes | ⬜ |

## Mejoras de las pruebas reales

De la prueba con un podcast ([investigacion/06-prueba-podcast.md](investigacion/06-prueba-podcast.md)) y de los comentarios del usuario, sin priorizar todavía:

- ✅ **Cancelación de eco** con AEC3 de WebRTC (D25), en lugar de detectarlo por nivel.
- ✅ **Corte inteligente de frases** (D26).
- ✅ **Frases fantasma:** las del micro desaparecen con la cancelación de eco; las cortas en inglés del sistema se descartan en reuniones en español (D30).
- ✅ **Carga del motor:** borradores más espaciados en frases largas, un 42 % menos de trabajo (D29).
- ✅ **Logs:** hora local y resumen de cada grabación (motor, borradores, eco, notas).
- ✅ **Scroll de la transcripción en vivo:** no salta al final si has subido; botón «Ver lo último», como en Slack.
- ✅ **Ajustes:** sin la tarjeta de atajos, vocabulario como etiquetas e instrucciones con sugerencias.
- ✅ **Menú del icono de la barra:** versión, estado con el tiempo de grabación, reuniones recientes, copiar notas, carpeta y ajustes, tomando como referencia el de Handy.
- ✅ **Participantes por reunión** y **tu nombre** para las notas (D28). Después: **diarización** de «Otros» con `pyannote-rs`.
- ✅ **Prompt de notas:** corrige los errores de transcripción sin comentarlos.
- **Idioma de la reunión:** descartado por ahora, porque Parakeet no lo admite (ver la investigación).

De una prueba más larga, sin decisiones grandes:

- ✅ **Canal de las frases fantasma en el log**, para saber si vienen del micro o del sistema.
- ✅ **Respuestas más breves en «Preguntar»**, salvo que la pregunta pida detalle.

## Backlog

De los apuntes del usuario del 4 de diciembre (noche) y de lo que quedaba pendiente. Primero, lo que no necesita decisiones grandes, en el orden en que se aborda:

1. ✅ **Separación de voces dentro de «Otros»** en Rust puro, sin `cmake` (D31): al terminar cada reunión, «Persona 1, 2…» con nombre editable.
2. ✅ **Plantillas de notas** por tipo de reunión (D32), por defecto en Ajustes y por reunión.
3. ✅ **Preguntar a una reunión** (D33): pestaña «Preguntar» con la IA configurada; la conversación se guarda.
4. ✅ **Espacio en disco** (D34): ver cuánto ocupa y mandar el audio a la Papelera, de una reunión o de las de más de N días.
5. ✅ **Portabilidad a Windows en el código:** Claude Code con `cmd /C`, portapapeles de Tauri e icono de la bandeja en color (ver [08-windows.md](investigacion/08-windows.md)).
6. ✅ **Avisar si el motor de transcripción falla** a mitad de una grabación: aviso en la ventana, como mucho una vez por minuto.
7. ✅ **Exportar** una reunión a Markdown (cabecera YAML, notas y transcripción) con el diálogo de guardar. Exportar automáticamente a una carpeta: decidido (D38).
8. **Probar con llamadas reales**, siguiendo [pruebas.md](pruebas.md). Incluye comprobar que Teams sigue usando el micro mientras se graba.

## Decidido el 5 de diciembre

Los temas que estaban para decidir, hablados en una entrevista con el usuario (D35–D46), con sus apuntes del mismo día. Orden propuesto, de lo que mejora cada reunión desde ya a lo más grande:

| # | Qué | Decisión | Versión |
|---|---|---|---|
| 1 | ✅ **Primera release** | La 0.6.2 en borrador; el usuario prueba el `.dmg` y se publica como prerelease (D42). La 0.10.0, igual | 0.6.2 |
| 2 | ✅ **Licencia** | MIT a nombre de SepiaTB; el repositorio sigue privado (D43) | — |
| 3 | ✅ **Nombres de las voces** | La IA los sugiere en «Personas» y se confirman con un clic (D35) | 0.7.0 |
| 4 | ✅ **Plantilla según la reunión** | Plantilla «Automática» por defecto: la IA elige la estructura (D36) | 0.7.0 |
| 5 | ✅ **Plantillas propias** | Duplicar y editar en Ajustes (D37) | 0.7.0 |
| 6 | ✅ **Exportar a una carpeta** | Automático al generar las notas, si hay carpeta en Ajustes (D38) | 0.7.0 |
| 7 | ✅ **Windows** | Guía y script para compilar en un PC ([compilar-en-windows.md](compilar-en-windows.md)); falta que lo pruebe alguien con Windows (D41) | — |
| 8 | ✅ **Rediseño** | Barra lateral, ajustes en filas y acento propio, como Handy; primero una maqueta (D46) | 0.8.0 |
| 9 | ✅ **Página de descarga en local** | En `landing/` (`npm run landing`); se publicará en GitHub Pages cuando el repositorio sea público (D45) | — |
| 10 | ✅ **Móvil** | «Importar audio» en el Mac (D39) | 0.9.0 |
| 11 | ✅ **Catalán y modelos** | Sección de modelos como en Handy, Whisper con whisper.cpp y Metal, en vivo, y «Volver a transcribir con…» (D40). Necesita `cmake` | 0.10.0 |
| — | **Audio antiguo** | Se queda a mano; revisarlo tras un par de meses de uso (D34) | — |

## Siguiente etapa: desde la 0.10.0

De los apuntes del usuario del 5 de diciembre (tarde), hablados en otra entrevista (D47–D56). Cada pista va en su rama y su worktree, con su PR, y la versión se pone al fusionar (D56). Mientras tanto, el usuario prueba la app, y lo que salga se arregla en ramas cortas.

```mermaid
flowchart LR
  E["0.1 Todo a inglés<br>D47 · D54"] --> S["0.2 Skills de los flujos<br>D53"]
  E --> I["0.3 Interfaz en inglés y castellano<br>D48"]
  E --> SEC["Revisión de seguridad"]
  I --> A["A · Conectores de IA<br>D51"]
  I --> B["B · Notas rápidas<br>D50"]
  I --> C["C · Importar desde una URL<br>D52"]
  A --> N["Nombre nuevo<br>D49"]
  B --> N
  C --> N
  N --> P["Repositorio público<br>D45"]
  SEC --> P
```

| Paso | Qué | Depende de | En paralelo con | Rama |
|---|---|---|---|---|
| **0.1** | **Todo a inglés** (D47): documentación (con nombres de fichero en inglés), comentarios del código, CLAUDE.md y convención de commits. `README.md` en inglés y `README.es.md`. `compilar-y-publicar.md` pasa a índice con una guía por sistema (D54) | — | Nada: toca casi todos los ficheros, así que va sola y primero | `english` |
| **0.2** | **Skills de los flujos** (D53): versión nueva y CHANGELOG, compilar, tests, release, documentación y capturas | 0.1 (se escriben en inglés y con las convenciones nuevas) | 0.3 y la revisión de seguridad: solo toca `.claude/skills/` | `skills` |
| **0.3** | **Interfaz en inglés y castellano** (D48), con selector en Ajustes y los textos de «Reuniones» generalizados | 0.1 | 0.2 y la revisión de seguridad | `i18n` |
| **A** | **Conectores de IA** (D51): conectores declarativos, Codex CLI y Antigravity (agy), modelo y razonamiento por conector, por defecto Sonnet con razonamiento bajo en Claude Code | 0.3, para que sus textos nazcan traducidos. La parte del núcleo puede empezar antes | B y C | `connectors` |
| **B** | **Notas rápidas** (D50): botón y atajo, lista de notas, viñetas con IA y fragmento de la grabación en curso | 0.3 | A y C | `quick-notes` |
| **C** | **Importar desde una URL** (D52): yt-dlp descargado por la app, y después el flujo de «Importar audio» | 0.3 | A y B | `url-import` |
| — | **Revisión de seguridad**: CSP, permisos, `cargo audit` y `npm audit`, secretos en el historial, ningún dato de reuniones (ver «Más adelante») | 0.1 | 0.2, 0.3, A, B y C | `security` |
| — | **Nombre nuevo** (D49) y migración de la carpeta de datos | A, B y C (cuando se vea para qué se usa la app) | — | `rename` |

**Ficheros que comparten las pistas A, B y C:** `src/types.ts`, `src/api.ts`, `src/dev/mockCore.ts`, `src/App.tsx`, `src/App.css`, las traducciones y el CHANGELOG. Son cambios que se suman, así que los conflictos al fusionar son pequeños; la versión y el CHANGELOG se ponen al fusionar.

## Más adelante

**Hacer público el repositorio** (D45), cuando la app esté más avanzada y probada, con el código en inglés (D47) y el nombre nuevo (D49):

- **Revisión de seguridad** antes de abrirlo. Incluye:
  - definir una CSP, que ahora es `null` en `tauri.conf.json`;
  - repasar los permisos de `capabilities`;
  - `cargo audit` y `npm audit`;
  - buscar secretos en todo el historial de git;
  - comprobar que no hay datos de reuniones en el repositorio.
- **Actualizaciones desde la app** con el plugin `updater` de Tauri: clave de firma propia, `latest.json` en el script de release y aviso «Actualización disponible» en la barra inferior.
- **Página de descarga** en GitHub Pages: la de `landing/` (punto 9), con un workflow que haga `npm run landing:build` y publique `landing/dist`.
- **Audio por aplicación** (D44): grabar solo algunas apps o todas menos algunas. Ver [12-audio-por-aplicacion.md](investigacion/12-audio-por-aplicacion.md).
- **Whisper en Windows**: compilar whisper.cpp allí necesita además LLVM (D40). Cuando la versión de Windows esté probada.

- **Linux** (D55): guía de compilación y comprobar que `cpal` captura el audio del sistema (PipeWire o PulseAudio).
- **Detección automática** de reuniones (micro en uso por otra app) y calendario.
- **Firma y notarización** para distribuir la app sin avisos.
