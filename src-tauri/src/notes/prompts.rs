//! Prompts para generar las notas.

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

Escribe las notas en español y en Markdown. ";

const FINAL_CLOSING: &str = "\n\nNo añadas nada que no aparezca en la transcripción. Responde solo con las notas.";

const LIVE_SYSTEM: &str = "\
Mantienes unas notas en vivo de una reunión que todavía está en curso.

Recibirás las notas actuales y las frases nuevas de la transcripción automática \
(`[mm:ss] Hablante: texto`, donde «Yo» es la persona que usa la app y «Otros» el resto).
Devuelve las notas actualizadas en español y en Markdown, breves y fáciles de leer de un vistazo:

## Resumen hasta ahora
## Decisiones
## Tareas
## Pendiente

Integra la información nueva, no repitas frases literales y no inventes nada. \
Responde solo con las notas.";

/// Quién es quién: el nombre de «Yo» y los participantes de la reunión.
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

/// Convierte el vocabulario del usuario (comas o saltos de línea) en una lista limpia.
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

/// Petición de los nombres de las voces sin nombre (D35). La línea va en un comentario
/// HTML, que no se ve aunque se quedara en las notas, y la app la quita al guardarlas.
const VOICE_NAMES_REQUEST: &str = "\n\nAdemás de las notas, si por el contexto queda claro cómo se \
llama alguna «Persona N» (se presenta, alguien le da paso o le responde por su nombre), añade al \
final una sola línea con este formato exacto: \
`<!-- voces: {\"Persona 1\": \"Nombre\", \"Persona 3\": \"Nombre\"} -->`. \
Incluye solo los nombres de los que estés seguro, tal como aparecen en la transcripción. Si no \
deduces ninguno, no añadas la línea.";

/// Quita de las notas una línea de control `<!-- marca: contenido -->` que se pide a la
/// IA (D35, D36) y devuelve el contenido, si estaba.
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

/// Separa de las notas la línea con los nombres que la IA deduce para las voces (D35).
/// Devuelve las notas sin esa línea y los nombres por persona (`Persona 1` es la 0).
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

/// Prompt para las notas finales de una reunión.
pub fn final_notes(
    meta: &MeetingMeta,
    segments: &[Segment],
    extra: &str,
    vocabulary: &str,
    user_name: &str,
    template: &str,
    custom_templates: &[templates::CustomTemplate],
) -> (String, String) {
    let mut system = FINAL_SYSTEM.to_string();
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

/// Prompt para actualizar las notas en vivo con las frases nuevas.
pub fn live_notes(
    previous: Option<&str>,
    new_segments: &[Segment],
    vocabulary: &str,
    user_name: &str,
    participants: &[String],
) -> (String, String) {
    let mut system = LIVE_SYSTEM.to_string();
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
- Responde en español y en Markdown.";

/// Prompt para una pregunta sobre una reunión, con la conversación previa (D33).
pub fn ask(
    meta: &MeetingMeta,
    segments: &[Segment],
    notes: Option<&str>,
    history: &[(String, String)],
    question: &str,
    user_name: &str,
) -> (String, String) {
    let mut system = ASK_SYSTEM.to_string();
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

/// Extrae el título del primer encabezado `# ...` de las notas.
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
            id: "x".into(),
            title: "Reunión del 03/12/2026 17:30".into(),
            started_at: Local::now(),
            ended_at: None,
            participants: Vec::new(),
            speaker_names: Default::default(),
            speaker_suggestions: Default::default(),
            template_used: None,
            exported_file: None,
            template: None,
            duration_ms: 125_000,
        }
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
        let (system, user) = final_notes(&meta(), &segs, "Usa viñetas cortas", "Parakeet, Tauri", "", "reunion", &[]);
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
        let (system, _) = final_notes(&meta(), &segs, "", "", "", "reunion", &[]);
        assert!(system.contains("<!-- voces:"), "{system}");

        let mut named = meta();
        named.speaker_names = [(0, "Ana".to_string()), (1, "Brais".to_string())].into();
        let (system, _) = final_notes(&named, &segs, "", "", "", "reunion", &[]);
        assert!(!system.contains("<!-- voces:"));
        let (system, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[]);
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
        // Si el JSON viene mal, se quita la línea igualmente y no se sugiere nada.
        let (notes, none) = split_voice_names("# Notas\n<!-- voces: {roto -->");
        assert_eq!(notes, "# Notas");
        assert!(none.is_empty());
    }

    #[test]
    fn empty_vocabulary_adds_nothing() {
        let (system, _) = final_notes(&meta(), &[], "", "  \n ", "", "reunion", &[]);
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
        let (_, user) = live_notes(None, &[], "", "", &[]);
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
        let (system, _) = final_notes(&m, &[], "", "", "Laura", "reunion", &[]);
        assert!(system.contains("«Yo» es Laura"), "{system}");
        // El usuario no se repite entre los demás participantes.
        assert!(system.contains("Participan también: Ana López."), "{system}");
    }

    #[test]
    fn no_speakers_section_without_names() {
        let (system, _) = final_notes(&meta(), &[], "", "", "  ", "reunion", &[]);
        assert!(!system.contains("Quién es quién"));
    }

    #[test]
    fn live_notes_get_participants_too() {
        let (system, _) = live_notes(None, &[], "", "", &["Brais".into()]);
        assert!(system.contains("Participan también: Brais."), "{system}");
    }

    #[test]
    fn transcription_errors_are_fixed_without_comments() {
        let (system, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[]);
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
        let (system, user) = final_notes(&m, &[a, b], "", "", "", "reunion", &[]);
        assert!(system.contains("se han separado automáticamente"));
        assert!(user.contains("Persona 1: Empezamos"), "{user}");
        assert!(user.contains("Ana: Vale"), "{user}");
    }

    #[test]
    fn the_chosen_template_shapes_the_notes() {
        let (daily, _) = final_notes(&meta(), &[], "", "", "", "daily", &[]);
        assert!(daily.contains("Bloqueos"));
        assert!(daily.ends_with("Responde solo con las notas."));
        let (default, _) = final_notes(&meta(), &[], "", "", "", "reunion", &[]);
        assert!(default.contains("## Decisiones"));
    }

    #[test]
    fn ask_includes_notes_transcript_history_and_question() {
        let segs = vec![seg(Channel::System, 65_000, "El jueves lo cerramos")];
        let history = vec![("¿Quién vino?".to_string(), "Ana y Luis.".to_string())];
        let (system, user) = ask(&meta(), &segs, Some("# Notas\n- Cerrar el jueves"), &history, " ¿Cuándo se cierra? ", "");
        assert!(system.contains("Si no está, dilo"));
        assert!(system.contains("sé breve"));
        assert!(user.contains("Notas:\n# Notas"));
        assert!(user.contains("[01:05] Otros: El jueves lo cerramos"));
        assert!(user.contains("Pregunta: ¿Quién vino?\nRespuesta: Ana y Luis."));
        assert!(user.ends_with("Pregunta: ¿Cuándo se cierra?"));
    }
}
