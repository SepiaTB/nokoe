//! Echo detection without headphones.
//!
//! Without headphones, the microphone picks up what plays through the speakers and
//! another person's phrase shows up twice: in "Others" (system) and in "Me" (mic).
//!
//! The mic usually catches only part of what plays (the quietest bits get lost) and
//! transcribes it with more errors. So phrases are not compared one to one: the words
//! of the mic segment are searched for, in order, inside the text of all the system
//! segments that overlap it in time. Phrases of a few words are the exception: a "no" is
//! in almost any long text, so they are only compared with a phrase as short as they are,
//! playing at that very moment. See D20 in `docs/decisions.md`.

use crate::audio::Channel;
use crate::meetings::{fold, Segment};

/// Time margin for considering that two segments overlap.
const TIME_TOLERANCE_MS: u64 = 1_500;
/// Minimum similarity for normal phrases.
const MIN_SCORE: f64 = 0.6;
/// With fewer words than this ("sí", "vale, perfecto"...) nearly the same text is
/// needed, in a system segment that is also this short, so that your own reply isn't
/// mistaken for echo.
const SHORT_WORDS: usize = 4;
const MIN_SCORE_SHORT: f64 = 0.85;
/// Two words with this letter similarity ("fresa" and "presa") count as half a
/// match.
const SIMILAR_WORD: f64 = 0.7;

/// Words in lowercase and without accents.
pub fn words(text: &str) -> Vec<String> {
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// How similar `needle` is to the best-matching contiguous stretch of `haystack`, from
/// 0 to 1.
///
/// It is the word-level edit distance of `needle` against any stretch of `haystack`
/// (semi-global alignment: starting and ending anywhere costs nothing), divided by the
/// number of words in `needle`. Similar words cost half as much as different ones.
pub fn contained_similarity(needle: &[String], haystack: &[String]) -> f64 {
    if needle.is_empty() || haystack.is_empty() {
        return 0.0;
    }
    // prev[j]: cost of aligning the words of `needle` seen so far, ending at word j
    // of `haystack`. The initial row is 0: it can start anywhere.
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

/// Is `mic` the echo of what was playing through the system?
///
/// It is compared with the text of the system segments that overlap it, joined in
/// order: the mic may catch only part of a long phrase, or merge two. A phrase of a few
/// words has its own rule, `is_short_echo`.
pub fn is_echo<'a>(mic: &Segment, system: impl IntoIterator<Item = &'a Segment>) -> bool {
    let mic_words = words(&mic.text);
    if mic_words.len() < SHORT_WORDS {
        return system.into_iter().any(|s| is_short_echo(mic, &mic_words, s));
    }
    let mut around: Vec<&Segment> = system
        .into_iter()
        .filter(|s| s.channel == Channel::System && overlaps(mic, s))
        .collect();
    if around.is_empty() {
        return false;
    }
    around.sort_by_key(|s| s.start_ms);
    let reference: Vec<String> = around.iter().flat_map(|s| words(&s.text)).collect();
    contained_similarity(&mic_words, &reference) >= MIN_SCORE
}

/// Is `mic`, a phrase of fewer than `SHORT_WORDS` words, the echo of `system`?
///
/// Its words alone say little: they turn up by chance in any long text, and a reply often
/// repeats a word of the question ("¿El jueves, no?" - "No."). So the system segment must
/// be as short, and must be playing halfway through the phrase: an echo sounds at the same
/// time as the original, and a reply comes after it.
fn is_short_echo(mic: &Segment, mic_words: &[String], system: &Segment) -> bool {
    let middle = mic.start_ms + mic.end_ms.saturating_sub(mic.start_ms) / 2;
    if system.channel != Channel::System || !(system.start_ms..=system.end_ms).contains(&middle) {
        return false;
    }
    let said = words(&system.text);
    said.len() < SHORT_WORDS && contained_similarity(mic_words, &said) >= MIN_SCORE_SHORT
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
        // A word is missing in the middle: 1 of 3.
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

    /// Case from the first real test: a long system phrase (18 s) of which the mic only
    /// catches the middle part, with errors. The previous phrase-by-phrase comparison
    /// divided the shared words by those of the longer phrase, didn't reach 0.6 and
    /// didn't mark it.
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

    /// The reply comes after the question, and repeats a word of it.
    #[test]
    fn short_reply_with_a_word_of_the_question_is_not_echo() {
        for (question, reply) in [
            ("¿Lo cerramos el jueves, no?", "No."),
            ("¿Te va bien, sí o no?", "Sí."),
            ("Si te va bien, lo dejamos así.", "Sí."),
            ("¿Lo cerramos el jueves, no?", "El jueves."),
            // As short as the reply: only the time tells them apart.
            ("¿El jueves, no?", "No."),
            ("Vale.", "Vale."),
        ] {
            let sys = seg(Channel::System, 0, 3_000, question);
            // The segments nearly touch: each one has some silence around the voice.
            let mic = seg(Channel::Mic, 2_800, 3_600, reply);
            assert!(!is_echo(&mic, [&sys]), "{question} {reply}");
        }
    }

    /// "Vale", "sí" while the other person keeps talking, and says that word at some point.
    #[test]
    fn short_word_over_a_long_system_segment_is_not_echo() {
        let sys = seg(
            Channel::System,
            0,
            12_000,
            "No, el informe está casi listo, vale, falta el apartado de costes y si hace falta lo vemos.",
        );
        for text in ["Vale.", "Sí.", "No."] {
            assert!(!is_echo(&seg(Channel::Mic, 5_000, 5_800, text), [&sys]), "{text}");
        }
    }

    #[test]
    fn short_phrase_playing_at_the_same_time_is_echo() {
        let sys = seg(Channel::System, 1_000, 1_900, "Vale, perfecto.");
        assert!(is_echo(&seg(Channel::Mic, 1_100, 2_000, "vale perfecto"), [&sys]));
        // The mic only catches part of it.
        assert!(is_echo(&seg(Channel::Mic, 1_300, 2_000, "Perfecto."), [&sys]));
    }

    /// Talking over someone: your phrase shares loose words with theirs ("sí", "el",
    /// "lo"...), but not a contiguous stretch.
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
