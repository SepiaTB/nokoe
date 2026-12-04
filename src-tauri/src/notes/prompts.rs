//! Prompts para generar las notas.

use crate::meetings::{format_transcript, MeetingMeta, Segment};

const FINAL_SYSTEM: &str = "\
Eres un asistente que redacta las notas de una reunión a partir de su transcripción automática.

La transcripción tiene una línea por frase con el formato `[mm:ss] Hablante: texto`.
- «Yo» es la persona que usa la app (su micrófono).
- «Otros» agrupa a todos los demás participantes (el audio del ordenador). Si por el contexto se \
deduce quién habla, puedes nombrarlo; si no, no lo inventes.
- La transcripción es automática: puede haber palabras mal reconocidas, sobre todo nombres propios \
y términos técnicos. Corrígelas solo cuando el contexto lo deje claro.

Escribe las notas en español y en Markdown, con esta estructura:

# <Título breve y descriptivo de la reunión>

## Resumen
Dos a cinco frases con lo esencial.

## Decisiones
Lista de lo que se decidió. Si no hubo decisiones, escribe «Ninguna».

## Tareas
Tabla con columnas Tarea | Responsable | Fecha. Usa «—» cuando no se sepa. \
Si no hubo tareas, escribe «Ninguna».

## Preguntas abiertas
Lo que quedó pendiente de resolver o de confirmar. Omite la sección si no hay.

## Temas tratados
Lista de los temas en orden, con los detalles importantes de cada uno.

No añadas nada que no aparezca en la transcripción. Responde solo con las notas.";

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

/// Prompt para las notas finales de una reunión.
pub fn final_notes(
    meta: &MeetingMeta,
    segments: &[Segment],
    extra: &str,
    vocabulary: &str,
) -> (String, String) {
    let mut system = FINAL_SYSTEM.to_string();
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
        format_transcript(segments)
    );
    (system, user)
}

/// Prompt para actualizar las notas en vivo con las frases nuevas.
pub fn live_notes(
    previous: Option<&str>,
    new_segments: &[Segment],
    vocabulary: &str,
) -> (String, String) {
    let mut system = LIVE_SYSTEM.to_string();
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
        }];
        let (system, user) = final_notes(&meta(), &segs, "Usa viñetas cortas", "Parakeet, Tauri");
        assert!(system.contains("Usa viñetas cortas"));
        assert!(system.contains("Parakeet, Tauri"));
        assert!(user.contains("[00:00] Yo: Hola"));
        assert!(user.contains("Duración: 2 min"));
    }

    #[test]
    fn empty_vocabulary_adds_nothing() {
        let (system, _) = final_notes(&meta(), &[], "", "  \n ");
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
        let (_, user) = live_notes(None, &[], "");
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
}
