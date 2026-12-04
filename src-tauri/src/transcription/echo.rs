//! Detección de eco sin auriculares.
//!
//! Si no se usan auriculares, el micrófono recoge lo que suena por los altavoces y la
//! frase de otra persona aparece dos veces: en «Otros» (sistema) y en «Yo» (micro).
//! Marcamos como eco el segmento del micro cuando se solapa en el tiempo con uno del
//! sistema y el texto es muy parecido.

use crate::meetings::Segment;

/// Margen de tiempo para considerar que dos segmentos se solapan.
const TIME_TOLERANCE_MS: u64 = 1_500;
/// Similitud mínima para frases normales.
const MIN_SIMILARITY: f64 = 0.6;
/// Similitud mínima para frases muy cortas (más fáciles de confundir).
const MIN_SIMILARITY_SHORT: f64 = 0.85;

/// Normaliza a palabras en minúsculas sin puntuación.
pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

/// Similitud entre dos textos (0..1): el máximo entre la distancia de edición
/// normalizada y la proporción de palabras comunes.
pub fn similarity(a: &str, b: &str) -> f64 {
    let wa = words(a);
    let wb = words(b);
    if wa.is_empty() || wb.is_empty() {
        return 0.0;
    }
    let lev = strsim::normalized_levenshtein(&wa.join(" "), &wb.join(" "));

    let mut remaining = wb.clone();
    let mut common = 0usize;
    for w in &wa {
        if let Some(pos) = remaining.iter().position(|x| x == w) {
            remaining.swap_remove(pos);
            common += 1;
        }
    }
    let overlap = common as f64 / wa.len().max(wb.len()) as f64;
    lev.max(overlap)
}

fn overlaps(a: &Segment, b: &Segment) -> bool {
    a.start_ms <= b.end_ms + TIME_TOLERANCE_MS && b.start_ms <= a.end_ms + TIME_TOLERANCE_MS
}

/// ¿Es `mic` un eco de `system`?
pub fn is_echo(mic: &Segment, system: &Segment) -> bool {
    if !overlaps(mic, system) {
        return false;
    }
    let min = if words(&mic.text).len() < 4 {
        MIN_SIMILARITY_SHORT
    } else {
        MIN_SIMILARITY
    };
    similarity(&mic.text, &system.text) >= min
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Channel;

    fn seg(channel: Channel, start: u64, end: u64, text: &str) -> Segment {
        Segment {
            id: format!("{}-{start}", channel.as_str()),
            channel,
            start_ms: start,
            end_ms: end,
            text: text.to_string(),
            echo: false,
        }
    }

    #[test]
    fn identical_overlapping_is_echo() {
        let sys = seg(Channel::System, 1_000, 4_000, "Vale, entonces lo cerramos el jueves.");
        let mic = seg(Channel::Mic, 1_100, 4_100, "vale entonces lo cerramos el jueves");
        assert!(is_echo(&mic, &sys));
    }

    #[test]
    fn slightly_different_transcription_is_echo() {
        let sys = seg(Channel::System, 0, 5_000, "Necesitamos revisar el presupuesto del segundo trimestre");
        let mic = seg(Channel::Mic, 200, 5_200, "necesitamos revisar el presupuesto de segundo trimestre");
        assert!(is_echo(&mic, &sys));
    }

    #[test]
    fn far_apart_is_not_echo() {
        let sys = seg(Channel::System, 0, 2_000, "Hola a todos");
        let mic = seg(Channel::Mic, 30_000, 32_000, "Hola a todos");
        assert!(!is_echo(&mic, &sys));
    }

    #[test]
    fn different_text_is_not_echo() {
        let sys = seg(Channel::System, 0, 3_000, "¿Qué opinas del diseño nuevo?");
        let mic = seg(Channel::Mic, 3_100, 6_000, "Me parece bien, aunque cambiaría los colores");
        assert!(!is_echo(&mic, &sys));
    }

    #[test]
    fn short_reply_needs_near_identical_text() {
        let sys = seg(Channel::System, 0, 1_000, "Sí, claro");
        let mic = seg(Channel::Mic, 500, 1_500, "Sí, vale");
        assert!(!is_echo(&mic, &sys));
    }
}
