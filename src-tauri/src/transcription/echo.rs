//! Detección de eco sin auriculares.
//!
//! Si no se usan auriculares, el micrófono recoge lo que suena por los altavoces y la
//! frase de otra persona aparece dos veces: en «Otros» (sistema) y en «Yo» (micro).
//!
//! El micro suele captar solo un trozo de lo que suena (lo más bajo se pierde) y lo
//! transcribe con más errores. Por eso no se comparan frase con frase: se buscan las
//! palabras del segmento del micro, en orden, dentro del texto de todos los segmentos
//! del sistema que se solapan con él en el tiempo. Ver D20 en `docs/decisiones.md`.

use crate::audio::Channel;
use crate::meetings::{fold, Segment};

/// Margen de tiempo para considerar que dos segmentos se solapan.
const TIME_TOLERANCE_MS: u64 = 1_500;
/// Parecido mínimo para frases normales.
const MIN_SCORE: f64 = 0.6;
/// Con menos palabras que esto («sí», «vale, perfecto»…) hace falta casi el mismo
/// texto, para no confundir una respuesta propia con el eco.
const SHORT_WORDS: usize = 4;
const MIN_SCORE_SHORT: f64 = 0.85;
/// Dos palabras con este parecido de letras («fresa» y «presa») cuentan como medio
/// acierto.
const SIMILAR_WORD: f64 = 0.7;

/// Palabras en minúsculas y sin tildes.
pub fn words(text: &str) -> Vec<String> {
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Cuánto se parece `needle` al tramo seguido de `haystack` que mejor encaja, de 0 a 1.
///
/// Es la distancia de edición por palabras de `needle` contra cualquier tramo de
/// `haystack` (alineamiento semiglobal: empezar y acabar en cualquier punto no cuesta
/// nada), dividida entre las palabras de `needle`. Las palabras parecidas cuestan la
/// mitad que las distintas.
pub fn contained_similarity(needle: &[String], haystack: &[String]) -> f64 {
    if needle.is_empty() || haystack.is_empty() {
        return 0.0;
    }
    // prev[j]: coste de alinear las palabras de `needle` vistas hasta ahora acabando
    // en la palabra j de `haystack`. La fila inicial es 0: se puede empezar en
    // cualquier sitio.
    let mut prev = vec![0.0_f64; haystack.len() + 1];
    for (i, w) in needle.iter().enumerate() {
        let mut cur = vec![0.0_f64; haystack.len() + 1];
        cur[0] = (i + 1) as f64;
        for j in 1..=haystack.len() {
            let replace = prev[j - 1] + word_cost(w, &haystack[j - 1]);
            let missing_in_haystack = prev[j] + 1.0;
            let missing_in_needle = cur[j - 1] + 1.0;
            cur[j] = replace.min(missing_in_haystack).min(missing_in_needle);
        }
        prev = cur;
    }
    let best = prev.iter().copied().fold(f64::INFINITY, f64::min);
    (1.0 - best / needle.len() as f64).max(0.0)
}

fn word_cost(a: &str, b: &str) -> f64 {
    if a == b {
        0.0
    } else if strsim::normalized_levenshtein(a, b) >= SIMILAR_WORD {
        0.5
    } else {
        1.0
    }
}

fn overlaps(a: &Segment, b: &Segment) -> bool {
    a.start_ms <= b.end_ms + TIME_TOLERANCE_MS && b.start_ms <= a.end_ms + TIME_TOLERANCE_MS
}

/// ¿Es `mic` el eco de lo que sonaba por el sistema?
///
/// Se compara con el texto de los segmentos del sistema que se solapan con él, unidos
/// en orden: el micro puede captar solo un trozo de una frase larga o juntar dos.
pub fn is_echo<'a>(mic: &Segment, system: impl IntoIterator<Item = &'a Segment>) -> bool {
    let mut around: Vec<&Segment> = system
        .into_iter()
        .filter(|s| s.channel == Channel::System && overlaps(mic, s))
        .collect();
    if around.is_empty() {
        return false;
    }
    around.sort_by_key(|s| s.start_ms);
    let reference: Vec<String> = around.iter().flat_map(|s| words(&s.text)).collect();
    let mic_words = words(&mic.text);
    let min = if mic_words.len() < SHORT_WORDS {
        MIN_SCORE_SHORT
    } else {
        MIN_SCORE
    };
    contained_similarity(&mic_words, &reference) >= min
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(channel: Channel, start: u64, end: u64, text: &str) -> Segment {
        Segment {
            id: format!("{}-{start}", channel.as_str()),
            channel,
            start_ms: start,
            end_ms: end,
            text: text.to_string(),
            echo: false,
            speaker: None,
        }
    }

    fn w(text: &str) -> Vec<String> {
        words(text)
    }

    #[test]
    fn words_ignore_case_accents_and_punctuation() {
        assert_eq!(w("¿Qué tal, Ángel?"), ["que", "tal", "angel"]);
    }

    #[test]
    fn contained_similarity_finds_a_fragment() {
        let haystack = w("uno dos tres cuatro cinco seis siete");
        assert_eq!(contained_similarity(&w("tres cuatro cinco"), &haystack), 1.0);
        // Falta una palabra en medio: 1 de 3.
        let s = contained_similarity(&w("tres cinco seis"), &haystack);
        assert!((s - 2.0 / 3.0).abs() < 1e-9, "{s}");
        assert_eq!(contained_similarity(&w("ocho nueve"), &haystack), 0.0);
    }

    #[test]
    fn similar_words_count_as_half() {
        let s = contained_similarity(&w("presa confirmar"), &w("fresa confirmar"));
        assert!((s - 0.75).abs() < 1e-9, "{s}");
    }

    #[test]
    fn identical_overlapping_is_echo() {
        let sys = seg(Channel::System, 1_000, 4_000, "Vale, entonces lo cerramos el jueves.");
        let mic = seg(Channel::Mic, 1_100, 4_100, "vale entonces lo cerramos el jueves");
        assert!(is_echo(&mic, [&sys]));
    }

    #[test]
    fn slightly_different_transcription_is_echo() {
        let sys = seg(Channel::System, 0, 5_000, "Necesitamos revisar el presupuesto del segundo trimestre");
        let mic = seg(Channel::Mic, 200, 5_200, "necesitamos revisar el presupuesto de segundo trimestre");
        assert!(is_echo(&mic, [&sys]));
    }

    /// Caso de la primera prueba real: una frase larga del sistema (18 s) y el micro
    /// solo capta la parte central, con errores. La comparación frase a frase anterior
    /// dividía las palabras en común entre las de la frase más larga, no llegaba a 0,6 y
    /// no se marcaba.
    #[test]
    fn fragment_of_a_long_system_segment_is_echo() {
        let sys = seg(
            Channel::System,
            4_000,
            22_000,
            "Vale, repaso los puntos: el lunes cerramos el presupuesto, el martes revisamos \
             el diseño con el cliente, el miércoles hacemos la demo interna y el jueves \
             enviamos la propuesta final. ¿Alguien tiene dudas? Si no, seguimos.",
        );
        let mic = seg(
            Channel::Mic,
            10_000,
            19_000,
            "Cerramos el presupuesto, el martes revisamos el diseño con el cliente, el \
             miércoles hacemos la demo interna y el jueves en vía mos la propuesta, vale.",
        );
        assert!(is_echo(&mic, [&sys]));
    }

    #[test]
    fn mic_spanning_two_system_segments_is_echo() {
        let a = seg(Channel::System, 0, 3_000, "Primero revisamos las cifras del trimestre.");
        let b = seg(Channel::System, 3_400, 6_000, "Después hablamos del equipo nuevo.");
        let mic = seg(
            Channel::Mic,
            500,
            6_100,
            "revisamos las cifras del trimestre después hablamos del equipo nuevo",
        );
        assert!(is_echo(&mic, [&b, &a]));
    }

    #[test]
    fn far_apart_is_not_echo() {
        let sys = seg(Channel::System, 0, 2_000, "Hola a todos");
        let mic = seg(Channel::Mic, 30_000, 32_000, "Hola a todos");
        assert!(!is_echo(&mic, [&sys]));
    }

    #[test]
    fn different_text_is_not_echo() {
        let sys = seg(Channel::System, 0, 3_000, "¿Qué opinas del diseño nuevo?");
        let mic = seg(Channel::Mic, 3_100, 6_000, "Me parece bien, aunque cambiaría los colores");
        assert!(!is_echo(&mic, [&sys]));
    }

    #[test]
    fn short_reply_needs_near_identical_text() {
        let sys = seg(Channel::System, 0, 1_000, "Sí, claro");
        let mic = seg(Channel::Mic, 500, 1_500, "Sí, vale");
        assert!(!is_echo(&mic, [&sys]));
    }

    /// Hablar por encima de alguien: tu frase comparte palabras sueltas con la suya
    /// («sí», «el», «lo»…), pero no un tramo seguido.
    #[test]
    fn own_speech_over_a_long_system_segment_is_not_echo() {
        let sys = seg(
            Channel::System,
            0,
            15_000,
            "Sí, el informe lo tenemos casi listo, falta revisar el apartado de costes y \
             lo enviamos el viernes, vale, y si hace falta lo comentamos en la próxima.",
        );
        assert!(!is_echo(&seg(Channel::Mic, 4_000, 5_000, "Vale, sí"), [&sys]));
        assert!(!is_echo(
            &seg(Channel::Mic, 6_000, 9_000, "Sí, yo el lunes lo miro con el equipo de diseño"),
            [&sys]
        ));
    }

    #[test]
    fn mic_segments_are_ignored_as_reference() {
        let other_mic = seg(Channel::Mic, 0, 3_000, "vale entonces lo cerramos el jueves");
        let mic = seg(Channel::Mic, 100, 3_100, "vale entonces lo cerramos el jueves");
        assert!(!is_echo(&mic, [&other_mic]));
    }
}
