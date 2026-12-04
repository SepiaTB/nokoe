# Prueba con un podcast (4 de diciembre de 2026)

Segunda prueba real: unos 12 minutos de un podcast en español con dos personas, por altavoces y sin auriculares. Un micro USB y salida por un DAC USB. Notas generadas al parar, con Claude Code.

Los datos salen de la carpeta de la reunión (`transcript.jsonl`, los dos WAV y `notes.md`), del log y de volver a pasar los WAV por el pipeline sin la app (`examples/transcribe_wav`).

## Resumen

| Aspecto | Resultado | Qué hacer |
|---|---|---|
| Pipeline en vivo | No pierde audio: sin la app salen 2.156 palabras y en vivo 2.140 | — |
| Velocidad | 37 veces más rápido que el tiempo real (sin la app) | Medirlo también en vivo |
| Transcripción | Buena; los errores son sobre todo nombres propios | Vocabulario (ya existe) |
| Cortes a 20 s | El 53 % de las frases del sistema se cortan a la fuerza y parten palabras | ✅ Corte inteligente (D26): de 30 cortes forzados a 2 |
| Eco | Detectado en 28 de 36 segmentos del micro (78 %) | ✅ Cancelación de eco AEC3 (D25): 0 segmentos de eco |
| Frases fantasma en inglés | «Yeah.», «Okay.» en fragmentos de menos de 1 s | ✅ Desaparecen: eran eco del micro |
| Separación de voces | Todas las del podcast van a «Otros» | Diarización, empezando por nombrar participantes |
| Notas | Muy buenas: corrige nombres y distingue presentador e invitado por el contexto | Pequeños ajustes del prompt |
| Logs | Hora en UTC y sin resumen de la grabación | Hora local y resumen |

## 1. Cortes a 20 segundos

Un podcast casi no tiene pausas de 600 ms, que es lo que necesita el segmentador para cerrar una frase. Por eso 29 de las 55 frases del sistema llegaron al máximo de 20 s y se cortaron sin más.

Consecuencias:

- **Palabras partidas** entre dos frases, que se transcriben mal en ambas: «en cualquier libre» (librería), «Tendréis a | Pantalla».
- **Texto perdido.** Entre 07:07 y 07:37, la transcripción en vivo no tiene la frase en la que el invitado dice en qué empresa trabajaba. Al volver a pasar el WAV sin la app, con el mismo segmentador, sí aparece. La diferencia está en dónde caen los cortes: Parakeet es sensible a dónde empieza y acaba cada trozo. El mismo tramo, recortado 50 ms antes o después, a veces pierde una cláusula entera (3 de 12 variantes de un tramo del vídeo de la primera prueba), y añadir silencio delante no lo arregla. Es una variabilidad del modelo; cortar en pausas reduce los cortes arbitrarios, pero no la elimina.
- **Varias personas en un mismo segmento**, porque el corte no coincide con el cambio de turno.

**Hecho: corte inteligente (D26).** A partir de 10 s, una pausa de 210 ms marca un posible corte, que se hace si después se sigue hablando 2 s. Al llegar a 20 s se corta en esa pausa o en la trama más silenciosa de los últimos 3 s. Con esta grabación, los cortes forzados pasan de 30 a 2, sin palabras partidas, y salen 40 palabras más.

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

**Hecho: cancelación de eco (D25).** En lugar de detectar el eco, se elimina: el micro pasa por el AEC3 de WebRTC (el de Google Meet y Discord, crate `sonora`) con el audio del sistema como referencia. Es la técnica que usan las apps de videollamada, y nosotros ya tenemos la referencia exacta.

| | Antes | Con AEC3 |
|---|---|---|
| Este podcast | 36 segmentos de eco en el micro | 0 |
| Vídeo de la primera prueba | eco a −45 dB | −88/−93 dB; la frase propia se conserva intacta |

Además, el motor deja de gastar tiempo transcribiendo eco: en esta prueba eran unos 5,5 minutos. La detección por texto queda como red de seguridad. Falta probar un rato hablando por encima del audio.

## 3. Frases fantasma en inglés

En fragmentos de menos de 1 s con poco contenido (ruido, risas, eco muy bajo), Parakeet devuelve muletillas en inglés: «Yeah.», «Okay.». También pasa en el canal del sistema, tras una risa.

**Resuelto sin filtro:** seis de las siete eran eco del micro y desaparecen con la cancelación de eco. Con el corte aplazado, los trozos cortos que quedan en el canal del sistema son todos legítimos («Hoy en día.», «Si no.», «Sin exagerar.»). Un filtro de muletillas en inglés borraría respuestas reales en reuniones en inglés, así que no se añade.

## 4. ¿Sirve indicar el idioma de la reunión?

**Para la transcripción, no.** Parakeet v3 detecta el idioma solo y no admite que se lo indiquen: `transcribe-rs` ignora la pista de idioma en Parakeet. En los 12 minutos, el canal del sistema salió siempre en español. Solo se equivocaba con eco muy bajo y fragmentos de menos de 1 s, que la cancelación de eco ya elimina.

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

## Segunda prueba en vivo, con la 0.2.0

Otro tramo del mismo tipo de podcast (10 min, por altavoces) con la cancelación de eco y el corte inteligente ya en la app:

| | Primera prueba (0.1.0) | Con la 0.2.0 |
|---|---|---|
| Frases del micro | 36, todas eco | 2, las dos del usuario |
| Eco que se coló como «Yo» | 8 | 0 |
| Frases del sistema cortadas a la fuerza a 20 s | 29 de 55 | 0 de 61 |

Una de las frases propias (7 s) se dijo por encima del podcast y se transcribió bien.
