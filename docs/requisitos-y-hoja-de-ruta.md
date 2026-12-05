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
7. ✅ **Exportar** una reunión a Markdown (cabecera YAML, notas y transcripción) con el diálogo de guardar. Pendiente de decidir: exportar automáticamente a una carpeta fija (Obsidian).
8. **Probar con llamadas reales**, siguiendo [pruebas.md](pruebas.md). Incluye comprobar que Teams sigue usando el micro mientras se graba.

## Para decidir

Con análisis hecho, para hablarlo:

| Tema | Análisis | Decisión |
|---|---|---|
| App en el móvil para reuniones en persona | [07-movil.md](investigacion/07-movil.md) | No es un comando más: Xcode o Android Studio, ONNX Runtime en el móvil y distribución. Alternativa barata: **importar audio** grabado con el móvil |
| Windows | [08-windows.md](investigacion/08-windows.md) | Cerca: tres detalles de código y compilar en un runner de Windows. ¿Lo añadimos al workflow? ¿Quién lo prueba? |
| Catalán y selector de modelos | [09-catalan-y-otros-modelos.md](investigacion/09-catalan-y-otros-modelos.md) | Parakeet no sabe catalán. Whisper sí: con `cmake` (whisper.cpp) o con `whisperfile` (sin compilar, más descargas) |
| Limpieza automática o compresión del audio | [10-espacio-en-disco.md](investigacion/10-espacio-en-disco.md) | ~220 MB/h. ¿Borrar el audio pasados N días? ¿Comprimir a FLAC? |
| Nombres de las voces | Una prueba | La IA de las notas deduce el nombre de casi todas las «Persona N», pero no se guarda. ¿Que los sugiera en «Personas» para confirmarlos? |
| Plantilla según el tipo de reunión | Una prueba | ¿Que la elija la IA, sugerir «Regenerar como Daily» por el título o recordarla por reunión (calendario)? |
| Primera release publicada | [compilar-y-publicar.md](compilar-y-publicar.md) | Cuándo |
| Licencia | — | Si el repositorio se hace público |

## Más adelante

- **Detección automática** de reuniones (micro en uso por otra app) y calendario.
- **Firma y notarización** para distribuir la app sin avisos.
