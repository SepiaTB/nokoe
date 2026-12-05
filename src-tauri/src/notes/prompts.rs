//! Prompts for generating the notes.
//!
//! The prompts are written in Spanish for now; the notes, the live notes and the
//! answers come out in the app language (D57), which each function receives as a
//! code ("es", "en"…). English prompts and templates are a follow-up (roadmap).

use super::templates;
use crate::meetings::{format_transcript, format_transcript_with_names, MeetingMeta, Segment};

const FINAL_SYSTEM: &str = "\
Eres un asistente que redacta las notas de una reunión a partir de su transcripción automática.

La transcripción tiene una línea por frase con el formato `[mm:ss] Hablante: texto`.
- «Yo» es la persona que usa la app (su micrófono).
- «Otros» agrupa a todos los demás participantes (el audio del ordenador). Si por el contexto se \
deduce quién habla, puedes nombrarlo; si no, no lo inventes.
- La transcripción es automática: puede haber palabras mal reconocidas, sobre todo nombres propios \
y términos técnicos. Corrige directamente en las notas los errores evidentes, sin comentar cómo \
los escribía la transcripción. Menciona una duda solo si cambia el sentido de lo que se dijo.

Escribe las notas en {idioma} y en Markdown. ";

const FINAL_CLOSING: &str = "\n\nNo añadas nada que no aparezca en la transcripción. Responde solo con las notas.";

const QUICK_NOTE_SYSTEM: &str = "\
Conviertes en una nota breve la transcripción automática de un momento concreto grabado con la \
app (una lluvia de ideas, un comentario que alguien da, una explicación…).

La transcripción tiene una línea por frase con el formato `[mm:ss] Hablante: texto`: «Yo» es la \
persona que usa la app (su micrófono) y «Otros» el resto (el audio del ordenador). La transcripción \
es automática: corrige directamente los errores evidentes, sobre todo en nombres propios y términos \
técnicos, sin comentarlos.

Responde en {idioma} y en Markdown con este formato exacto:
- Primera línea: un título corto y concreto (máximo 8 palabras) con el formato `# Título`.
- Después, entre 3 y 8 viñetas (`- `) con lo esencial, cada una de una sola frase. Si lo que se \
dijo es muy corto, basta con una o dos.
- Sin secciones, sin introducción y sin conclusión. No añadas nada que no aparezca en la \
transcripción. Responde solo con la nota.";

const LIVE_SYSTEM: &str = "\
Mantienes unas notas en vivo de una reunión que todavía está en curso.

Recibirás las notas actuales y las frases nuevas de la transcripción automática \
(`[mm:ss] Hablante: texto`, donde «Yo» es la persona que usa la app y «Otros» el resto).
Devuelve las notas actualizadas en {idioma} y en Markdown, breves y fáciles de leer de un vistazo:

## Resumen hasta ahora
## Decisiones
## Tareas
## Pendiente

Integra la información nueva, no repitas frases literales y no inventes nada. \
Responde solo con las notas.";

/// Name in Spanish (the language of the prompts) of the language the AI writes in.
fn language_in_prompt(lang: &str) -> String {
    match lang {
        "es" => "español".into(),
        "en" => "inglés".into(),
        "ca" => "catalán".into(),
        "eu" => "euskera".into(),
        "gl" => "gallego".into(),
        "fr" => "francés".into(),
        "de" => "alemán".into(),
        "it" => "italiano".into(),
        "pt" => "portugués".into(),
        other => crate::i18n::language_name(other),
    }
}

/// The language to write the notes in. The section titles of the templates are in
/// Spanish, so in another language they are translated too.
fn notes_language(lang: &str) -> String {
    match lang {
        "es" => language_in_prompt(lang),
        _ => format!("{} (también los títulos de las secciones)", language_in_prompt(lang)),
    }
}

/// Who is who: the name behind "Yo" (me) and the meeting participants.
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
    system.push_str("\n\nQuién es quién:");
    if !user_name.is_empty() {
        system.push_str(&format!(
            "\n- «Yo» es {user_name}. En las notas, usa su nombre."
        ));
    }
    if !others.is_empty() {
        system.push_str(&format!(
            "\n- Participan también: {}. «Otros» puede ser cualquiera de ellos: usa sus nombres \
             cuando el contexto deje claro quién habla (se presentan, alguien les nombra, hablan de \
             su parte) y, si no, no se lo atribuyas a nadie.",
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
            "\n\nNombres propios y términos que suelen aparecer en estas reuniones. Si en la \
             transcripción hay algo que suena parecido, probablemente es uno de ellos:\n",
        );
        system.push_str(&terms.join(", "));
    }
}

/// Request for the names of unnamed voices (D35). The line goes in an HTML comment,
/// which stays hidden even if left in the notes, and the app strips it when saving.
const VOICE_NAMES_REQUEST: &str = "\n\nAdemás de las notas, si por el contexto queda claro cómo se \
llama alguna «Persona N» (se presenta, alguien le da paso o le responde por su nombre), añade al \
final una sola línea con este formato exacto: \
`<!-- voces: {\"Persona 1\": \"Nombre\", \"Persona 3\": \"Nombre\"} -->`. \
Incluye solo los nombres de los que estés seguro, tal como aparecen en la transcripción. Si no \
deduces ninguno, no añadas la línea.";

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

/// Splits off from the notes the line with the names the AI infers for the voices
/// (D35). Returns the notes without that line and the names by person (`Persona 1`
/// is key 0).
pub fn split_voice_names(markdown: &str) -> (String, std::collections::BTreeMap<u32, String>) {
    let mut names = std::collections::BTreeMap::new();
    let (notes, json) = take_comment(markdown, "voces");
    let Some(json) = json else {
        return (notes, names);
    };
    if let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(&json) {
        for (key, value) in map {
            let number = key.trim().trim_start_matches("Persona").trim().parse::<u32>().ok();
            let name = value.as_str().map(str::trim).unwrap_or_default();
            if let (Some(n @ 1..), false) = (number, name.is_empty() || name.chars().count() > 60) {
                names.insert(n - 1, name.to_string());
            }
        }
    }
    (notes, names)
}

/// Prompt for a meeting's final notes.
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
    let mut system = FINAL_SYSTEM.replace("{idioma}", &notes_language(lang));
    system.push_str(&templates::structure(template, custom_templates));
    system.push_str(FINAL_CLOSING);
    push_speakers(&mut system, user_name, &meta.participants);
    if segments.iter().any(|s| s.speaker.is_some()) {
        system.push_str(
            "\n\nLas voces de «Otros» se han separado automáticamente: «Persona 1», «Persona 2»… \
             (o el nombre que les haya puesto el usuario) son personas distintas. Atribuye lo que \
             dice cada una con esos nombres. La separación puede equivocarse en frases donde \
             hablan dos personas a la vez.",
        );
        if segments
            .iter()
            .filter_map(|s| s.speaker)
            .any(|n| !meta.speaker_names.contains_key(&n))
        {
            system.push_str(VOICE_NAMES_REQUEST);
        }
    }
    push_vocabulary(&mut system, vocabulary);
    if !extra.trim().is_empty() {
        system.push_str("\n\nInstrucciones adicionales del usuario:\n");
        system.push_str(extra.trim());
    }
    let minutes = meta.duration_ms / 60_000;
    let user = format!(
        "Reunión: {}\nFecha: {}\nDuración: {} min\n\nTranscripción:\n{}",
        meta.title,
        meta.started_at.format("%d/%m/%Y %H:%M"),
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
    let mut system = QUICK_NOTE_SYSTEM.replace("{idioma}", &language_in_prompt(lang));
    push_speakers(&mut system, user_name, &[]);
    push_vocabulary(&mut system, vocabulary);
    let user = format!(
        "Fecha: {}\n\nTranscripción:\n{}",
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
    let mut system = LIVE_SYSTEM.replace("{idioma}", &notes_language(lang));
    push_speakers(&mut system, user_name, participants);
    push_vocabulary(&mut system, vocabulary);
    let previous = previous
        .filter(|p| !p.trim().is_empty())
        .unwrap_or("(todavía no hay notas)");
    let user = format!(
        "Notas actuales:\n{previous}\n\nFrases nuevas:\n{}",
        format_transcript(new_segments)
    );
    (system, user)
}

const ASK_SYSTEM: &str = "\
Respondes preguntas sobre una reunión ya terminada. Tienes su transcripción automática \
(`[mm:ss] Hablante: texto`) y, si existen, sus notas.

- Responde solo con lo que aparece en la transcripción o en las notas. Si no está, dilo claramente \
en lugar de suponer.
- Cuando ayude, indica el minuto entre corchetes, por ejemplo [12:30], para que se pueda localizar.
- La transcripción es automática y puede tener errores, sobre todo en nombres propios: interprétalos \
por el contexto.
- La respuesta se lee en un panel estrecho, así que sé breve. Empieza por la respuesta, sin \
introducción, sin encabezados y sin repetir la pregunta. Lo normal son unas pocas frases o una lista \
corta. Si la pregunta es amplia (por ejemplo, qué dijo cada persona), una línea por persona o por \
tema, con lo esencial. Extiéndete solo si la pregunta pide detalle.
- Responde en {idioma} y en Markdown.";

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
    let mut system = ASK_SYSTEM.replace("{idioma}", &language_in_prompt(lang));
    push_speakers(&mut system, user_name, &meta.participants);
    let mut user = format!(
        "Reunión: {}\nFecha: {}\n\n",
        meta.title,
        meta.started_at.format("%d/%m/%Y %H:%M")
    );
    if let Some(notes) = notes.filter(|n| !n.trim().is_empty()) {
        user.push_str(&format!("Notas:\n{}\n\n", notes.trim()));
    }
    user.push_str(&format!(
        "Transcripción:\n{}\n\n",
        format_transcript_with_names(segments, &meta.speaker_names)
    ));
    if !history.is_empty() {
        user.push_str("Conversación hasta ahora:\n");
        for (q, a) in history {
            user.push_str(&format!("Pregunta: {q}\nRespuesta: {a}\n\n"));
        }
    }
    user.push_str(&format!("Pregunta: {}", question.trim()));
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
            template_used: None,
            exported_file: None,
            source_url: None,
            template: None,
            duration_ms: 125_000,
        }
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
        assert!(system.contains("inglés"));
        assert!(system.contains("# Título"));
        assert!(system.contains("Parakeet"));
        assert!(system.contains("«Yo» es Alex"));
        assert!(user.contains("[00:00] Yo: Probamos con Parakeet"));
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
        let (system, user) = final_notes(&meta(), &segs, "Usa viñetas cortas", "Parakeet, Tauri", "", "reunion", &[], "es");
        assert!(system.contains("Usa viñetas cortas"));
        assert!(system.contains("Parakeet, Tauri"));
        assert!(user.contains("[00:00] Yo: Hola"));
        assert!(user.contains("Duración: 2 min"));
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
        assert!(system.contains("<!-- voces:"), "{system}");

        let mut named = meta();
        named.speaker_names = [(0, "Ana".to_string()), (1, "Brais".to_string())].into();
        let (system, _) = final_notes(&named, &segs, "", "", "", "reunion", &[], "es");
        assert!(!system.contains("<!-- voces:"));
        let (system, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(!system.contains("<!-- voces:"));
    }

    #[test]
    fn voice_names_line_is_split_from_the_notes() {
        let raw = "# Daily\n\n## Resumen\nTodo bien.\n\n<!-- voces: {\"Persona 1\": \"Laura\", \"Persona 3\": \" Iker \", \"Persona 0\": \"X\", \"Yo\": \"Y\", \"Persona 4\": \"\"} -->\n";
        let (notes, names) = split_voice_names(raw);
        assert_eq!(notes, "# Daily\n\n## Resumen\nTodo bien.");
        assert_eq!(names, [(0, "Laura".to_string()), (2, "Iker".to_string())].into());

        let (same, none) = split_voice_names("# Notas\n\nSin línea de voces.");
        assert_eq!(same, "# Notas\n\nSin línea de voces.");
        assert!(none.is_empty());
        // If the JSON is malformed, the line is still removed and nothing is suggested.
        let (notes, none) = split_voice_names("# Notas\n<!-- voces: {roto -->");
        assert_eq!(notes, "# Notas");
        assert!(none.is_empty());
    }

    #[test]
    fn empty_vocabulary_adds_nothing() {
        let (system, _) = final_notes(&meta(), &[], "", "  \n ", "", "reunion", &[], "es");
        assert!(!system.contains("Nombres propios y términos"));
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
        assert!(user.contains("todavía no hay notas"));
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
        assert!(system.contains("«Yo» es Laura"), "{system}");
        // The user is not repeated among the other participants.
        assert!(system.contains("Participan también: Ana López."), "{system}");
    }

    #[test]
    fn no_speakers_section_without_names() {
        let (system, _) = final_notes(&meta(), &[], "", "", "  ", "reunion", &[], "es");
        assert!(!system.contains("Quién es quién"));
    }

    #[test]
    fn live_notes_get_participants_too() {
        let (system, _) = live_notes(None, &[], "", "", &["Brais".into()], "es");
        assert!(system.contains("Participan también: Brais."), "{system}");
    }

    #[test]
    fn transcription_errors_are_fixed_without_comments() {
        let (system, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(system.contains("sin comentar cómo los escribía la transcripción"));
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
        assert!(system.contains("se han separado automáticamente"));
        assert!(user.contains("Persona 1: Empezamos"), "{user}");
        assert!(user.contains("Ana: Vale"), "{user}");
    }

    #[test]
    fn the_chosen_template_shapes_the_notes() {
        let (daily, _) = final_notes(&meta(), &[], "", "", "", "daily", &[], "es");
        assert!(daily.contains("Bloqueos"));
        assert!(daily.ends_with("Responde solo con las notas."));
        let (default, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(default.contains("## Decisiones"));
    }

    #[test]
    fn ask_includes_notes_transcript_history_and_question() {
        let segs = vec![seg(Channel::System, 65_000, "El jueves lo cerramos")];
        let history = vec![("¿Quién vino?".to_string(), "Ana y Luis.".to_string())];
        let (system, user) = ask(&meta(), &segs, Some("# Notas\n- Cerrar el jueves"), &history, " ¿Cuándo se cierra? ", "", "es");
        assert!(system.contains("Si no está, dilo"));
        assert!(system.contains("sé breve"));
        assert!(user.contains("Notas:\n# Notas"));
        assert!(user.contains("[01:05] Otros: El jueves lo cerramos"));
        assert!(user.contains("Pregunta: ¿Quién vino?\nRespuesta: Ana y Luis."));
        assert!(user.ends_with("Pregunta: ¿Cuándo se cierra?"));
    }

    #[test]
    fn the_notes_and_answers_come_out_in_the_app_language() {
        let (spanish, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "es");
        assert!(spanish.contains("Escribe las notas en español y en Markdown."), "{spanish}");
        let (english, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[], "en");
        assert!(english.contains("Escribe las notas en inglés (también los títulos de las secciones) y en Markdown."));
        let (live, _) = live_notes(None, &[], "", "", &[], "en");
        assert!(live.contains("actualizadas en inglés (también"), "{live}");
        let (answer, _) = ask(&meta(), &[], None, &[], "¿Qué?", "", "en");
        assert!(answer.contains("Responde en inglés y en Markdown."));
        assert!(!answer.contains("{idioma}") && !live.contains("{idioma}") && !english.contains("{idioma}"));
    }
}
