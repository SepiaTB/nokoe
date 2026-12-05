//! Corrections the user writes for words the transcription keeps getting wrong
//! ("Ikker = Iker"), applied to the transcript itself: the vocabulary only helps the
//! AI fix the notes, so the transcript, Ask and the exports kept the wrong spelling.
//! One rule per line, `wrong = right` (also `→` or `->`). The wrong side matches
//! whole words, ignoring case; the right side is written as given.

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
}
