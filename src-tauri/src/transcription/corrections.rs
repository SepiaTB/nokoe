//! Corrections the user writes for words the transcription keeps getting wrong
//! ("Ikker = Iker"), applied to the transcript itself: the vocabulary only helps the
//! AI fix the notes, so the transcript, Ask and the exports kept the wrong spelling.
//! One rule per line, `wrong = right` (also `→` or `->`). The wrong side matches
//! whole words, ignoring case; the right side is written as given.
//! The notes AI also suggests corrections (#4): `clean_suggestion` and
//! `worth_suggesting` keep the usable ones, and `with_rule` adds an applied one.

use crate::meetings::{one_line, Segment, SuggestedCorrection};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Corrections(Vec<(Vec<String>, String)>);

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

impl Corrections {
    /// Reads the rules, skipping lines that are not `wrong = right`.
    pub fn parse(text: &str) -> Self {
        let rules = text
            .lines()
            .filter_map(|line| {
                let (wrong, right) = ["→", "->", "="].iter().find_map(|sep| line.split_once(sep))?;
                let (wrong, right) = (words(wrong), right.trim());
                (!wrong.is_empty() && !right.is_empty()).then(|| (wrong, right.to_string()))
            })
            .collect();
        Self(rules)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The text with every rule applied, longest rules first, keeping the rest of it
    /// (punctuation and spacing) as it was.
    pub fn apply(&self, text: &str) -> String {
        if self.0.is_empty() {
            return text.to_string();
        }
        // The words of the text with where each one is.
        let mut spans: Vec<(usize, usize)> = Vec::new();
        let mut start = None;
        for (i, c) in text.char_indices() {
            let in_word = c.is_alphanumeric() || c == '\'' || c == '’';
            match (in_word, start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    spans.push((s, i));
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            spans.push((s, text.len()));
        }
        let lower: Vec<String> = spans.iter().map(|&(a, b)| text[a..b].to_lowercase()).collect();
        let mut rules: Vec<&(Vec<String>, String)> = self.0.iter().collect();
        rules.sort_by_key(|(wrong, _)| std::cmp::Reverse(wrong.len()));

        let mut out = String::with_capacity(text.len());
        let mut copied = 0;
        let mut i = 0;
        while i < spans.len() {
            let hit = rules.iter().find(|(wrong, _)| lower.get(i..i + wrong.len()) == Some(&wrong[..]));
            match hit {
                Some((wrong, right)) => {
                    let (from, to) = (spans[i].0, spans[i + wrong.len() - 1].1);
                    out.push_str(&text[copied..from]);
                    out.push_str(right);
                    copied = to;
                    i += wrong.len();
                }
                None => i += 1,
            }
        }
        out.push_str(&text[copied..]);
        out
    }

    /// Applies the rules to every sentence of a transcript.
    pub fn apply_all(&self, segments: &mut [crate::meetings::Segment]) {
        if self.0.is_empty() {
            return;
        }
        for s in segments {
            s.text = self.apply(&s.text);
        }
    }

    /// One rule, `wrong = right`, without going through a line of text. `None` if
    /// `wrong` has no word to match or `right` is empty, as `parse` skips them: a rule
    /// with no words would never end in `apply`.
    pub fn rule(wrong: &str, right: &str) -> Option<Self> {
        let wrong = words(wrong);
        let right = right.trim();
        (!wrong.is_empty() && !right.is_empty()).then(|| Self(vec![(wrong, right.to_string())]))
    }

    /// Whether a rule already fixes `wrong`: the same words, ignoring case.
    pub fn has_rule_for(&self, wrong: &str) -> bool {
        let wrong = words(wrong);
        self.0.iter().any(|(w, _)| *w == wrong)
    }
}

/// The most suggested corrections shown for one transcript (#4).
pub const MAX_SUGGESTIONS: usize = 10;

/// The most suggestions looked for in the transcript: each one goes through every
/// sentence, and the AI's answer could hold many.
const MAX_CHECKED: usize = 30;

/// The longest side of a suggested correction, in characters, as for the voice names
/// the AI suggests (D35).
const MAX_SUGGESTION_CHARS: usize = 60;

/// Whether `c` draws nothing or changes how the text around it is drawn: Unicode's
/// `Default_Ignorable_Code_Point` characters (joiners, direction marks, blank Hangul
/// letters, variation selectors, tags) and the interlinear annotation marks.
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}'
            | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}'
    )
}

/// A correction the AI suggests (#4), cleaned up as a rule the user can apply: both
/// sides on one line (`one_line`, S32) and at most 60 characters, the wrong side with
/// at least one word, no `=`, `→` or `->` on either side (they would split the rule's
/// line in Settings into another rule), no invisible character (the user approves what
/// they see, and hidden text would go into every transcript and to the AI), and the two
/// sides different once on one line. `None` if it cannot be a rule. A word that needs a
/// joiner (in Persian, for example) is refused too: it can be written in Settings.
pub fn clean_suggestion(wrong: &str, right: &str) -> Option<(String, String)> {
    let (wrong, right) = (one_line(wrong), one_line(right));
    let usable = |side: &str| {
        !side.is_empty()
            && side.chars().count() <= MAX_SUGGESTION_CHARS
            && !["=", "→", "->"].iter().any(|separator| side.contains(separator))
            && !side.chars().any(is_invisible)
    };
    (usable(&wrong) && usable(&right) && !words(&wrong).is_empty() && wrong != right).then_some((wrong, right))
}

/// The suggested corrections worth showing for a transcript (#4), in the order
/// given: each one would change at least one sentence (echoes aside, which are neither
/// shown nor sent to the AI), its wrong side is not a rule in `rules` (the corrections
/// in Settings) nor the same words as an earlier one, and there are at most
/// `MAX_SUGGESTIONS`. Only the first `MAX_CHECKED` are looked at.
pub fn worth_suggesting(suggested: Vec<(String, String)>, rules: &str, segments: &[Segment]) -> Vec<SuggestedCorrection> {
    let rules = Corrections::parse(rules);
    let mut kept: Vec<SuggestedCorrection> = Vec::new();
    for (wrong, right) in suggested.into_iter().take(MAX_CHECKED) {
        if kept.len() == MAX_SUGGESTIONS {
            break;
        }
        let Some(rule) = Corrections::rule(&wrong, &right) else {
            continue;
        };
        let changes = segments.iter().any(|s| !s.echo && rule.apply(&s.text) != s.text);
        let repeated = kept.iter().any(|k| words(&k.wrong) == words(&wrong));
        if changes && !repeated && !rules.has_rule_for(&wrong) {
            kept.push(SuggestedCorrection { wrong, right });
        }
    }
    kept
}

/// `rules` (the corrections in Settings) with `wrong = right` added on a line of its
/// own (#4), or as they are if a rule already fixes `wrong`: the user's own rule
/// stays.
pub fn with_rule(rules: &str, wrong: &str, right: &str) -> String {
    if Corrections::parse(rules).has_rule_for(wrong) {
        return rules.to_string();
    }
    let line = format!("{wrong} = {right}");
    match rules.trim_end() {
        "" => line,
        before => format!("{before}\n{line}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixes_whole_words_ignoring_case() {
        let c = Corrections::parse("Ikker = Iker\nparakit → Parakeet\nana lopes -> Ana López\n");
        assert_eq!(c.apply("Le paso la palabra a Ikker."), "Le paso la palabra a Iker.");
        assert_eq!(c.apply("Vale, PARAKIT, adelante"), "Vale, Parakeet, adelante");
        // Several words, and the longest rule first.
        assert_eq!(c.apply("Hoy presenta Ana Lopes el plan"), "Hoy presenta Ana López el plan");
        // Not inside other words.
        assert_eq!(c.apply("Ikkerno y parakits"), "Ikkerno y parakits");
    }

    #[test]
    fn ignores_lines_that_are_not_rules() {
        let c = Corrections::parse("solo una palabra\n = vacío\nnada =\n\nParakeet = Parakeet v3");
        assert_eq!(c.0.len(), 1);
        assert!(Corrections::parse("").is_empty());
        assert_eq!(Corrections::parse("").apply("Igual."), "Igual.");
    }

    #[test]
    fn keeps_spacing_and_punctuation() {
        let c = Corrections::parse("tauri = Tauri");
        assert_eq!(c.apply("  ¿usamos tauri?  sí, tauri.  "), "  ¿usamos Tauri?  sí, Tauri.  ");
    }

    #[test]
    fn a_suggestion_is_kept_only_if_it_can_be_a_rule() {
        let pair = |w: &str, r: &str| Some((w.to_string(), r.to_string()));
        assert_eq!(clean_suggestion(" Ikker ", "Iker"), pair("Ikker", "Iker"));
        // On one line (S32): a line break would make a rule of its own in Settings.
        assert_eq!(clean_suggestion("para\nkit", "Parake\u{2028}et"), pair("para kit", "Parake et"));
        // The 60 characters count the suggestion once on one line.
        assert_eq!(clean_suggestion(&format!("Ik{}ker", "\n".repeat(60)), "Iker"), pair("Ik ker", "Iker"));
        // Only the case changes: still a fix, since the rules match ignoring case.
        assert_eq!(clean_suggestion("parakeet", "Parakeet"), pair("parakeet", "Parakeet"));
        // 60 characters at most, counted as characters, not bytes.
        let sixty = "é".repeat(60);
        assert_eq!(clean_suggestion("Ikker", &sixty), pair("Ikker", &sixty));
        let long = "é".repeat(61);
        for (wrong, right) in [
            ("Ikker", "Ikker"),
            // The same once on one line.
            ("Ik ker", "Ik\nker"),
            ("", "Iker"),
            ("Ikker", " \n\t"),
            ("¿?", "Iker"),
            ("Ikker = Iker", "Iker"),
            ("Ikker", "Iker → Ana"),
            ("Ikker", "Iker -> Ana"),
            ("Ikker", "a=b"),
            (long.as_str(), "Iker"),
            ("Ikker", long.as_str()),
        ] {
            assert_eq!(clean_suggestion(wrong, right), None, "{wrong:?} = {right:?}");
        }
        // What the user approves is what they see: no character that is not drawn, or that
        // changes the order the others are drawn in.
        for hidden in [
            '\u{ad}', '\u{200b}', '\u{200d}', '\u{202e}', '\u{2066}', '\u{3164}', '\u{fe0f}', '\u{feff}', '\u{e0041}', '\u{e01ef}',
        ] {
            assert_eq!(clean_suggestion("Ikker", &format!("Iker{hidden}")), None, "{hidden:?}");
            assert_eq!(clean_suggestion(&format!("Ik{hidden}ker"), "Iker"), None, "{hidden:?}");
        }
        // Accents (also as a mark of their own), other alphabets and symbols are drawn.
        for right in ["Zoë", "Zoe\u{308}", "Gal·la", "Łukasz", "Иван", "דנה", "C++", "naïve 2.0"] {
            assert_eq!(clean_suggestion("Ikker", right), pair("Ikker", right));
        }
        // A rule needs a word to match and something to write.
        assert!(Corrections::rule("¿?", "Iker").is_none());
        assert!(Corrections::rule("Ikker", " ").is_none());
        assert_eq!(Corrections::rule("ikker", "Iker").unwrap().apply("Hola, IKKER."), "Hola, Iker.");
    }

    fn said(text: &str, echo: bool) -> Segment {
        Segment {
            id: "system-0".into(),
            channel: crate::audio::Channel::System,
            start_ms: 0,
            end_ms: 2_000,
            text: text.into(),
            echo,
            speaker: None,
        }
    }

    #[test]
    fn only_suggestions_that_change_the_transcript_are_shown() {
        let pair = |w: &str, r: &str| (w.to_string(), r.to_string());
        let segments = [
            said("Le paso la palabra a Ikker. Probamos parakit y Tauri.", false),
            // An echo of the system audio is neither shown nor sent to the AI.
            said("Se oye a Brais.", true),
        ];
        let kept = worth_suggesting(
            vec![
                pair("Ikker", "Iker"),
                pair("IKKER", "Iker"),       // the same words as the first one
                pair("parakit", "Parakeet"), // a rule already, written another way
                pair("tauri", "Tauri"),      // already written that way
                pair("Brais", "Bráis"),      // only in an echo
                pair("Lopes", "López"),      // not in the transcript
            ],
            "Parakit -> Parakeet v3",
            &segments,
        );
        assert_eq!(kept, vec![SuggestedCorrection { wrong: "Ikker".into(), right: "Iker".into() }]);

        // At most ten, counted once the others are left out.
        let many = said("uno dos tres cuatro cinco seis siete ocho nueve diez once doce", false);
        let mut suggested = vec![pair("cero", "CERO"), pair("trece", "TRECE")];
        suggested.extend(many.text.split(' ').map(|w| pair(w, &w.to_uppercase())));
        let kept = worth_suggesting(suggested, "", std::slice::from_ref(&many));
        assert_eq!(kept.len(), 10);
        assert_eq!((kept[0].wrong.as_str(), kept[9].wrong.as_str()), ("uno", "diez"));
        // Only the first 30 are looked for in the transcript.
        let mut late: Vec<_> = (0..30).map(|i| pair(&format!("nada{i}"), "x")).collect();
        late.push(pair("uno", "UNO"));
        assert!(worth_suggesting(late, "", std::slice::from_ref(&many)).is_empty());
    }

    #[test]
    fn an_applied_suggestion_is_added_on_a_line_of_its_own() {
        assert_eq!(with_rule("", "parakit", "Parakeet"), "parakit = Parakeet");
        assert_eq!(with_rule("  \n", "parakit", "Parakeet"), "parakit = Parakeet");
        assert_eq!(with_rule("Ikker = Iker", "parakit", "Parakeet"), "Ikker = Iker\nparakit = Parakeet");
        assert_eq!(with_rule("Ikker = Iker\n\n", "parakit", "Parakeet"), "Ikker = Iker\nparakit = Parakeet");
        // The user's own rule for the same words stays as it is.
        let own = "Ikker = Iker\nPARAKIT -> Parakeet v3";
        assert_eq!(with_rule(own, "parakit", "Parakeet"), own);
        // What is added reads back as the rule.
        let rules = Corrections::parse(&with_rule("Ikker = Iker", "ana lopes", "Ana López"));
        assert_eq!(rules.apply("Hoy presenta Ana Lopes."), "Hoy presenta Ana López.");
    }
}
