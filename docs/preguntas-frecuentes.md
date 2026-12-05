# Preguntas frecuentes

## ¿Grabar con meeting-notes deja a Teams (o Meet, Zoom…) sin micrófono?

No. En macOS varias apps pueden usar el mismo micrófono a la vez: Core Audio lo comparte, y meeting-notes no lo pide en exclusiva. Teams sigue oyéndote mientras grabas. En Windows pasa lo mismo: `cpal` abre el micro en modo compartido de WASAPI.

Ojo con los **auriculares Bluetooth** (AirPods y similares): cuando cualquier app usa su micrófono, macOS los pasa a un modo de llamada con peor calidad de sonido. Si escuchas por Bluetooth pero hablas por otro micro (el del Mac o uno USB), elige ese otro como micrófono de entrada en Ajustes del Sistema → Sonido. Así meeting-notes no despierta el micro de los auriculares.

## ¿Necesito auriculares?

No. Sin auriculares, el micro capta lo que suena por los altavoces, pero la app lo cancela como una videollamada (D25). En las pruebas con un podcast por altavoces, no se coló nada como «Yo» y la voz propia se transcribió bien, también hablando por encima.

## ¿Sale el audio de mi Mac?

No. La transcripción se hace en local con Parakeet. A la IA de las notas solo se envía el texto, y solo si activas las notas. Con un modelo local (Ollama, LM Studio), no sale nada.

## ¿Cuánto ocupa?

Unos 220 MB por hora de reunión, casi todo el audio de los dos WAV. Ver [investigacion/10-espacio-en-disco.md](investigacion/10-espacio-en-disco.md).

## ¿Qué idiomas entiende?

Los 25 idiomas europeos de Parakeet v3, entre ellos castellano, inglés, francés, alemán, italiano y portugués. El catalán no: ver [investigacion/09-catalan-y-otros-modelos.md](investigacion/09-catalan-y-otros-modelos.md).

## ¿Y las reuniones en persona?

Graba con la app de notas de voz del móvil y pasa el fichero al Mac (AirDrop, iCloud…). En Reuniones, «Importar audio» lo transcribe como una reunión más: separa las voces, genera las notas y puedes preguntarle. Lee m4a (las notas de voz del iPhone), mp3, wav, flac y ogg. El formato Opus, que usan algunas grabadoras de Android, todavía no.

## ¿Por qué la versión de la app cambia tan a menudo?

Cada tanda de cambios sube la versión, aunque no se publique (D27). Así, la versión que sale abajo en la ventana dice si tienes abierta la última compilación.
