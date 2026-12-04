# Requisitos y hoja de ruta

## Requisitos funcionales

| # | Requisito | Estado |
|---|---|---|
| 1 | **Captura:** micro y audio del sistema por separado (Yo / Otros). La app pide sus propios permisos a macOS | ✅ Implementado · ⏳ falta probar con permisos reales |
| 2 | **Grabación de seguridad:** los dos WAV a disco durante toda la reunión | ✅ |
| 3 | **Troceo por frases:** Silero VAD, con duración máxima (20 s) por si alguien habla sin pausa | ✅ Probado con un WAV |
| 4 | **Transcripción local:** Parakeet v3, con borrador en vivo y texto final | ✅ Probado con un WAV (≈30× tiempo real) |
| 5 | **Eco:** quitar duplicados cuando no se usan auriculares | ✅ Probado con un vídeo por altavoces y corregido (D20) · ⏳ falta una llamada real |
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

- **Eco por audio:** detectarlo por nivel y envolvente frente al sistema, y no transcribirlo.
- **Corte inteligente de frases:** pausas más cortas en frases largas y corte en el punto de menos energía al llegar al máximo.
- **Frases fantasma:** filtrar fragmentos de menos de ~0,8 s con muletillas en inglés.
- **Logs:** hora local y resumen de cada grabación (motor, borradores, eco, notas).
- **Scroll de la transcripción en vivo:** no saltar al final si el usuario ha subido; botón «Ver lo último», como en Slack.
- **Ajustes:** quitar la tarjeta de atajos y dar otro formato al vocabulario y a las instrucciones.
- **Menú del icono de la barra:** más secciones (estado, últimas reuniones, ajustes, información), tomando como referencia el de Handy.
- **Participantes por reunión** para las notas y, después, **diarización** de «Otros» con `pyannote-rs`.
- **Prompt de notas:** corregir errores de transcripción sin comentarlos.
- **Idioma de la reunión:** descartado por ahora, porque Parakeet no lo admite (ver la investigación).

## Pendiente

Por prioridad aproximada:

1. **Probar con audio real** siguiendo [pruebas.md](pruebas.md) y ajustar el VAD y el eco con lo que salga. Siguiente paso del eco: no transcribir el micro cuando su volumen va muy por debajo del sistema (ver D20).
2. **Primera versión publicada** con el workflow de release: el `.dmg` ya se genera, falta probarlo y publicar la 0.1.0 (ver [compilar-y-publicar.md](compilar-y-publicar.md)).
3. **Plantillas de notas** por tipo de reunión.
4. **Preguntar** a reuniones pasadas con IA (la búsqueda por texto ya está).
5. **Exportar** notas (Markdown a una carpeta elegida, por ejemplo Obsidian).
6. **Avisar si el motor de transcripción falla** a mitad de una grabación (ahora solo queda en el log; el audio se sigue guardando).
7. **Diarización** dentro de «Otros» (FluidAudio/Sortformer o pyannote).
8. **Detección automática** de reuniones (micro en uso por otra app) y calendario.
9. **Firma y notarización** para distribuir la app.
10. **Windows.**
