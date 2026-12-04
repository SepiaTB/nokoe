//! Frases fantasma: en fragmentos muy cortos con ruido, risas o música, Parakeet a
//! veces devuelve una muletilla en inglés («Yeah.», «Hey.», «I then», «Pop in the
//! aid.») en mitad de una reunión en español. Ver D30.
//!
//! Solo se descarta un fragmento si es muy corto, claramente inglés y el resto de la
//! reunión está claramente en español: en una reunión en inglés no se toca nada.

use crate::meetings::Segment;

use super::echo::words;

/// Más largo que esto ya no se considera un fragmento suelto.
const MAX_PHANTOM_MS: u64 = 1_500;
const MAX_PHANTOM_WORDS: usize = 4;
/// Palabras funcionales del español necesarias para dar la reunión por española.
const MIN_SPANISH_HITS: usize = 10;

const SPANISH: &[&str] = &[
    "que", "de", "la", "el", "en", "y", "los", "las", "se", "no", "es", "lo", "un", "una", "por",
    "con", "para", "del", "al", "pero", "como", "mas", "ya", "muy", "esto", "eso",
];
const ENGLISH: &[&str] = &[
    "the", "and", "you", "i", "it", "is", "to", "of", "in", "that", "then", "so", "we", "this",
    "what", "yeah", "hey", "yes", "oh", "my", "me",
];

fn count(words: &[String], list: &[&str]) -> usize {
    words.iter().filter(|w| list.contains(&w.as_str())).count()
}

/// ¿La conversación (sin eco) está claramente en español?
fn spanish_context(segments: &[Segment]) -> bool {
    let all: Vec<String> = segments.iter().filter(|s| !s.echo).flat_map(|s| words(&s.text)).collect();
    let es = count(&all, SPANISH);
    es >= MIN_SPANISH_HITS && es > 3 * count(&all, ENGLISH)
}

/// ¿Es `segment` un fragmento corto en inglés? (Sin mirar el contexto.)
fn looks_like_english_filler(segment: &Segment) -> bool {
    let duration = segment.end_ms.saturating_sub(segment.start_ms);
    // Tildes, eñes o signos de apertura: es español.
    let ascii = !segment.text.chars().any(|c| "áéíóúüñÁÉÍÓÚÜÑ¿¡".contains(c));
    let w = words(&segment.text);
    duration < MAX_PHANTOM_MS
        && !w.is_empty()
        && w.len() <= MAX_PHANTOM_WORDS
        && ascii
        && count(&w, ENGLISH) > 0
        && count(&w, SPANISH) == 0
}

/// ¿Hay que descartar `segment`, dado lo que se lleva de reunión?
pub fn is_phantom(segment: &Segment, context: &[Segment]) -> bool {
    looks_like_english_filler(segment) && spanish_context(context)
}

/// Identificadores de las frases fantasma de una transcripción completa (al terminar,
/// cuando ya se sabe el idioma de toda la reunión).
pub fn phantom_ids(segments: &[Segment]) -> Vec<String> {
    if !spanish_context(segments) {
        return Vec::new();
    }
    segments
        .iter()
        .filter(|s| !s.echo && looks_like_english_filler(s))
        .map(|s| s.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Channel;

    fn seg(id: &str, ms: u64, text: &str) -> Segment {
        Segment {
            id: id.into(),
            channel: Channel::System,
            start_ms: 0,
            end_ms: ms,
            text: text.into(),
            echo: false,
            speaker: None,
        }
    }

    fn spanish_meeting() -> Vec<Segment> {
        vec![
            seg("s1", 9_000, "Bueno, la idea es que el presupuesto se cierre el jueves y que no haya sorpresas."),
            seg("s2", 8_000, "Sí, pero para eso hace falta que lo revise el equipo de diseño con el cliente."),
        ]
    }

    #[test]
    fn short_english_fillers_in_a_spanish_meeting_are_phantoms() {
        let ctx = spanish_meeting();
        for text in ["Yeah.", "Hey.", "I then", "Pop in the aid."] {
            assert!(is_phantom(&seg("x", 900, text), &ctx), "{text}");
        }
    }

    #[test]
    fn short_spanish_phrases_are_kept() {
        let ctx = spanish_meeting();
        for text in ["Si no.", "Eh.", "Siempre", "Tonto.", "Hoy en día.", "¿Sí?", "Okay."] {
            assert!(!is_phantom(&seg("x", 900, text), &ctx), "{text}");
        }
    }

    #[test]
    fn longer_english_is_kept() {
        assert!(!is_phantom(&seg("x", 2_500, "Yeah, I think so."), &spanish_meeting()));
        assert!(!is_phantom(&seg("x", 1_000, "I think that is it"), &spanish_meeting()));
    }

    #[test]
    fn english_meetings_are_left_alone() {
        let ctx = vec![seg("e", 9_000, "So the idea is that we close the budget on Thursday and then we review it.")];
        assert!(!is_phantom(&seg("x", 800, "Yeah."), &ctx));
        assert!(phantom_ids(&ctx).is_empty());
    }

    #[test]
    fn final_pass_finds_phantoms_said_before_the_language_was_clear() {
        let mut all = vec![seg("p", 800, "Pop in the aid.")];
        all.extend(spanish_meeting());
        assert_eq!(phantom_ids(&all), ["p"]);
    }
}
