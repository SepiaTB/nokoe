# Pruebas manuales

Lo que no se puede comprobar con tests automáticos porque necesita permisos de macOS, audio real o una persona delante.

> Probado el 4 de diciembre de 2026 sin intervención del usuario: compilación, tests unitarios, pipeline VAD + Parakeet sobre un WAV en español (≈30× tiempo real), notas con `claude -p` y la interfaz con el núcleo simulado.
>
> **Sin probar todavía:** la captura real del micro y del audio del sistema (necesita aceptar los permisos), la descarga desde la app, la API de Anthropic con API key y Ollama.

## 1. Instalar y arrancar

**Opción A: modo desarrollo**

```bash
npm install
npm run tauri dev
```

En modo desarrollo, macOS atribuye los permisos a la app desde la que se lanza el comando (Terminal, iTerm…), no a meeting-notes.

**Opción B: app empaquetada** (recomendada para probar los permisos tal y como los verá un usuario)

```bash
npm run tauri build -- --bundles app
open src-tauri/target/release/bundle/macos/meeting-notes.app
```

- [ ] Aparece el icono de onda en la barra de menús y no hay icono en el Dock.
- [ ] Clic izquierdo en el icono muestra y oculta la ventana. Clic derecho abre el menú (Abrir / Empezar a grabar / Salir).
- [ ] Ctrl+⌥+N muestra y oculta la ventana.

- [ ] La ventana tiene barra lateral (Grabación, Reuniones, Ajustes, Acerca de) y abajo el modelo y la versión. Al estrecharla, la barra lateral se queda en iconos.
- [ ] **Abrir al iniciar sesión:** actívalo en Ajustes → General, cierra sesión y vuelve a entrar. La app aparece en la barra de menús sin abrir la ventana. Desactívalo y comprueba que ya no arranca sola.

## 2. Modelo

- [ ] La primera vez, la pestaña Grabación pide descargar el modelo (~670 MB) y muestra el progreso.
- [ ] Al terminar, el estado pasa a «Listo para grabar» en un par de segundos (carga de Parakeet).
- [ ] En los siguientes arranques no vuelve a pedir la descarga.

## 3. Permisos y captura

- [ ] Al pulsar «Empezar a grabar», macOS pide permiso para el **micrófono** y para **grabar el audio del sistema**. Acepta ambos.
- [ ] Si se deniega el audio del sistema, no hay error: el medidor «Otros» se queda a cero. Revisa Ajustes del Sistema → Privacidad y seguridad → Grabación de pantalla y audio del sistema.
- [ ] Con un vídeo de YouTube sonando, el medidor «Otros» se mueve y aparecen frases como «Otros».
- [ ] Hablando al micro, el medidor «Yo» se mueve y aparecen frases como «Yo».
- [ ] El borrador (en cursiva) aparece mientras se habla y se fija al hacer una pausa.

## 4. Reunión real

- [ ] Una llamada de Teams, Meet o Slack con **auriculares**: Yo y Otros se separan bien.
- [ ] Mientras meeting-notes graba, **Teams sigue oyéndote** (el micro se comparte, no se bloquea).
- [ ] La misma llamada **sin auriculares**: las frases de los demás no deberían salir como «Yo» (cancelación de eco). El medidor «Yo» casi no debería moverse cuando solo hablan los demás.
- [ ] **Sin auriculares, hablando por encima** de alguien o de un vídeo: tu frase sale como «Yo» y bien transcrita. Anota los casos en que falle.
- [ ] Ctrl+⌥+R empieza y para la grabación; en la barra aparece «● REC».
- [ ] Al parar, la reunión aparece en la pestaña Reuniones con su transcripción, y su carpeta tiene `mic.wav`, `system.wav`, `transcript.jsonl` y `meeting.json`.
- [ ] Salir con «Salir» o Cmd+Q durante una grabación la guarda correctamente.
- [ ] En Reuniones, el buscador encuentra la reunión por una palabra de la transcripción, con o sin tildes.
- [ ] «Borrar» pide confirmación («Sí, borrar») y la carpeta de la reunión aparece en la Papelera.

## 5. Notas con IA

- [ ] En Ajustes, activa el interruptor «Notas con IA». Los cambios se guardan solos («Guardado» arriba).
- [ ] **Claude Code:** la comprobación dice «Claude Code … instalado». Al parar se generan las notas y el título de la reunión cambia al que propone la IA.
- [ ] **Claude por API:** guarda la API key (se queda en el Llavero; compruébalo en Acceso a Llaveros buscando «com.meetingnotes.desktop»). La comprobación pasa a «Conectado» y el modelo se elige de la lista. Genera notas.
- [ ] **Modelo local:** con Ollama abierto y un modelo descargado, «Modelo local» → Ollama. Aparecen tus modelos en la lista. Con Ollama cerrado, la comprobación avisa de que no responde.
- [ ] **Otro servicio:** por ejemplo Gemini con una API key de Google AI Studio. Sin clave, la comprobación dice que falta.
- [ ] **Notas en vivo:** actívalas con un intervalo de 1 min y comprueba que aparecen durante la grabación.
- [ ] **Vocabulario:** añade nombres que se transcriban mal y regenera las notas.
- [ ] **Plantilla «Automática»:** con ella por defecto, las notas de una daily salen con la estructura de daily y el selector de la reunión dice «Automática (Daily o seguimiento)». Las notas no muestran la línea `<!-- plantilla: … -->`.
- [ ] **Plantillas propias:** en Ajustes, «Nueva a partir de» Daily → cambia el nombre y una sección → «Guardar plantilla». Aparece en el selector de una reunión; al regenerar con ella, las notas siguen tu estructura.
- [ ] **Exportar a una carpeta:** elige una carpeta en Ajustes → Exportar. Al generar las notas aparece «AAAA-MM-DD Título.md»; al cambiar el título de la reunión, el fichero cambia de nombre (no se queda el viejo).

## 6. Separación de voces

- [ ] En Ajustes → Transcripción, «Separar las voces de «Otros»» está activado y, si hace falta, descarga los modelos de voces (35 MB).
- [ ] En una llamada con dos o más personas, al parar, la transcripción de la reunión muestra «Persona 1», «Persona 2»… en lugar de «Otros», y cuadra con quién habló.
- [ ] En el detalle, «Voces» deja poner un nombre a cada persona; la transcripción lo usa al momento y las notas, al regenerarlas.
- [ ] Al generar las notas de una reunión con voces sin nombre, junto a algunas aparece «¿Nombre? ✓» con el que deduce la IA. Aceptarlo, descartarlo y «Aceptar los N nombres sugeridos» funcionan, y las notas no muestran la línea `<!-- voces: … -->`.

## 7. Importar audio

- [ ] Graba una nota de voz con el iPhone (o `say -v "Eddy (Español (España))" -o x.aiff "…"` y `afconvert -f m4af -d aac x.aiff x.m4a`) y pásala al Mac.
- [ ] En Reuniones, «Importar audio» → elige el fichero. Se ve «leyendo el audio» y luego «transcribiendo N %».
- [ ] Al terminar se abre la reunión, con la fecha de la grabación, la transcripción y, si están activadas, las voces separadas y las notas.
- [ ] Un fichero que no es audio da un error claro y no crea ninguna reunión.

## 8. Modelos y catalán

- [ ] En Modelos, añade «Català» a tus idiomas: aparece su columna, con «—» en Parakeet.
- [ ] Descarga Whisper Large v3 Turbo (574 MB) y pulsa «Usar». La barra inferior pasa a «Whisper Large v3 Turbo» cuando termina de cargar.
- [ ] Con «Idioma de la transcripción» en Català, graba un vídeo en catalán: se transcribe en catalán, en vivo, y no aparecen frases inventadas en los silencios.
- [ ] En una reunión ya grabada, «Volver a transcribir» con Whisper y Català: la transcripción cambia, se vuelven a separar las voces y queda `transcript.anterior.jsonl` en la carpeta.
- [ ] Vuelve a Parakeet. Borrar Whisper pide confirmación y no deja borrar el modelo en uso.

## 9. Qué anotar si algo falla

- Logs: `~/Library/Logs/com.meetingnotes.desktop/`, con la hora local. Al parar cada grabación hay una línea de resumen con las frases por canal, las marcadas como eco y el trabajo del motor. Si el porcentaje del tiempo de grabación que pasa calculando se acerca al 100 %, el motor va saturado y los borradores llegarán con retraso. Al generar las notas se anota el proveedor y cuánto tardó.
- Si la transcripción va desfasada o hay frases cortadas, anota la duración de la reunión y si había música o ruido.
- Los WAV de la carpeta de la reunión permiten reproducir el problema con el ejemplo `transcribe_wav`.
