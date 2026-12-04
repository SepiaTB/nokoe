# Cambios

Los cambios de cada versión de meeting-notes. Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y versiones [SemVer](https://semver.org/lang/es/).

Antes de un release, lo que hay en «Sin publicar» pasa a una sección `## [X.Y.Z] - AAAA-MM-DD`: el workflow de release la usa como notas. Ver [docs/compilar-y-publicar.md](docs/compilar-y-publicar.md).

## [Sin publicar]

Todavía no hay ninguna versión publicada. Lo que tendrá la primera:

### Añadido

- App de la barra de menús para macOS (Apple Silicon, 14.6 o posterior), sin icono en el Dock. Atajos Ctrl+⌥+N (ventana) y Ctrl+⌥+R (grabar).
- Captura del micrófono («Yo») y del audio del sistema («Otros») por separado, con dos WAV de seguridad.
- Transcripción en local con Parakeet v3 y Silero VAD: borrador en vivo y frase final en cada pausa. El modelo se descarga desde la app.
- Cancelación de eco (AEC3 de WebRTC) cuando no se usan auriculares: lo que suena por los altavoces no se cuela como «Yo».
- Corte inteligente de frases en conversaciones con pocas pausas, sin partir palabras.
- Notas con IA al terminar y, opcionalmente, en vivo. Proveedores: Claude Code, Claude por API, modelo local (Ollama, LM Studio) u otro servicio compatible con OpenAI (Gemini, OpenRouter, Groq, OpenAI). «Probar conexión» sin gastar tokens.
- Vocabulario para que la IA corrija nombres propios.
- Historial de reuniones con búsqueda, título editable, copiar notas, abrir la carpeta y borrar a la Papelera.
