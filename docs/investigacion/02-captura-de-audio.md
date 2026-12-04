# 2. Capturar el audio del sistema y el micrófono

> Investigación del 4 de diciembre de 2026.

La clave para que la app sea genérica es capturar el audio **a nivel del sistema operativo**, no de cada aplicación.

## macOS

| Opción | Qué captura | Permiso | Veredicto |
|---|---|---|---|
| **Core Audio process taps** (`AudioHardwareCreateProcessTap` + `CATapDescription`, macOS 14.2+) | Todo el sistema o solo ciertas apps (por ejemplo, solo Teams y Chrome), excluyendo la propia app | "Grabación de audio del sistema" (`NSAudioCaptureUsageDescription`), más ligero que el de grabación de pantalla | **Elegida.** Es lo que usa Meetily por defecto |
| **ScreenCaptureKit** (macOS 13+) | Audio del sistema o de una app (y vídeo) | Grabación de pantalla completa | Funciona, pero el permiso es más intrusivo. Es lo que usa ownscribe |
| **Drivers virtuales** (BlackHole, Loopback) | Lo que se enrute al dispositivo virtual | Ninguno especial | El método antiguo: frágil y hay que configurar salidas a mano |

**Micrófono:** va aparte, con AVAudioEngine o, desde Rust, con `cpal`.

### Cosas a tener en cuenta con los process taps

- **Si el usuario deniega el permiso no hay error:** simplemente llegan buffers de silencio (todo ceros). Tampoco existe una API pública para consultar si la app tiene el permiso, así que conviene detectar el silencio total y avisar.
- Parece que el aviso de permiso salta al empezar a grabar desde el dispositivo agregado que contiene el tap, no al crear el tap. Hay que comprobarlo en nuestra versión de macOS.
- Si el proceso que captura se lanza desde una terminal, macOS atribuye el permiso a la terminal. Si lo lanza nuestra app, se lo atribuye a nuestra app. Por eso la app tiene que declarar en su `Info.plist` los textos de uso del micrófono (`NSMicrophoneUsageDescription`) y del audio del sistema (`NSAudioCaptureUsageDescription`).
- Durante el desarrollo, macOS puede volver a pedir los permisos tras cada recompilación, porque cambia la firma del binario.
- Desde Rust, Meetily usa la crate [`cidre`](https://github.com/yury/cidre) para los taps (ver su `core_audio.rs`). Este proyecto usa `cpal` 0.18, que crea el tap al abrir un stream de entrada sobre el dispositivo de salida: `cidre` necesita Xcode completo (D12).

## Windows y Linux (para más adelante)

- **Windows:** WASAPI loopback para todo el sistema, y "process loopback" (Windows 10 2004+) para una app concreta. `cpal` soporta loopback.
- **Linux:** las fuentes "monitor" de PipeWire/PulseAudio. Meetily lo hace con el protocolo de PulseAudio, que también funciona sobre PipeWire.

## ¿Y una extensión de navegador?

Descartada como base. Una extensión de Chrome solo puede capturar el audio de una pestaña (`chrome.tabCapture`). Serviría para Meet, Teams web, YouTube o Twitch en el navegador, pero **no para las apps de escritorio** de Teams o Slack.

## Problemas reales a resolver

- **Eco sin auriculares.** El micro recoge lo que sale por los altavoces, y la frase de otra persona aparece dos veces: en "Otros" y en "Yo". Hay tres soluciones:
  1. Usar auriculares (lo más simple).
  2. Cancelación de eco (por ejemplo WebRTC AEC) usando el canal del sistema como referencia.
  3. Descartar los segmentos del micro casi idénticos a uno del sistema en la misma ventana de tiempo.
- **Arranque automático de la grabación.** Lo habitual es detectar cuándo otra app empieza a usar el micrófono (Core Audio expone si un dispositivo está en uso, `kAudioDevicePropertyDeviceIsRunningSomewhere`) o mirar el calendario.

## Herramientas útiles para experimentar

- [AudioCap](https://github.com/insidegui/AudioCap): ejemplo mínimo de process taps en Swift.
- [audiotee](https://github.com/makeusabrew/audiotee): CLI que usa los taps y saca el audio del sistema como PCM por la salida estándar.
- [catap](https://pypi.org/project/catap/): bindings de Python para los taps.
- [Artículo de Recall.ai sobre Core Audio taps](https://www.recall.ai/blog/core-audio-taps).
