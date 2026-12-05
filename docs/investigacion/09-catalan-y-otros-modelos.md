# Catalán y selector de modelos de transcripción

Análisis para decidir (4 de diciembre de 2026). Pregunta: ¿podemos elegir otro modelo según el idioma o la potencia? En concreto, ¿hay algo para catalán?

## Parakeet no sabe catalán

Parakeet v3 cubre 25 idiomas europeos y el catalán no está entre ellos. Lo he comprobado con la voz catalana de macOS:

- **Dicho (Montse):** «Bon dia a tothom. Avui revisarem el pressupost del segon trimestre…»
- **Transcrito por Parakeet:** «Bon dia to Tom, a voi ravvisarem al prasu postal secondo trimestre…»

Para castellano e inglés va muy bien, que es lo que hemos probado.

## Qué modelos sí saben catalán

| Opción | Calidad en catalán | Local | Cómo encaja |
|---|---|---|---|
| **Whisper** (large-v3 o turbo), de OpenAI | Buena: el catalán está bien representado en sus datos | ✅ | `transcribe-rs` lo trae de dos formas, y las dos tienen pega (abajo) |
| Whisper ajustado para catalán ([projecte-aina](https://huggingface.co/projecte-aina), BSC) | Mejor | ✅ | Mismo motor que Whisper, con otro modelo |
| Canary 1B v2 (NVIDIA) | No incluye catalán | — | Descartado |
| Whisper en la nube (OpenAI, Groq) | Buena | ❌ | Fácil, pero el audio sale del Mac |

Las dos formas de usar Whisper en local con `transcribe-rs`:

1. **`whisper-cpp`** compila whisper.cpp, que **necesita `cmake`**. Choca con la regla de compilar sin herramientas extra; es la misma decisión que con la separación de voces, donde elegimos Rust puro.
2. **`whisperfile`**: ejecuta un binario de whisper ya compilado (un solo ejecutable, de llamafile) como proceso aparte. No hay que compilar nada, pero hay que descargar el ejecutable y el modelo: turbo, unos 800 MB; large-v3, unos 1,6 GB.

Whisper es más lento que Parakeet y, sin GPU, el borrador en vivo iría más justo. Para catalán podría bastar con transcribir por frases, sin borrador, o al terminar la reunión.

## Cómo quedaría un selector

El motor ya está detrás del trait `SpeechEngine`, así que añadir uno es localizado:

- **Ajustes → Transcripción → Modelo:** «Parakeet (rápido; castellano, inglés y 23 más)» o «Whisper (catalán y casi 100 idiomas; más lento)».
- Con Whisper aparece un **idioma**, que Whisper sí acepta. Así vuelve a tener sentido la pregunta del idioma, que con Parakeet no lo tenía.
- Cada modelo se descarga desde la app la primera vez, como ahora.

**Para decidir:**
- ¿Necesitamos catalán de verdad (reuniones en catalán)?
- Si sí, ¿`whisperfile` (sin compilar, más descargas) o `cmake` para whisper.cpp?

**Decidido (5 de diciembre, D40):** sí hace falta, para alguna reunión suelta. Se hará una sección de modelos como la de Handy (eliges tus idiomas y te propone modelos), con Whisper vía whisper.cpp y Metal, que necesita `cmake`. Funcionará en vivo, y una reunión ya grabada se podrá volver a transcribir con otro modelo.

**Comprobado (5 de diciembre, 0.10.0):** con Whisper Large v3 Turbo (q5_0) y el idioma en catalán, la frase de Montse de arriba sale exacta, «Bon dia a tothom. Avui revisarem el pressupost del segon trimestre.», en 1,2 s (`cargo test --test modelo_real -- --ignored`).
