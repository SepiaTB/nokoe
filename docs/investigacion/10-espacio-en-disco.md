# Espacio en disco

Análisis para decidir (4 de diciembre de 2026). Pregunta: ¿ocupan mucho los audios y textos? ¿Hay que plantear una limpieza?

## Cuánto ocupa

Medido con las grabaciones reales:

| Qué | Tamaño |
|---|---|
| Audio: dos WAV a 16 kHz y 16 bits (micro + sistema) | **~220 MB por hora de reunión** (70 MB en 19 min) |
| Transcripción, notas y metadatos | unos 50 KB por hora: despreciable |
| Modelos (una vez) | 670 MB |

Con una hora de reuniones al día salen unos **4–5 GB al mes**, casi todo audio. No es urgente, pero en un año son 50 GB: conviene ofrecer limpieza.

El audio solo hace falta para volver a procesar una reunión (otra transcripción, la separación de voces) o para escucharla. Las notas y la transcripción, que es lo que se usa, ocupan muy poco.

## Opciones

| Opción | Ahorro | Riesgo | Decisión |
|---|---|---|---|
| **Ver cuánto ocupa** y **borrar el audio a mano** (de una reunión o de las de más de N días), mandándolo a la Papelera | Lo que se borre | Ninguno: es manual y se puede recuperar de la Papelera | No hace falta decidir: va a pendientes |
| Borrar el audio automáticamente pasados N días | Todo el audio antiguo | Perder audio que luego quieras reprocesar | Para decidir: ¿activado por defecto? ¿cuántos días? |
| Comprimir a FLAC al terminar (sin pérdida) | ~50 % | Ninguno en calidad | Para decidir. Hay codificador en Rust puro (`flacenc`) |
| Comprimir a Opus (con pérdida, muy pequeño) | ~90 % | Algo de calidad; necesita `libopus` (C) | Para decidir |

**Hecho (D34):** ver el espacio y borrar el audio a mano.

**Recomendación:** de momento, ver el espacio y borrar el audio a mano. Cuando haya meses de uso, decidir entre borrar automáticamente y comprimir.

**Decidido (5 de diciembre):** se queda a mano (D34). Se revisará cuando haya un par de meses de uso.
