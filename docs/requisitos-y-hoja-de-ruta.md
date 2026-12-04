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
| 8 | **Más adelante:** diarización, detección automática de reuniones, calendario, preguntar a reuniones pasadas, Windows | ⬜ |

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

## Pendiente

Por prioridad aproximada:

1. **Probar con audio real** siguiendo [pruebas.md](pruebas.md) y ajustar el VAD y el eco con lo que salga. Siguiente paso del eco: no transcribir el micro cuando su volumen va muy por debajo del sistema (ver D20).
2. **Primera versión publicada** con el workflow de release: el `.dmg` ya se genera, falta probarlo y publicar la primera (ver [compilar-y-publicar.md](compilar-y-publicar.md)).
3. **Plantillas de notas** por tipo de reunión.
4. **Preguntar** a reuniones pasadas con IA (la búsqueda por texto ya está).
5. **Exportar** notas (Markdown a una carpeta elegida, por ejemplo Obsidian).
6. **Avisar si el motor de transcripción falla** a mitad de una grabación (ahora solo queda en el log; el audio se sigue guardando).
7. **Diarización** dentro de «Otros» (FluidAudio/Sortformer o pyannote).
8. **Detección automática** de reuniones (micro en uso por otra app) y calendario.
9. **Firma y notarización** para distribuir la app.
10. **Windows.**
