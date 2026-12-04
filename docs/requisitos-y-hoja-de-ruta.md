# Requisitos y hoja de ruta

## Requisitos funcionales

1. **Captura:** micro y audio del sistema por separado (Yo / Otros). La app pide sus propios permisos a macOS.
2. **Grabación de seguridad:** los dos WAV a disco durante toda la reunión, para no perder nada.
3. **Troceo por frases:** Silero VAD, con una duración máxima por si alguien habla sin pausa.
4. **Transcripción local:** Parakeet v3 por defecto (Whisper como alternativa), con borrador en vivo y texto final.
5. **Eco:** quitar los duplicados cuando no se usan auriculares.
6. **Notas con IA:**
   - resúmenes parciales cada pocos minutos y uno final;
   - plantillas;
   - proveedor intercambiable: API de Claude, Ollama o `claude -p`.
7. **Guardado:** una carpeta por reunión con `transcript.jsonl`, `notes.md` y el audio.
8. **Más adelante:**
   - diarización (quién es quién dentro de "Otros");
   - detección automática de reuniones e integración con el calendario;
   - preguntar a las reuniones pasadas;
   - Windows.

## Hoja de ruta

| Fase | Objetivo | Listo cuando… |
|---|---|---|
| **0. Esqueleto** | App Tauri v2 en la barra de menús, con ventana y pantalla de ajustes vacía | Se abre desde el icono y responde a un atajo global |
| **1. Captura** | Micro + sistema (Core Audio taps) a dos WAV, con Iniciar/Parar y medidores de nivel | Se graba una llamada real y ambos WAV suenan bien |
| **2. Transcripción por frases** | VAD + Parakeet v3; los segmentos aparecen en la ventana y se guardan en `transcript.jsonl` | Las frases aparecen 1–2 s después de decirlas, etiquetadas como Yo/Otros |
| **3. Borrador en vivo y eco** | Re-transcripción de la frase en curso; deduplicación sin auriculares | El texto se ve palabra a palabra y no se duplica |
| **4. Notas con IA** | Notas finales y parciales, plantillas, proveedores, API key en el Llavero | Al terminar la reunión hay un `notes.md` útil |
| **5. Historial** | Lista de reuniones, búsqueda, exportación | Se puede volver a cualquier reunión pasada |
| **Después** | Diarización, detección de reuniones, calendario, preguntar a reuniones, Windows | — |
