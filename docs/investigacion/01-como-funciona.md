# 1. Cómo funcionan los tomadores de notas de reuniones

> Investigación del 4 de diciembre de 2026.

## Dos familias

| Familia | Cómo funciona | Ejemplos | Problema para nosotros |
|---|---|---|---|
| **Bots que se unen a la llamada** | Entran en la reunión como un participante más y reciben el audio de la plataforma | Otter, Fireflies, Fathom, API de Recall.ai | Necesitan un conector por plataforma (Teams, Meet, Zoom…): acoplamiento |
| **Captura local, sin bot** | Graban en tu ordenador el micrófono y lo que sale por los altavoces | Granola, Meetily, Hyprnote, copilotos de entrevistas | Ninguno: funciona con cualquier app que suene en el ordenador |

Este proyecto es de la segunda familia: **nos enganchamos al sistema operativo, no a Teams**. Así sirve igual para Teams, Google Meet, Slack, YouTube, Twitch o cualquier otra cosa.

## El flujo típico

```
Micrófono ──► "Yo"    ─┐
                       ├─► 16 kHz mono ─► VAD ──────► Parakeet ─► segmentos
Audio del ──► "Otros" ─┘   (remuestreo)   (corta       (local)    {canal, t0, t1, texto}
sistema                                    en frases)                │
                                                                     ▼
                  Notas en vivo  ◄── LLM cada 2–5 min ◄── transcripción
                  Notas finales  ◄── LLM al terminar  ◄── (JSONL / SQLite)
```

1. **Dos canales separados.** Si se capturan micro y sistema por separado, sabemos quién habla sin coste: "Yo" frente a "Otros". No hay que mezclarlos.
2. **VAD (detección de voz)**, por ejemplo Silero VAD: corta el audio en frases aprovechando los silencios. Parakeet TDT transcribe por bloques, así que lo normal es pasarle cada frase en cuanto termina. Ver [04-transcripcion-en-vivo.md](04-transcripcion-en-vivo.md).
3. **Diarización (opcional).** El canal "Otros" mezcla a todos los demás participantes. Para distinguir a una persona de otra hace falta diarización (pyannote, Sortformer, LS-EEND). Para empezar no es necesaria: el LLM se apaña bastante con el contexto.
4. **El LLM interviene en dos momentos:**
   - **En vivo:** cada pocos minutos recibe las notas que lleva más los segmentos nuevos, y devuelve las notas actualizadas (resumen incremental). Así no hace falta reenviar toda la transcripción cada vez.
   - **Al final:** recibe la transcripción completa y genera resumen, decisiones, tareas con responsable y fecha, y preguntas abiertas.

### Trucos que mejoran mucho las notas

- Pasar al LLM el **título y los asistentes** de la reunión (del calendario) para que corrija nombres mal transcritos.
- Dejar que el usuario escriba **notas rápidas** durante la reunión y que el LLM las complete con la transcripción. Es lo que hace Granola.

## Coste del LLM

Una reunión de 1 h son unas 9.000 palabras habladas, unos 15.000 tokens de entrada. Cabe entera en el contexto de cualquier modelo actual, sin trocear. Con ~2.000 tokens de salida para las notas:

| Modelo (precios a diciembre de 2026) | Entrada / salida por millón de tokens | Coste aprox. por reunión de 1 h |
|---|---|---|
| Claude Opus 5.5 | 4 $ / 20 $ | ~0,10 $ |
| Claude Sonnet 5.5 | 2 $ / 10 $ | ~0,05 $ |
| Claude Haiku 5.5 | 0,10 $ / 0,50 $ | < 0,01 $ |
| Modelo local (Ollama) | — | 0 $ |

Las notas incrementales añaden poco si solo se envían las notas actuales y los segmentos nuevos.

## Privacidad y uso en el trabajo

- Avisar a los asistentes de que se está transcribiendo (consentimiento, RGPD).
- El audio y la transcripción se quedan siempre en local. Como mucho sale el texto, y solo si se elige un proveedor en la nube.
