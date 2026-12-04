# Prueba con un podcast (4 de diciembre de 2026)

Segunda prueba real: unos 12 minutos de un podcast en español con dos personas, por altavoces y sin auriculares. Un micro USB y salida por un DAC USB. Notas generadas al parar, con Claude Code.

Los datos salen de la carpeta de la reunión (`transcript.jsonl`, los dos WAV y `notes.md`), del log y de volver a pasar los WAV por el pipeline sin la app (`examples/transcribe_wav`).

## Resumen

| Aspecto | Resultado | Qué hacer |
|---|---|---|
| Pipeline en vivo | No pierde audio: sin la app salen 2.156 palabras y en vivo 2.140 | — |
| Velocidad | 37 veces más rápido que el tiempo real (sin la app) | Medirlo también en vivo |
| Transcripción | Buena; los errores son sobre todo nombres propios | Vocabulario (ya existe) |
| Cortes a 20 s | El 53 % de las frases del sistema se cortan a la fuerza; parten palabras y en un tramo se perdió texto | Corte inteligente |
| Eco | Detectado en 28 de 36 segmentos del micro (78 %) | Detección por audio |
| Frases fantasma en inglés | «Yeah.», «Okay.» en fragmentos de menos de 1 s | Filtrar fragmentos cortos |
| Separación de voces | Todas las del podcast van a «Otros» | Diarización, empezando por nombrar participantes |
| Notas | Muy buenas: corrige nombres y distingue presentador e invitado por el contexto | Pequeños ajustes del prompt |
| Logs | Hora en UTC y sin resumen de la grabación | Hora local y resumen |

## 1. Cortes a 20 segundos

Un podcast casi no tiene pausas de 600 ms, que es lo que necesita el segmentador para cerrar una frase. Por eso 29 de las 55 frases del sistema llegaron al máximo de 20 s y se cortaron sin más.

Consecuencias:

- **Palabras partidas** entre dos frases, que se transcriben mal en ambas: «en cualquier libre» (librería), «Tendréis a | Pantalla».
- **Texto perdido.** Entre 07:07 y 07:37, la transcripción en vivo no tiene la frase en la que el invitado dice en qué empresa trabajaba. Al transcribir ese tramo de 21 s de una vez, sí aparece completa. Parakeet pierde precisión cuando una frase empieza a mitad de oración, sin contexto.
- **Varias personas en un mismo segmento**, porque el corte no coincide con el cambio de turno.

**Propuesta: corte inteligente.**

- A partir de unos 10–12 s, cerrar la frase con una pausa más corta (unos 200 ms) en lugar de esperar 600 ms.
- Si aun así llega al máximo, cortar en el momento de menos energía de los últimos 2–3 s, no justo a los 20 s. Es lo mismo que hace `EnergyAdaptiveChunked` en `transcribe-rs`.
- Se puede validar sin la app con esta grabación: contar los cortes forzados y comprobar que aparece el tramo perdido.

## 2. Eco

El micro captó el podcast durante toda la grabación. Los 36 segmentos del micro son eco: no hubo voz propia.

La detección por texto (D20) marcó 28. Se le escaparon 8:

- **Uno de 19,6 s que el micro transcribió en inglés.** Con el audio bajo y lejano, Parakeet se equivocó de idioma, y un texto en otro idioma no se parece al del sistema.
- **Siete fragmentos de 0,5 a 1,1 s** («Yeah.», «Okay.», «This gap.»…). Con menos de 4 palabras se exige casi el mismo texto.

En cambio, el audio los separa todos sin dudas. Se ha medido, para cada segmento del micro, el nivel frente al del sistema en el mismo momento y la correlación de las envolventes de energía (tramas de 20 ms, retardo de 0 a 300 ms):

| | Diferencia de nivel micro − sistema | Correlación de envolventes |
|---|---|---|
| Eco (esta prueba, 36 segmentos) | −20 a −26 dB | 0,42 a 0,90 |
| Eco (primera prueba, vídeo) | unos −27 dB | — |
| Voz propia (primera prueba) | por encima del sistema (−28 frente a −32 dB) | — |

La correlación de la forma de onda, sin envolvente, no sirve: da 0,03–0,15 por la reverberación de la sala.

**Propuesta: detección de eco por audio.**

- Un segmento del micro es eco si está muy por debajo del sistema y su envolvente sigue a la del sistema. El texto queda como complemento.
- Detectarlo en el hilo del micro, antes de transcribir: además de no mostrarlo, ahorra el motor. En esta prueba se transcribieron unos 5,5 minutos de eco para nada, con sus borradores.
- Falta calibrarlo con una prueba hablando por encima del audio, sin auriculares.

## 3. Frases fantasma en inglés

En fragmentos de menos de 1 s con poco contenido (ruido, risas, eco muy bajo), Parakeet devuelve muletillas en inglés: «Yeah.», «Okay.». También pasa en el canal del sistema, tras una risa.

**Propuesta:** subir la duración mínima de una frase de 0,4 a unos 0,8 s y descartar los fragmentos cortos que solo contengan una muletilla en inglés cuando la reunión es en otro idioma.

## 4. ¿Sirve indicar el idioma de la reunión?

**Para la transcripción, no.** Parakeet v3 detecta el idioma solo y no admite que se lo indiquen: `transcribe-rs` ignora la pista de idioma en Parakeet. En los 12 minutos, el canal del sistema salió siempre en español. Solo se equivoca con eco muy bajo y fragmentos de menos de 1 s, y eso se arregla con los puntos 2 y 3.

Hay un motor que sí lo admite: **Canary 1B v2** (27 idiomas, también en `transcribe-rs`). Es unas tres veces más grande y más lento, así que no compensa de momento. Se podría añadir detrás del trait `SpeechEngine` si algún día hace falta.

Un ajuste de idioma solo serviría para filtrar las frases fantasma en otro idioma y para indicárselo a la IA de las notas, que ya lo detecta. **Recomendación: no añadirlo por ahora.**

## 5. Separación de voces

Todo el podcast (presentador e invitado) va a «Otros»: separamos micro y sistema, pero no a las personas dentro del sistema. La IA de las notas distinguió al presentador y al invitado por el contexto, pero en una reunión de trabajo no se puede contar con ello.

**Propuesta, en dos pasos:**

1. **Participantes por reunión:** un campo con los nombres de quienes participan, que se pasa al prompt de las notas. Es sencillo y ayuda a atribuir por contexto.
2. **Diarización al terminar la reunión** sobre `system.wav`, con [`pyannote-rs`](https://crates.io/crates/pyannote-rs): segmentación de pyannote más embeddings de voz, en ONNX y compatible con nuestro `ort` (pide `^2.0.0-rc.10`). Asignaría «Persona 1», «Persona 2»… a cada frase. Después, en la reunión, se podría poner nombre a cada persona y las notas lo usarían.
   - Antes hace falta una prueba: calidad en español, tiempo de proceso y licencias de los modelos.
   - Diarizar en vivo sería un paso posterior.

## 6. Notas

Muy buenas:

- Corrigieron los nombres que la transcripción escribió mal: el invitado y el nombre del podcast.
- Distinguieron presentador e invitado.
- Se dieron cuenta de que las líneas de «Yo» en inglés eran eco y no participación.
- El título automático describe bien el contenido.

Ajustes posibles:

- Que corrijan los errores evidentes de transcripción sin comentarlos («la transcripción lo escribe…»), salvo cuando la duda afecte al contenido.
- Para podcasts o charlas, la estructura de reunión (decisiones, tareas) sobra: encaja con las plantillas por tipo de reunión, que ya están en pendientes.

## 7. Logs

- **La hora sale en UTC** (20:18 para una grabación de las 21:18). `tauri-plugin-log` tiene la opción de hora local.
- **Falta un resumen al parar:** frases, borradores descartados, tiempo de motor, segmentos marcados como eco y duración de las notas con el proveedor usado. Sin eso no se puede saber si el motor va saturado en vivo, con borradores cada 700 ms de frases de hasta 20 s en los dos canales.
- La captura del sistema tarda unos 2 s en arrancar después de la del micro (creación del tap). No afecta, porque la grabación empieza cuando las dos están listas.
