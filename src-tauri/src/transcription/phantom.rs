//! Phantom phrases: on very short fragments with noise, laughter or music, Parakeet
//! sometimes returns an English filler ("Yeah.", "Hey.", "I then", "Pop in the aid.")
//! in the middle of a Spanish meeting. See D30.
//!
//! A fragment is only dropped if it is very short, clearly English, and the rest of
//! the meeting is clearly in Spanish: nothing is touched in an English meeting.

use crate::meetings::Segment;

use super::echo::words;

/// Anything longer than this is no longer considered a stray fragment.
const MAX_PHANTOM_MS: u64 = 1_500;
const MAX_PHANTOM_WORDS: usize = 4;
/// Spanish function words needed to consider the meeting Spanish.
const MIN_SPANISH_HITS: usize = 10;

const SPANISH: &[&str] = &[
    "que", "de", "la", "el", "en", "y", "los", "las", "se", "no", "es", "lo", "un", "una", "por",
    "con", "para", "del", "al", "pero", "como", "mas", "ya", "muy", "esto", "eso",
];
/// Without "me", "oh", "i" and "so": they are words in Spanish or in the languages that
/// pass for it here ("Me parece bien.", "Oh, vale.", "I tant." in Catalan, "Non so." in
/// Italian), and one of these words is enough to discard a phrase.
const ENGLISH: &[&str] = &[
    "the", "and", "you", "it", "is", "to", "of", "in", "that", "then", "we", "this", "what",
    "yeah", "hey", "yes", "my",
];

fn count(words: &[String], list: &[&str]) -> usize {
    words.iter().filter(|w| list.contains(&w.as_str())).count()
}

/// Is the conversation (without echo) clearly in Spanish?
fn spanish_context(segments: &[Segment]) -> bool {
    let all: Vec<String> = segments.iter().filter(|s| !s.echo).flat_map(|s| words(&s.text)).collect();
    let es = count(&all, SPANISH);
    es >= MIN_SPANISH_HITS && es > 3 * count(&all, ENGLISH)
}

/// Is `segment` a short English fragment? (Without looking at the context.)
fn looks_like_english_filler(segment: &Segment) -> bool {
    let duration = segment.end_ms.saturating_sub(segment.start_ms);
    // Accents, ñ or inverted opening marks: it is Spanish.
    let ascii = !segment.text.chars().any(|c| "áéíóúüñÁÉÍÓÚÜÑ¿¡".contains(c));
    let w = words(&segment.text);
    duration < MAX_PHANTOM_MS
        && !w.is_empty()
        && w.len() <= MAX_PHANTOM_WORDS
        && ascii
        && count(&w, ENGLISH) > 0
        && count(&w, SPANISH) == 0
}

/// Should `segment` be dropped, given the meeting so far?
pub fn is_phantom(segment: &Segment, context: &[Segment]) -> bool {
    looks_like_english_filler(segment) && spanish_context(context)
}

/// IDs of the phantom phrases in a complete transcript (at the end, when the language
/// of the whole meeting is known).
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
        for text in ["Yeah.", "Hey.", "I then", "Pop in the aid.", "This gap.", "But you said that."] {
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

    /// Replies whose only "English" word is also one of their own language.
    #[test]
    fn short_replies_with_words_shared_with_english_are_kept() {
        let ctx = spanish_meeting();
        for text in ["Me parece bien.", "Me gusta.", "Me voy.", "Me da igual.", "Oh, vale.", "I tant.", "I ara?", "Non so."] {
            let mut all = spanish_meeting();
            all.push(seg("x", 1_200, text));
            assert!(!is_phantom(&seg("x", 1_200, text), &ctx), "{text}");
            assert!(phantom_ids(&all).is_empty(), "{text}");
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
