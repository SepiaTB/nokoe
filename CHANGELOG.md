# Cambios

Los cambios de cada versión de meeting-notes. Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y versiones [SemVer](https://semver.org/lang/es/).

Cada tanda de cambios sube la versión, aunque no se publique (D27): la versión que muestra la app dice qué compilación tienes abierta. Las versiones publicadas como release están en GitHub → Releases. Ver [docs/compilar-y-publicar.md](docs/compilar-y-publicar.md).

## [0.10.0] - 2026-12-05

### Añadido

- Sección «Modelos», como la de Handy: eliges tus idiomas y ves qué modelos tienes, cuáles valen para tus idiomas y a cuáles les falta alguno, con una nota por idioma, la velocidad y el tamaño.
- Whisper para catalán y casi 100 idiomas más (Large v3 Turbo, Small y Large v3), con la GPU del Mac. Se descarga desde Modelos y transcribe también en vivo. Con Whisper puedes fijar el idioma de la transcripción.
- «Volver a transcribir» en cada reunión, con el modelo y el idioma que elijas: por ejemplo, una reunión en catalán que se grabó con Parakeet. Se guarda la transcripción anterior.
- «Importar audio» lee también aiff y caf.

### Cambiado

- Para compilar en el Mac hace falta `cmake` (`brew install cmake`). Whisper todavía no está en la versión de Windows.

## [0.9.0] - 2026-12-05

### Añadido

- «Importar audio» en Reuniones: una nota de voz del móvil u otra grabación (m4a, mp3, wav, flac, ogg) se transcribe como una reunión más, con su progreso. Después se separan las voces y se generan las notas, como al parar una grabación. Pensado para reuniones en persona.

## [0.8.0] - 2026-12-05

### Cambiado

- Ventana nueva, tomando como referencia Handy: barra lateral con Grabación, Reuniones, Ajustes y Acerca de, y barra inferior con el modelo y la versión. Es más ancha; si la estrechas, la barra lateral se queda en iconos.
- Ajustes en filas, agrupados en General, Notas con IA, Transcripción y Datos. Las explicaciones largas pasan a un ⓘ.
- En el detalle de una reunión, copiar, exportar, abrir la carpeta y borrar son iconos arriba a la derecha.
- Color de acento sacado del icono de la app.

### Añadido

- «Abrir al iniciar sesión» en Ajustes → General: la app arranca sola al encender el Mac, sin mostrar la ventana.
- Sección «Acerca de», con la versión, las carpetas de reuniones y de registros, los atajos y los créditos.

## [0.7.0] - 2026-12-05

### Añadido

- Nombres sugeridos para las voces: al generar las notas, la IA deduce por el contexto cómo se llama cada «Persona N» y lo sugiere en «Personas». Se acepta con un clic, todos a la vez o se descarta.
- Plantilla «Automática», la nueva por defecto: la IA elige la estructura que encaja con cada reunión (daily, 1:1, entrevista…) y el selector de la reunión muestra cuál usó. Si tenías «Reunión» por defecto, pasa a «Automática»; puedes volver a elegirla en Ajustes.
- Plantillas propias: en Ajustes → Notas con IA, «Nueva a partir de» duplica una plantilla de serie para cambiarle el nombre y la estructura. Aparecen en cada reunión, se pueden elegir por defecto y «Automática» también las tiene en cuenta.
- Exportar a una carpeta: en Ajustes → Notas con IA → Exportar, elige una carpeta (por ejemplo, tu bóveda de Obsidian). Cada reunión se guarda ahí en Markdown al generar sus notas, y se actualiza al regenerarlas, al cambiar el título o al poner nombre a las voces.

### Cambiado

- Las notas ya no dan por hecho el género de quien usa la app al pedir que se use su nombre.

## [0.6.2] - 2026-12-05

### Cambiado

- «Preguntar» responde más breve: va al grano, sin encabezados, y en las preguntas amplias da una línea por persona o por tema. Solo se extiende si se le pide detalle.
- El log indica si cada frase fantasma descartada venía del micro o del sistema.

## [0.6.1] - 2026-12-05

### Corregido

- El selector de plantilla por defecto ya no aparece vacío un instante antes de cargar las plantillas.

## [0.6.0] - 2026-12-05

### Añadido

- Ajustes → Datos: cuánto ocupan las reuniones, su audio y los modelos, y un botón para mandar a la Papelera el audio de las reuniones de más de 7, 30 o 90 días.
- En cada reunión: tamaño del audio con un enlace para borrarlo, y «Exportar» a Markdown (cabecera para Obsidian, notas y transcripción).
- Aviso en la ventana si el motor de transcripción falla durante una grabación.

### Cambiado

- Preparada para Windows: Claude Code, copiar notas y el icono de la bandeja ya no dependen de macOS.

## [0.5.0] - 2026-12-05

### Añadido

- Plantillas de notas por tipo de reunión: reunión, daily, 1:1, entrevista, charla o podcast y preguntas frecuentes. La de por defecto se elige en Ajustes y cada reunión puede usar otra.
- Pestaña «Preguntar» en cada reunión: pregúntale a la IA sobre la transcripción y las notas; responde sin inventar y citando el minuto. La conversación se guarda.

### Cambiado

- Participantes y voces de una reunión, en una sección plegable «Personas» con un resumen en una línea.

## [0.4.0] - 2026-12-05

### Añadido

- Separación de voces de «Otros» al terminar cada reunión: «Persona 1», «Persona 2»… con un color cada una, y nombre editable en la sección «Voces» de la reunión. Las notas ya saben quién dice cada cosa.
- Botón para separar las voces de reuniones anteriores.
- En Ajustes → Transcripción: interruptor de la separación de voces y descarga de sus modelos (35 MB, opcionales).

## [0.3.1] - 2026-12-04

### Cambiado

- El motor trabaja un 42 % menos: los borradores de las frases largas se actualizan cada 1,5 s en lugar de cada 0,7 s.

### Corregido

- Se descartan las frases fantasma en inglés («Yeah.», «Hey.», «Pop in the aid.») que aparecían en fragmentos muy cortos de reuniones en español.
- `notes.md` y `live-notes.md` terminan en salto de línea.

## [0.3.0] - 2026-12-04

### Añadido

- Menú del icono de la barra más completo: versión, estado con el tiempo de grabación, reuniones recientes, copiar las notas de la última reunión, abrir la carpeta, Ajustes… (⌘,) y Salir (⌘Q).
- Participantes de cada reunión, durante la grabación o después, para que las notas usen sus nombres.
- «Tu nombre» en Ajustes, para que las notas lo usen en lugar de «Yo».
- Sugerencias de instrucciones para la IA, que se añaden de un clic.

### Cambiado

- La transcripción en vivo ya no salta al final si has subido a leer: aparece «Ver lo último», como en un chat.
- El vocabulario se edita como etiquetas.
- Fuera la tarjeta de atajos de Ajustes; el pie de la ventana muestra los dos atajos.
- Las notas corrigen los errores de transcripción sin comentarlos.
- Los logs usan la hora local y resumen cada grabación y la generación de notas.

## [0.2.0] - 2026-12-04

### Añadido

- Cancelación de eco (AEC3 de WebRTC) cuando no se usan auriculares: lo que suena por los altavoces no se cuela como «Yo». El medidor «Yo» muestra solo tu voz.

### Cambiado

- Corte inteligente de frases en conversaciones con pocas pausas: se corta en pausas, sin partir palabras ni dejar trozos sueltos.

## [0.1.0] - 2026-12-04

Primera versión, no publicada.

### Añadido

- App de la barra de menús para macOS (Apple Silicon, 14.6 o posterior), sin icono en el Dock. Atajos Ctrl+⌥+N (ventana) y Ctrl+⌥+R (grabar).
- Captura del micrófono («Yo») y del audio del sistema («Otros») por separado, con dos WAV de seguridad.
- Transcripción en local con Parakeet v3 y Silero VAD: borrador en vivo y frase final en cada pausa. El modelo se descarga desde la app.
- Detección de eco por texto cuando no se usan auriculares.
- Notas con IA al terminar y, opcionalmente, en vivo. Proveedores: Claude Code, Claude por API, modelo local (Ollama, LM Studio) u otro servicio compatible con OpenAI (Gemini, OpenRouter, Groq, OpenAI). «Probar conexión» sin gastar tokens.
- Vocabulario para que la IA corrija nombres propios.
- Historial de reuniones con búsqueda, título editable, copiar notas, abrir la carpeta y borrar a la Papelera.
