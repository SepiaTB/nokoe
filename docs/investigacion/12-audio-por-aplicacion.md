# Incluir o excluir aplicaciones del audio del sistema

Análisis para decidir (5 de diciembre de 2026). Pregunta del usuario: ¿podemos excluir aplicaciones del audio que se graba (por ejemplo, YouTube) o grabar solo una (por ejemplo, Teams)? ¿Tenemos ese control?

## Respuesta corta

Sí, por aplicación (no por pestaña del navegador). macOS y Windows lo permiten. En macOS ya usamos el mecanismo sin saberlo: falta pasarle la lista de aplicaciones.

## macOS: el tap de Core Audio ya admite una lista de procesos

`cpal` 0.18 captura el audio del sistema creando un *process tap* de Core Audio (`CATapDescription`, macOS 14.2 o posterior; nuestra mínima es 14.6). Lo crea en `host/coreaudio/macos/loopback.rs` así:

- una **lista de procesos vacía**;
- `exclusive = true`, que significa «todos menos los de la lista». Con la lista vacía, son todos.

Con la misma llamada se puede pedir:

| Modo | `CATapDescription` |
|---|---|
| Todo el audio (como ahora) | lista vacía, `exclusive = true` |
| Todo menos estas aplicaciones | lista con sus procesos, `exclusive = true` |
| Solo estas aplicaciones | lista con sus procesos, `exclusive = false` |

Los procesos se obtienen de Core Audio: la lista de procesos que usan audio (`kAudioHardwarePropertyProcessObjectList`), con su PID, su *bundle id* y si están sonando en ese momento. Todo con `objc2-core-audio`, que ya compilamos (es lo que usa `cpal`), sin Xcode completo.

**Lo que habría que hacer:** `cpal` no deja pasar la lista, así que tocaría usar una copia de `cpal` con ese parámetro añadido (el cambio está en `loopback.rs`, de 260 líneas; licencia Apache-2.0, manteniendo la atribución) o proponerlo a `cpal`.

## Windows: «process loopback» de WASAPI

Windows 10 (build 20348) y Windows 11 permiten capturar el audio de un árbol de procesos, o todo menos ese árbol (`AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS`, con `INCLUDE` o `EXCLUDE_TARGET_PROCESS_TREE`). `cpal` tampoco lo expone, así que también sería código propio con el crate `windows`.

## Detalles que importan

- **Por aplicación, no por pestaña.** YouTube en Chrome es audio de Chrome. Excluir Chrome excluye también un Meet abierto en Chrome. Si la reunión es en el Teams de escritorio y YouTube va en el navegador, sí funciona.
- **Procesos auxiliares.** El audio no siempre lo emite el proceso principal: Chrome lo saca de un proceso auxiliar y Teams de su WebView. Hay que agrupar por *bundle id* (por ejemplo, `com.google.Chrome` y `com.google.Chrome.helper`) y añadir los procesos que aparezcan a mitad de reunión, rehaciendo el tap.
- **La cancelación de eco necesita todo el audio.** AEC3 usa el audio del sistema como referencia de lo que suena por los altavoces. Si se quita YouTube de esa referencia y suena por los altavoces, el micro lo capta y no se cancela: aparecería como «Yo». La solución son **dos taps**: uno con todo el audio, como referencia del eco, y otro filtrado, que es el que se transcribe y se guarda en `system.wav`. Con auriculares no pasa nada.

## Cómo quedaría

En Ajustes → Grabación, «Audio del sistema»:

- **Todo** (por defecto, como ahora).
- **Solo estas aplicaciones**, por ejemplo Teams.
- **Todo menos estas aplicaciones**, por ejemplo Spotify o Música.

Las aplicaciones se eligen de una lista de las que están usando audio, con su icono.

**Esfuerzo:** medio. Para Mac son la copia de `cpal`, la lista de aplicaciones, el segundo tap para el eco y la interfaz. Windows va aparte.

**Para decidir:** ¿lo hacemos, y cuándo?

**Decidido (5 de diciembre, D44):** por ahora no. Queda en «Más adelante».
