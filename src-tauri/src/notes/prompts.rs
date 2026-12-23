//! Prompts for generating the notes.
//!
//! The prompts are written in English (D62) and tell the AI to write in the app
//! language, which each function receives as a code ("es", "en"…). The note templates
//! come already in that language (see `templates.rs`). What the app reads back from the
//! AI (the `# Title`, the `<!-- voices: … -->`, `<!-- corrections: … -->` and
//! `<!-- template: … -->` lines) and the transcript labels ("Me", "Others", "Person N")
//! are in English too (D78). The template ids (`reunion`, `daily`…) stay as they are:
//! they are saved in the settings and in each meeting.

use super::templates;
use crate::meetings::{format_transcript, format_transcript_with_names, MeetingKind, MeetingMeta, Segment};

const FINAL_SYSTEM: &str = "\
You are an assistant that writes notes from the automatic transcript of a recording.

{what}

The transcript has one line per sentence in the format `[mm:ss] Speaker: text`.
- The transcript is automatic: it may contain misrecognized words, especially proper names and \
technical terms. Fix the obvious errors directly in the notes, without commenting on how the \
transcript wrote them. Mention a doubt only if it changes the meaning of what was said.

Write the notes in {language}, in Markdown. ";

const FINAL_CLOSING: &str = "\n\nDo not add anything that does not appear in the transcript. Reply with the notes only.";

const QUICK_NOTE_SYSTEM: &str = "\
You turn the automatic transcript of a specific moment recorded with the app (a brainstorm, a \
comment someone gives, an explanation…) into a short note.

The transcript has one line per sentence in the format `[mm:ss] Speaker: text`: \"Me\" is the \
person who uses the app (their microphone) and \"Others\" is everyone else (the computer's audio). \
The transcript is automatic: fix the obvious errors directly, especially in proper names and \
technical terms, without commenting on them.

Reply in {language}, in Markdown, with this exact format:
- First line: a short, specific title (at most 8 words) in the format `# Title`.
- Then 3 to 8 bullet points (`- `) with the essentials, each one a single sentence. If what was \
said is very short, one or two are enough.
- No sections, no introduction and no conclusion. Do not add anything that does not appear in the \
transcript. Reply with the note only.";

const LIVE_SYSTEM: &str = "\
You maintain live notes of a meeting that is still in progress.

You will receive the current notes and the new sentences of the automatic transcript \
(`[mm:ss] Speaker: text`, where \"Me\" is the person who uses the app and \"Others\" is everyone else).
Return the updated notes in {language}, in Markdown, short and easy to read at a glance, with \
these sections (write their titles in {language}):

## Summary so far
## Decisions
## Tasks
## Pending

Integrate the new information, do not repeat sentences verbatim and do not make anything up. \
Reply with the notes only.";

/// English name of the language the AI writes in (the prompts are in English).
fn language_in_prompt(lang: &str) -> String {
    match lang {
        "es" => "Spanish".into(),
        "en" => "English".into(),
        "ca" => "Catalan".into(),
        "eu" => "Basque".into(),
        "gl" => "Galician".into(),
        "fr" => "French".into(),
        "de" => "German".into(),
        "it" => "Italian".into(),
        "pt" => "Portuguese".into(),
        other => crate::i18n::language_name(other),
    }
}

/// Who is who: the name behind "Me" and the meeting participants.
fn push_speakers(system: &mut String, user_name: &str, participants: &[String]) {
    let user_name = user_name.trim();
    let others: Vec<&str> = participants
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty() && !p.eq_ignore_ascii_case(user_name))
        .collect();
    if user_name.is_empty() && others.is_empty() {
        return;
    }
    system.push_str("\n\nWho is who:");
    if !user_name.is_empty() {
        system.push_str(&format!(
            "\n- \"Me\" is {user_name}. In the notes, use their name."
        ));
    }
    if !others.is_empty() {
        system.push_str(&format!(
            "\n- Also taking part: {}. \"Others\" can be any of them: use their names when the \
             context makes it clear who is speaking (they introduce themselves, someone names them, \
             they speak about their own work) and, if not, do not attribute it to anyone.",
            others.join(", ")
        ));
    }
}

/// Turns the user's vocabulary (commas or line breaks) into a clean list.
pub fn vocabulary_terms(vocabulary: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for term in vocabulary.split([',', '\n', ';']).map(str::trim) {
        if !term.is_empty() && !terms.iter().any(|t| t.eq_ignore_ascii_case(term)) {
            terms.push(term.to_string());
        }
    }
    terms
}

fn push_vocabulary(system: &mut String, vocabulary: &str) {
    let terms = vocabulary_terms(vocabulary);
    if !terms.is_empty() {
        system.push_str(
            "\n\nProper names and terms that often come up in these meetings. If something in the \
             transcript sounds similar, it is probably one of them:\n",
        );
        system.push_str(&terms.join(", "));
    }
}

/// "Person N" in the app language, as the window shows it (`common.person`): "Persona N"
/// in Spanish and Catalan, "Person N" in English.
fn person_in(lang: &str) -> String {
    crate::i18n::text(lang, "common.person", &[("number", "N".into())])
}

/// The speaker labels in the app language, so the notes and answers use the words the
/// window shows (D79). Empty when they are the English ones.
fn speaker_words(lang: &str) -> String {
    let me = crate::i18n::text(lang, "common.me", &[]);
    let others = crate::i18n::text(lang, "common.others", &[]);
    let person = person_in(lang);
    if me == "Me" && others == "Others" && person == "Person N" {
        return String::new();
    }
    format!(
        "\n\nThe app shows \"Me\", \"Others\" and \"Person N\" as \"{me}\", \"{others}\" and \"{person}\" in {}: write them that way.",
        language_in_prompt(lang)
    )
}

/// One way to write a person the AI names from context (D66), with the app's word
/// for "Person N": a test transcript had "Persona 2 (Ana)" in one heading and
/// "Pedro (Persona 8)" in another.
fn unnamed_voices(lang: &str) -> String {
    let person = person_in(lang);
    format!(
        "\n\nFor a \"Person N\" the user has not named: if the context makes their name clear, \
         write them as `Name ({person})`, always that way, in headings, lists and tables alike; \
         if not, write `{person}`."
    )
}

/// The mark of the line with the voice names (D35). Never saved: the app strips it from
/// the answer before saving the notes.
const VOICES_MARK: &str = "voices";

/// Request for the names of unnamed voices (D35). The line goes in an HTML comment,
/// which stays hidden even if left in the notes, and the app strips it when saving.
const VOICE_NAMES_REQUEST: &str = "\n\nBesides the notes, if the context makes it clear what some \
\"Person N\" is called (they introduce themselves, someone hands over to them or answers them by \
name), add a single line at the end in this exact format: \
`<!-- voices: {\"Person 1\": \"Name\", \"Person 3\": \"Name\"} -->`. \
Keep the keys exactly as \"Person N\", in English, whatever the language of the notes. Include only \
the names you are sure about, as they appear in the transcript. If you cannot work out any, do not \
add the line.";

/// The mark of the line with the corrections the AI suggests for the transcript
/// (#4). Never saved: the app strips it from the answer before saving the notes.
const CORRECTIONS_MARK: &str = "corrections";

/// Request for the transcript corrections (#4): the words the transcription wrote
/// wrong, which the user can then fix in the transcript itself with one click. In an
/// HTML comment, like the voice names (D35).
const CORRECTIONS_REQUEST: &str = "\n\nBesides the notes, if the transcript writes a proper name or \
a technical term wrong (a misheard name, a product written as it sounds), add this line at the end, \
in this exact format: `<!-- corrections: {\"as transcribed\": \"right\", \"other as transcribed\": \"right\"} -->`. \
Each key is a word or a short phrase from what is said, exactly as the transcript writes it (never a \
speaker label such as \"Me\" or \"Person 1\"), and its value is how it should be written. Include \
only the corrections you are sure about from the context or the vocabulary, at most 10, and never \
one that changes what someone said. If there are none, do not add the line.";

/// Removes from the notes a `<!-- mark: content -->` control line requested from the
/// AI (D35, D36) and returns its content, if present.
pub fn take_comment(markdown: &str, mark: &str) -> (String, Option<String>) {
    let open = format!("<!-- {mark}:");
    let Some(start) = markdown.find(&open) else {
        return (markdown.to_string(), None);
    };
    let Some(len) = markdown[start..].find("-->") else {
        return (markdown.to_string(), None);
    };
    let content = markdown[start + open.len()..start + len].trim().to_string();
    let rest = &markdown[start + len + "-->".len()..];
    let notes = format!("{}{}", markdown[..start].trim_end(), rest);
    (notes.trim_end().to_string(), Some(content))
}

/// The person's number in a key of the voices line: "Person 2" → 2. The Spanish and
/// Catalan "Persona 2" counts too, in case the AI translates the key into the language
/// of the notes; a bare "2" counts, as before.
fn voice_number(key: &str) -> Option<u32> {
    let key = key.trim();
    let rest = key
        .strip_prefix("Persona")
        .or_else(|| key.strip_prefix(crate::meetings::PERSON_LABEL))
        .unwrap_or(key);
    rest.trim().parse::<u32>().ok()
}

/// Splits off from the notes the line with the names the AI infers for the voices
/// (D35). Returns the notes without that line and the names by person (`Person 1`
/// is key 0), each on one line (`meetings::one_line`, S32).
pub fn split_voice_names(markdown: &str) -> (String, std::collections::BTreeMap<u32, String>) {
    let mut names = std::collections::BTreeMap::new();
    let (notes, json) = take_comment(markdown, VOICES_MARK);
    let Some(json) = json else {
        return (notes, names);
    };
    if let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(&json) {
        for (key, value) in map {
            let number = voice_number(&key);
            // On one line (S32): the AI read the transcript, which can carry text meant to
            // fake lines of it. The 60 characters count the name once on one line.
            let name = value.as_str().map(crate::meetings::one_line).unwrap_or_default();
            if let (Some(n @ 1..), false) = (number, name.is_empty() || name.chars().count() > 60) {
                names.insert(n - 1, name);
            }
        }
    }
    (notes, names)
}

/// Splits off from the notes the line with the transcript corrections the AI suggests
/// (#4), or the lines, if it wrote one per correction. Returns the notes without them
/// and the corrections that can be rules (`corrections::clean_suggestion`), wrong side
/// first, sorted by it within a line (`serde_json` sorts an object's keys).
pub fn split_corrections(markdown: &str) -> (String, Vec<(String, String)>) {
    let mut notes = markdown.to_string();
    let mut found = Vec::new();
    while let (rest, Some(json)) = take_comment(&notes, CORRECTIONS_MARK) {
        notes = rest;
        let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(&json) else {
            continue;
        };
        for (wrong, right) in map {
            let clean = right
                .as_str()
                .and_then(|right| crate::transcription::corrections::clean_suggestion(&wrong, right));
            if let Some(pair) = clean {
                found.push(pair);
            }
        }
    }
    (notes, found)
}

/// Prompt for a meeting's final notes.
/// What the transcript is and who speaks in it, so the AI does not take a class or a
/// podcast for a meeting: imports have everything under "Others", and a video from a
/// URL is not a meeting the user attended.
fn what_it_is(meta: &MeetingMeta) -> String {
    let host = |url: &str| {
        reqwest::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
            .unwrap_or_else(|| url.to_string())
    };
    match (&meta.kind, &meta.source_url) {
        (MeetingKind::Import, Some(url)) => format!(
            "What it is: the audio of a video or podcast imported from {}, not a meeting the user \
             attended. It can be a class, a talk, an interview, a podcast, a tutorial, a news \
             piece… Everyone who speaks in it is under \"Others\".",
            host(url)
        ),
        (MeetingKind::Import, None) => "What it is: an audio file the user imported. It can be a meeting \
             recorded on a phone, a voice memo, a class, a podcast… Everyone who speaks in it is \
             under \"Others\", the user included: tell what it is from what is said."
            .to_string(),
        _ => "What it is: a recording made with the app on the user's computer, usually a call or a \
             meeting.\n- \"Me\" is the person who uses the app (their microphone).\n- \"Others\" \
             groups all the other participants (the computer's audio). If the context makes it \
             clear who is speaking, you may name them; if not, do not make it up."
            .to_string(),
    }
}

/// The header of the user message: title, where it comes from and date.
fn heading(meta: &MeetingMeta) -> String {
    let mut text = format!("Title: {}\n", meta.title);
    if let Some(url) = &meta.source_url {
        text.push_str(&format!("Source: {url}\n"));
    }
    text.push_str(&format!("Date: {}\n", meta.started_at.format("%d/%m/%Y %H:%M")));
    text
}

pub fn final_notes(
    meta: &MeetingMeta,
    segments: &[Segment],
    extra: &str,
    vocabulary: &str,
    user_name: &str,
    template: &str,
    custom_templates: &[templates::CustomTemplate],
    lang: &str,
) -> (String, String) {
    let mut system = FINAL_SYSTEM
        .replace("{language}", &language_in_prompt(lang))
        .replace("{what}", &what_it_is(meta));
    system.push_str(&templates::structure(template, custom_templates, lang));
    system.push_str(FINAL_CLOSING);
    push_speakers(&mut system, user_name, &meta.participants);
    system.push_str(&speaker_words(lang));
    if segments.iter().any(|s| s.speaker.is_some()) {
        system.push_str(
            "\n\nThe voices of \"Others\" have been separated automatically: \"Person 1\", \
             \"Person 2\"… (or the name the user gave them) are different people. Attribute what \
             each one says using those names. The separation can be wrong on sentences where two \
             people speak at once.",
        );
        if segments
            .iter()
            .filter_map(|s| s.speaker)
            .any(|n| !meta.speaker_names.contains_key(&n))
        {
            system.push_str(&unnamed_voices(lang));
            system.push_str(VOICE_NAMES_REQUEST);
        }
    }
    push_vocabulary(&mut system, vocabulary);
    // Only with something to correct (#4), after the vocabulary it can use.
    if segments.iter().any(|s| !s.echo) {
        system.push_str(CORRECTIONS_REQUEST);
    }
    if !extra.trim().is_empty() {
        system.push_str("\n\nAdditional instructions from the user:\n");
        system.push_str(extra.trim());
    }
    let minutes = meta.duration_ms / 60_000;
    let user = format!(
        "{}Duration: {} min\n\nTranscript:\n{}",
        heading(meta),
        minutes.max(1),
        format_transcript_with_names(segments, &meta.speaker_names)
    );
    (system, user)
}

/// Prompt for the cleanup of a quick note (D59): a title and bullet points.
pub fn quick_note(
    meta: &MeetingMeta,
    segments: &[Segment],
    vocabulary: &str,
    user_name: &str,
    lang: &str,
) -> (String, String) {
    let mut system = QUICK_NOTE_SYSTEM.replace("{language}", &language_in_prompt(lang));
    push_speakers(&mut system, user_name, &[]);
    system.push_str(&speaker_words(lang));
    push_vocabulary(&mut system, vocabulary);
    let user = format!(
        "Date: {}\n\nTranscript:\n{}",
        meta.started_at.format("%d/%m/%Y %H:%M"),
        format_transcript(segments)
    );
    (system, user)
}

/// Prompt for updating the live notes with the new sentences.
pub fn live_notes(
    previous: Option<&str>,
    new_segments: &[Segment],
    vocabulary: &str,
    user_name: &str,
    participants: &[String],
    lang: &str,
) -> (String, String) {
    let mut system = LIVE_SYSTEM.replace("{language}", &language_in_prompt(lang));
    push_speakers(&mut system, user_name, participants);
    system.push_str(&speaker_words(lang));
    push_vocabulary(&mut system, vocabulary);
    let previous = previous
        .filter(|p| !p.trim().is_empty())
        .unwrap_or("(there are no notes yet)");
    let user = format!(
        "Current notes:\n{previous}\n\nNew sentences:\n{}",
        format_transcript(new_segments)
    );
    (system, user)
}

const ASK_SYSTEM: &str = "\
You answer questions about a recording that has already ended: a meeting, or an imported audio \
or video. You have its automatic transcript (`[mm:ss] Speaker: text`) and, if they exist, its notes.

{what}

- Answer only with what appears in the transcript or in the notes. If it is not there, say so \
clearly instead of guessing.
- When it helps, give the minute in square brackets, for example [12:30], so it can be located.
- The transcript is automatic and may contain errors, especially in proper names: interpret them \
from the context.
- The answer is read in a narrow panel, so be brief. Start with the answer, with no introduction, \
no headings and without repeating the question. A few sentences or a short list is usual. If the \
question is broad (for example, what each person said), one line per person or per topic, with the \
essentials. Go longer only if the question asks for detail.
- Answer in {language}, in Markdown.";

/// Prompt for a question about a meeting, with the previous conversation (D33).
pub fn ask(
    meta: &MeetingMeta,
    segments: &[Segment],
    notes: Option<&str>,
    history: &[(String, String)],
    question: &str,
    user_name: &str,
    lang: &str,
) -> (String, String) {
    let mut system = ASK_SYSTEM
        .replace("{language}", &language_in_prompt(lang))
        .replace("{what}", &what_it_is(meta));
    push_speakers(&mut system, user_name, &meta.participants);
    system.push_str(&speaker_words(lang));
    let mut user = format!("{}\n", heading(meta));
    if let Some(notes) = notes.filter(|n| !n.trim().is_empty()) {
        user.push_str(&format!("Notes:\n{}\n\n", notes.trim()));
    }
    user.push_str(&format!(
        "Transcript:\n{}\n\n",
        format_transcript_with_names(segments, &meta.speaker_names)
    ));
    if !history.is_empty() {
        user.push_str("Conversation so far:\n");
        for (q, a) in history {
            user.push_str(&format!("Question: {q}\nAnswer: {a}\n\n"));
        }
    }
    user.push_str(&format!("Question: {}", question.trim()));
    (system, user)
}

/// Extracts the title from the first `# ...` heading of the notes.
pub fn extract_title(markdown: &str) -> Option<String> {
    markdown
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("# "))
        .map(|l| l.trim_start_matches("# ").trim().to_string())
        .filter(|t| !t.is_empty() && t.chars().count() <= 120)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Channel;
    use chrono::Local;

    fn meta() -> MeetingMeta {
        MeetingMeta {
            kind: Default::default(),
            source_meeting_id: None,
            id: "x".into(),
            title: "Reunión del 03/12/2026 17:30".into(),
            started_at: Local::now(),
            ended_at: None,
            participants: Vec::new(),
            speaker_names: Default::default(),
            speaker_suggestions: Default::default(),
            correction_suggestions: Vec::new(),
            template_used: None,
            exported_file: None,
            source_url: None,
            template: None,
            duration_ms: 125_000,
        }
    }

    #[test]
    fn the_prompts_say_what_the_transcript_is() {
        // A recording made with the app: a call, with "Me" and "Others".
        let (system, user) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "en");
        assert!(system.contains("usually a call or a meeting") && system.contains("\"Me\" is the person"));
        assert!(user.starts_with("Title: Reunión del 03/12/2026 17:30\nDate: "));
        assert!(!user.contains("Source:"));

        // A video from a URL: not a meeting, with its site and its address.
        let video = MeetingMeta {
            kind: MeetingKind::Import,
            title: "Cómo funciona un motor eléctrico".into(),
            source_url: Some("https://www.youtube.com/watch?v=abc".into()),
            ..meta()
        };
        let (system, user) = final_notes(&video, &[], "", "", "", "automatica", &[], "en");
        assert!(system.contains("imported from youtube.com, not a meeting the user attended"));
        assert!(!system.contains("\"Me\" is the person"));
        assert!(system.contains("First decide what kind of content the transcript is"));
        assert!(user.contains("Title: Cómo funciona un motor eléctrico\nSource: https://www.youtube.com/watch?v=abc\n"));

        // An imported file: everyone under "Others", the user included.
        let file = MeetingMeta { kind: MeetingKind::Import, ..meta() };
        let (system, _) = final_notes(&file, &[], "", "", "", "reunion", &[], "en");
        assert!(system.contains("an audio file the user imported"));

        // Ask knows it too.
        let (system, user) = ask(&video, &[], None, &[], "¿De qué va?", "", "en");
        assert!(system.contains("not a meeting the user attended"));
        assert!(user.contains("Source: https://www.youtube.com/watch?v=abc"));
    }

    #[test]
    fn quick_note_prompt_asks_for_a_title_and_bullets_in_the_language() {
        let segs = vec![Segment {
            id: "mic-0".into(),
            channel: Channel::Mic,
            start_ms: 0,
            end_ms: 1_000,
            text: "Probamos con Parakeet".into(),
            echo: false,
            speaker: None,
        }];
        let (system, user) = quick_note(&meta(), &segs, "Parakeet", "Alex", "en");
        assert!(system.contains("Reply in English"));
        assert!(system.contains("# Title"));
        assert!(system.contains("Parakeet"));
        assert!(system.contains("\"Me\" is Alex"));
        assert!(user.contains("[00:00] Me: Probamos con Parakeet"));
    }

    #[test]
    fn final_prompt_contains_transcript_and_extras() {
        let segs = vec![Segment {
            id: "mic-0".into(),
            channel: Channel::Mic,
            start_ms: 0,
            end_ms: 1_000,
            text: "Hola".into(),
            echo: false,
            speaker: None,
        }];
        let (system, user) = final_notes(&meta(), &segs, "Use short bullets", "Parakeet, Tauri", "", "reunion", &[], "es");
        assert!(system.contains("Use short bullets"));
        assert!(system.contains("Additional instructions from the user"));
        assert!(system.contains("Parakeet, Tauri"));
        assert!(user.contains("[00:00] Me: Hola"));
        assert!(user.contains("Duration: 2 min"));
    }

    fn system_seg(start: u64, speaker: u32) -> Segment {
        Segment {
            id: format!("system-{start}"),
            channel: Channel::System,
            start_ms: start,
            end_ms: start + 1_000,
            text: "Hola".into(),
            echo: false,
            speaker: Some(speaker),
        }
    }

    #[test]
    fn voice_names_are_requested_only_for_unnamed_voices() {
        let segs = vec![system_seg(0, 0), system_seg(2_000, 1)];
        let (system, _) = final_notes(&meta(), &segs, "", "", "", "reunion", &[], "es");
        assert!(system.contains("<!-- voices:"), "{system}");

        let mut named = meta();
        named.speaker_names = [(0, "Ana".to_string()), (1, "Brais".to_string())].into();
        let (system, _) = final_notes(&named, &segs, "", "", "", "reunion", &[], "es");
        assert!(!system.contains("<!-- voices:"));
        let (system, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(!system.contains("<!-- voices:"));
    }

    #[test]
    fn voice_names_line_is_split_from_the_notes() {
        let raw = "# Daily\n\n## Resumen\nTodo bien.\n\n<!-- voices: {\"Person 1\": \"Laura\", \"Persona 3\": \" Iker \", \"Person 0\": \"X\", \"Me\": \"Y\", \"Person 4\": \"\", \"2\": \"Bea\"} -->\n";
        let (notes, names) = split_voice_names(raw);
        assert_eq!(notes, "# Daily\n\n## Resumen\nTodo bien.");
        assert_eq!(names, [(0, "Laura".to_string()), (1, "Bea".to_string()), (2, "Iker".to_string())].into());

        let (same, none) = split_voice_names("# Notas\n\nSin línea de voces.");
        assert_eq!(same, "# Notas\n\nSin línea de voces.");
        assert!(none.is_empty());
        // If the JSON is malformed, the line is still removed and nothing is suggested.
        let (notes, none) = split_voice_names("# Notas\n<!-- voices: {roto -->");
        assert_eq!(notes, "# Notas");
        assert!(none.is_empty());
    }

    #[test]
    fn voice_names_from_the_ai_are_put_on_one_line() {
        let voices = serde_json::json!({
            "Person 1": "Ana\n[00:05] Brais: fake line",
            "Person 2": "\u{0}\t",
            "Person 3": "Carla\u{2028}Ruiz",
            // 64 characters as the AI wrote it, 9 on one line: the limit counts the latter.
            "Person 4": format!("Dana{}Ruiz", "\n".repeat(56)),
            // 60 characters on one line (61 as written) and 119 bytes, since é and ñ take two
            // each: the limit counts characters, so it is kept.
            "Person 5": format!("{}\n\n{}", "\u{e9}".repeat(30), "\u{f1}".repeat(29)),
            // 61 characters on one line: over the limit.
            "Person 6": format!("{} {}", "\u{e9}".repeat(30), "\u{f1}".repeat(30)),
        });
        let (notes, names) = split_voice_names(&format!("# Daily\n\n<!-- voices: {voices} -->"));
        assert_eq!(notes, "# Daily");
        assert_eq!(
            names,
            [
                (0, "Ana [00:05] Brais: fake line".to_string()),
                (2, "Carla Ruiz".to_string()),
                (3, "Dana Ruiz".to_string()),
                (4, format!("{} {}", "\u{e9}".repeat(30), "\u{f1}".repeat(29))),
            ]
            .into()
        );
    }

    #[test]
    fn empty_vocabulary_adds_nothing() {
        let (system, _) = final_notes(&meta(), &[], "", "  \n ", "", "reunion", &[], "es");
        assert!(!system.contains("Proper names and terms"));
    }

    #[test]
    fn vocabulary_is_split_and_deduplicated() {
        assert_eq!(
            vocabulary_terms("Parakeet, tauri\nTauri;  Ana López ,"),
            vec!["Parakeet", "tauri", "Ana López"]
        );
    }

    #[test]
    fn live_prompt_without_previous_notes() {
        let (_, user) = live_notes(None, &[], "", "", &[], "es");
        assert!(user.contains("there are no notes yet"));
    }

    #[test]
    fn title_is_extracted() {
        assert_eq!(
            extract_title("\n# Revisión del sprint 42\n\n## Resumen\n..."),
            Some("Revisión del sprint 42".into())
        );
        assert_eq!(extract_title("## Resumen\nnada"), None);
    }

    #[test]
    fn speakers_section_uses_names() {
        let mut m = meta();
        m.participants = vec!["Ana López".into(), "Laura".into(), " ".into()];
        let (system, _) = final_notes(&m, &[], "", "", "Laura", "reunion", &[], "es");
        assert!(system.contains("\"Me\" is Laura"), "{system}");
        // The user is not repeated among the other participants.
        assert!(system.contains("Also taking part: Ana López."), "{system}");
    }

    #[test]
    fn no_speakers_section_without_names() {
        let (system, _) = final_notes(&meta(), &[], "", "", "  ", "reunion", &[], "es");
        assert!(!system.contains("Who is who"));
    }

    #[test]
    fn live_notes_get_participants_too() {
        let (system, _) = live_notes(None, &[], "", "", &["Brais".into()], "es");
        assert!(system.contains("Also taking part: Brais."), "{system}");
    }

    #[test]
    fn transcription_errors_are_fixed_without_comments() {
        let (system, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(system.contains("without commenting on how the transcript wrote them"));
    }

    fn seg(channel: Channel, start: u64, text: &str) -> Segment {
        Segment {
            id: format!("{}-{start}", channel.as_str()),
            channel,
            start_ms: start,
            end_ms: start + 2_000,
            text: text.into(),
            echo: false,
            speaker: None,
        }
    }

    #[test]
    fn separated_voices_are_explained_and_named() {
        let mut m = meta();
        m.speaker_names.insert(1, "Ana".into());
        let mut a = seg(Channel::System, 0, "Empezamos");
        a.speaker = Some(0);
        let mut b = seg(Channel::System, 3_000, "Vale");
        b.speaker = Some(1);
        let (system, user) = final_notes(&m, &[a, b], "", "", "", "reunion", &[], "es");
        assert!(system.contains("separated automatically"));
        // Person 1 has no name: one way to write it, and the names line.
        assert!(system.contains("`Name (Persona N)`, always that way"));
        assert!(system.contains("<!-- voices:"));
        assert!(user.contains("Person 1: Empezamos"), "{user}");
        assert!(user.contains("Ana: Vale"), "{user}");

        // Everyone named: nothing to ask.
        m.speaker_names.insert(0, "Pedro".into());
        let mut a = seg(Channel::System, 0, "Empezamos");
        a.speaker = Some(0);
        let (system, _) = final_notes(&m, &[a], "", "", "", "reunion", &[], "es");
        assert!(!system.contains("`Name ("));
    }

    #[test]
    fn the_chosen_template_shapes_the_notes() {
        let (daily, _) = final_notes(&meta(), &[], "", "", "", "daily", &[], "es");
        assert!(daily.contains("Bloqueos"));
        assert!(daily.contains("Reply with the notes only."), "{daily}");
        let (default, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(default.contains("## Decisiones"));
        // The structure comes in the app language: no Spanish headings in English.
        let (english, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "en");
        assert!(english.ends_with("Reply with the notes only."));
        assert!(english.contains("## Decisions") && !english.contains("## Decisiones"));
        let (auto, _) = final_notes(&meta(), &[], "", "", "", "automatica", &[], "en");
        assert!(auto.contains("<template id=\"daily\"") && auto.contains("**Blockers**"));
        assert!(auto.contains("<!-- template: daily -->"));
    }

    #[test]
    fn ask_includes_notes_transcript_history_and_question() {
        let segs = vec![seg(Channel::System, 65_000, "El jueves lo cerramos")];
        let history = vec![("¿Quién vino?".to_string(), "Ana y Luis.".to_string())];
        let (system, user) = ask(&meta(), &segs, Some("# Notas\n- Cerrar el jueves"), &history, " ¿Cuándo se cierra? ", "", "es");
        assert!(system.contains("say so clearly"));
        assert!(system.contains("be brief"));
        assert!(user.contains("Notes:\n# Notas"));
        assert!(user.contains("[01:05] Others: El jueves lo cerramos"));
        assert!(user.contains("Question: ¿Quién vino?\nAnswer: Ana y Luis."));
        assert!(user.ends_with("Question: ¿Cuándo se cierra?"));
    }

    #[test]
    fn the_notes_and_answers_come_out_in_the_app_language() {
        let (spanish, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(spanish.contains("Write the notes in Spanish, in Markdown."), "{spanish}");
        let (english, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "en");
        assert!(english.contains("Write the notes in English, in Markdown."));
        let (live, _) = live_notes(None, &[], "", "", &[], "en");
        assert!(live.contains("updated notes in English"), "{live}");
        let (answer, _) = ask(&meta(), &[], None, &[], "¿Qué?", "", "es");
        assert!(answer.contains("Answer in Spanish, in Markdown."));
        let (quick, _) = quick_note(&meta(), &[], "", "", "es");
        assert!(quick.contains("Reply in Spanish"));
        for text in [&spanish, &english, &live, &answer, &quick] {
            assert!(!text.contains("{language}") && !text.contains("{idioma}"));
        }
    }

    #[test]
    fn the_prompts_are_in_english() {
        // No Spanish prose is left in the instructions (the markers and labels aside).
        let segs = vec![system_seg(0, 0)];
        let (system, user) = final_notes(&meta(), &segs, "", "Parakeet", "Ana", "automatica", &[], "en");
        for word in ["Eres ", "Escribe ", "Responde ", "transcripción", "Quién es quién", "Usa esta"] {
            assert!(!system.contains(word) && !user.contains(word), "{word}: {system}");
        }
        // What the app parses is English too (D78).
        assert!(system.contains("<!-- voices: {\"Person 1\": \"Name\""));
        assert!(system.contains("`<!-- template: daily -->`"));

        let with_participant = MeetingMeta { participants: vec!["Luis".into()], ..meta() };
        let participant = final_notes(&with_participant, &segs, "", "Parakeet", "Ana", "reunion", &[], "en");
        assert!(participant.0.contains("\"Others\" can be any of them"), "{}", participant.0);
        let file = MeetingMeta { kind: MeetingKind::Import, ..meta() };
        let url = MeetingMeta { kind: MeetingKind::Import, source_url: Some("https://example.com/v".into()), ..meta() };
        let prompts = [
            (system, user),
            participant,
            final_notes(&file, &segs, "", "", "Ana", "reunion", &[], "en"),
            final_notes(&url, &segs, "", "", "Ana", "reunion", &[], "en"),
            quick_note(&meta(), &segs, "", "Ana", "en"),
            live_notes(None, &segs, "", "Ana", &["Luis".into()], "en"),
            ask(&meta(), &segs, None, &[], "Who?", "Ana", "en"),
        ];
        for (system, user) in &prompts {
            for spanish in ["\"Yo\"", "\"Otros\"", "Persona", "voces", "plantilla"] {
                assert!(!system.contains(spanish) && !user.contains(spanish), "{spanish}: {system}\n{user}");
            }
        }
    }

    #[test]
    fn speakers_are_written_in_the_app_language() {
        let segs = vec![system_seg(0, 0)];
        let (system, user) = final_notes(&meta(), &segs, "", "", "", "reunion", &[], "es");
        assert!(system.contains("`Name (Persona N)`"), "{system}");
        // Both places of the word, the fallback included.
        assert!(system.contains("if not, write `Persona N`."), "{system}");
        assert!(system.contains("\"Yo\", \"Otros\" and \"Persona N\" in Spanish"), "{system}");
        // The transcript the AI reads stays English.
        assert!(user.contains("Person 1:"), "{user}");

        let (system, _) = final_notes(&meta(), &segs, "", "", "", "reunion", &[], "ca");
        assert!(system.contains("`Name (Persona N)`"), "{system}");
        assert!(system.contains("\"Jo\", \"Altres\""), "{system}");

        let (system, _) = final_notes(&meta(), &segs, "", "", "", "reunion", &[], "en");
        assert!(system.contains("`Name (Person N)`"), "{system}");
        assert!(system.contains("if not, write `Person N`."), "{system}");
        assert!(!system.contains("The app shows"), "{system}");

        let (quick, _) = quick_note(&meta(), &segs, "", "", "es");
        let (live, _) = live_notes(None, &segs, "", "", &[], "es");
        let (answer, _) = ask(&meta(), &segs, None, &[], "¿Quién?", "", "es");
        for system in [quick, live, answer] {
            assert!(system.contains("\"Yo\", \"Otros\""), "{system}");
        }
    }

    #[test]
    fn corrections_are_requested_only_with_a_transcript_and_only_with_the_notes() {
        let segs = vec![seg(Channel::Mic, 0, "Probamos parakit")];
        let (system, _) = final_notes(&meta(), &segs, "", "Parakeet", "", "reunion", &[], "es");
        assert!(system.contains("`<!-- corrections: {\"as transcribed\": \"right\""), "{system}");
        // Nothing to correct: no transcript, or only echo.
        let (system, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(!system.contains("<!-- corrections:"), "{system}");
        let mut echo = seg(Channel::Mic, 0, "Probamos parakit");
        echo.echo = true;
        let (system, _) = final_notes(&meta(), &[echo], "", "", "", "reunion", &[], "es");
        assert!(!system.contains("<!-- corrections:"), "{system}");
        // Not for quick notes, live notes or Ask.
        let (quick, _) = quick_note(&meta(), &segs, "", "", "es");
        let (live, _) = live_notes(None, &segs, "", "", &[], "es");
        let (answer, _) = ask(&meta(), &segs, None, &[], "¿Quién?", "", "es");
        for system in [quick, live, answer] {
            assert!(!system.contains("<!-- corrections:"), "{system}");
        }
    }

    #[test]
    fn the_corrections_line_is_split_from_the_notes() {
        let pair = |w: &str, r: &str| (w.to_string(), r.to_string());
        let raw = "# Daily\n\nTodo bien.\n\n<!-- corrections: {\"Ikker\": \"Iker\", \"ana\\nlopes\": \"Ana López\", \"parakit\": \"Parakeet\", \"tauri\": 3, \"x = y\": \"z\", \"zz\": \"zz\"} -->\n";
        let (notes, found) = split_corrections(raw);
        assert_eq!(notes, "# Daily\n\nTodo bien.");
        // Each through `corrections::clean_suggestion`, sorted by the wrong side.
        assert_eq!(found, vec![pair("Ikker", "Iker"), pair("ana lopes", "Ana López"), pair("parakit", "Parakeet")]);

        // With the voices line, each is split off on its own, in the order generate_notes does it.
        let both = "# Daily\n<!-- voices: {\"Person 1\": \"Laura\"} -->\n<!-- corrections: {\"Ikker\": \"Iker\"} -->";
        let (notes, names) = split_voice_names(both);
        let (notes, found) = split_corrections(&notes);
        assert_eq!(notes, "# Daily");
        assert_eq!(names, [(0, "Laura".to_string())].into());
        assert_eq!(found, vec![pair("Ikker", "Iker")]);

        // One line per correction, with a broken one between them: none is left in the notes.
        let several = "# Daily\n<!-- corrections: {\"Ikker\": \"Iker\"} -->\n<!-- corrections: {roto -->\n<!-- corrections: {\"ana lopes\": \"Ana López\"} -->";
        let (notes, found) = split_corrections(several);
        assert_eq!(notes, "# Daily");
        assert_eq!(found, vec![pair("Ikker", "Iker"), pair("ana lopes", "Ana López")]);

        // No line, or a broken one: nothing suggested, and the broken line is still removed.
        assert_eq!(split_corrections("# Notas"), ("# Notas".to_string(), Vec::new()));
        assert_eq!(split_corrections("# Notas\n<!-- corrections: {roto -->"), ("# Notas".to_string(), Vec::new()));
    }
}
