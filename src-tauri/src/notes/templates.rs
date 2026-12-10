//! Note templates by meeting type (D32): each one is the structure requested from
//! the AI. They all start with a `# …` title, which becomes the meeting title.
//! Besides the built-in ones there are "Automatic" (D36) and the user's own
//! templates, which are stored in the settings (D37).
//!
//! The built-in structures, names and descriptions live in the locale files
//! (`templates.<id>.structure`, D62), one per language, so the section titles come
//! out already in the language of the notes. The prompts around them are in English.

use serde::{Deserialize, Serialize};

use crate::i18n;

/// "Automatic" template (D36): the AI picks the structure from the others.
pub const AUTOMATIC: &str = "automatica";
pub const DEFAULT_TEMPLATE: &str = AUTOMATIC;
/// The one used for an unknown ID or when the AI cannot decide which to pick.
pub const FALLBACK_TEMPLATE: &str = "reunion";

const AUTOMATIC_MARK: &str = "template";

/// The built-in templates with their own structure, in display order.
/// Meetings first, then content that is not a meeting (D66): classes, talks,
/// podcasts and the user's own voice memos.
const BUILTIN_IDS: &[&str] =
    &["reunion", "daily", "uno-a-uno", "entrevista", "clase", "charla", "podcast", "nota-de-voz", "preguntas"];

/// Title line added to a custom template that lacks one. It is a placeholder for
/// the AI, which writes the real title in the language of the notes.
const DEFAULT_TITLE: &str = "# <Short, descriptive title of the meeting>";

/// Template for the UI, with its structure so it can be duplicated.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Empty for "Automatic", which has no structure of its own.
    pub structure: String,
    /// Written by the user (D37).
    pub custom: bool,
}

/// Template written by the user in Settings (D37).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomTemplate {
    pub id: String,
    pub name: String,
    /// What kind of meeting it is for; also helps "Automatic" pick it.
    #[serde(default)]
    pub description: String,
    pub structure: String,
}

/// A built-in template in a language (English if the language lacks its texts).
fn builtin(id: &str, lang: &str) -> TemplateInfo {
    let get = |field: &str| i18n::text(lang, &format!("templates.{id}.{field}"), &[]);
    TemplateInfo {
        id: id.into(),
        name: get("name"),
        description: get("description"),
        structure: if id == AUTOMATIC { String::new() } else { get("structure") },
        custom: false,
    }
}

/// Available templates, in display order: "Automatic", the built-in ones (in the
/// language `lang`) and the user's own.
pub fn list(custom: &[CustomTemplate], lang: &str) -> Vec<TemplateInfo> {
    let mut all = vec![builtin(AUTOMATIC, lang)];
    all.extend(BUILTIN_IDS.iter().map(|id| builtin(id, lang)));
    all.extend(custom.iter().map(|c| TemplateInfo {
        id: c.id.clone(),
        name: c.name.clone(),
        description: c.description.clone(),
        structure: c.structure.clone(),
        custom: true,
    }));
    all
}

/// Whether the ID belongs to a built-in template ("Automatic" included).
pub fn is_builtin(id: &str) -> bool {
    id == AUTOMATIC || BUILTIN_IDS.contains(&id)
}

/// Templates with a structure: all except "Automatic".
fn concrete(custom: &[CustomTemplate], lang: &str) -> Vec<TemplateInfo> {
    list(custom, lang).into_iter().filter(|t| t.id != AUTOMATIC).collect()
}

/// Whether it is a template with its own structure (neither "Automatic" nor unknown).
pub fn is_concrete(id: &str, custom: &[CustomTemplate]) -> bool {
    BUILTIN_IDS.contains(&id) || custom.iter().any(|c| c.id == id)
}

/// How a template's headings relate to the language of the notes: the built-in ones
/// are already in it (unless the language has no texts of its own yet), the user's
/// own are kept as they wrote them.
fn headings_note(t: &TemplateInfo, lang: &str) -> &'static str {
    if t.custom {
        "Keep its section titles exactly as written."
    } else if i18n::has(lang, &format!("templates.{}.structure", t.id)) {
        "Its section titles are already in the language of the notes."
    } else {
        "Translate its section titles into the language of the notes."
    }
}

/// What is requested from the AI for a template. An unknown ID (for example, a
/// deleted custom template) falls back to the meeting template; "Automatic"
/// includes them all so the AI can choose.
pub fn structure(id: &str, custom: &[CustomTemplate], lang: &str) -> String {
    if id == AUTOMATIC {
        return automatic_structure(custom, lang);
    }
    let all = concrete(custom, lang);
    let template = all
        .iter()
        .find(|t| t.id == id)
        .or_else(|| all.iter().find(|t| t.id == FALLBACK_TEMPLATE))
        .expect("the meeting template exists");
    format!(
        "Use this structure. {}\n\n{}",
        headings_note(template, lang),
        with_title(&template.structure)
    )
}

/// The notes need a `# …` title to name the meeting: if a custom template lacks
/// one, it is added.
fn with_title(structure: &str) -> String {
    let structure = structure.trim();
    if structure.starts_with("# ") {
        structure.to_string()
    } else {
        format!("{DEFAULT_TITLE}\n\n{structure}")
    }
}

fn automatic_structure(custom: &[CustomTemplate], lang: &str) -> String {
    let attr = |text: &str| text.replace('"', "'");
    let mut text = String::from(
        "First decide what kind of content the transcript is, from what is said and from what it \
         is (above): a work meeting, a daily, a 1:1, a job or user interview, a class, a talk, a \
         podcast, a tutorial… Then choose the template that best fits it and follow its \
         structure. Do not use a meeting template for something that is not a meeting. If none \
         clearly fits, use `reunion` for a meeting and `charla` for anything else.\n",
    );
    for t in concrete(custom, lang) {
        text.push_str(&format!(
            "\n<template id=\"{}\" name=\"{}\" for=\"{}\">\n{}\n{}\n</template>\n",
            attr(&t.id),
            attr(&t.name),
            attr(&t.description),
            headings_note(&t, lang),
            with_title(&t.structure)
        ));
    }
    // The mark is part of the parsed format (D36); the app strips it before saving the notes.
    text.push_str(&format!(
        "\nAfter the notes, add a last line with the id of the template you used, in this exact \
         format: `<!-- {AUTOMATIC_MARK}: daily -->`."
    ));
    text
}

/// Splits off from the notes the line with the template the AI chose (D36). It
/// only counts if the template exists.
pub fn split_used(markdown: &str, custom: &[CustomTemplate]) -> (String, Option<String>) {
    let (notes, used) = super::prompts::take_comment(markdown, AUTOMATIC_MARK);
    let used = used.map(|u| u.trim().trim_matches('`').to_string());
    (notes, used.filter(|u| is_concrete(u, custom)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_starts_with_a_title_in_every_language() {
        for (lang, _) in i18n::LOCALES {
            for id in BUILTIN_IDS {
                assert!(builtin(id, lang).structure.starts_with("# "), "{lang}: {id}");
            }
        }
    }

    #[test]
    fn built_in_structures_come_in_the_app_language() {
        let en = list(&[], "en");
        let es = list(&[], "es");
        let (en_meeting, es_meeting) = (&en[1], &es[1]);
        assert_eq!(en_meeting.id, "reunion");
        assert!(en_meeting.structure.contains("## Decisions") && en_meeting.structure.contains("## Tasks"));
        assert!(es_meeting.structure.contains("## Decisiones") && es_meeting.structure.contains("## Tareas"));
        assert_eq!(en_meeting.name, "Meeting");
        assert_eq!(es_meeting.name, "Reunión");
        // The ids and the order do not depend on the language.
        let ids = |all: &[TemplateInfo]| all.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&en), ids(&es));
        assert!(structure("daily", &[], "en").contains("**Blockers**"));
        assert!(structure("daily", &[], "es").contains("**Bloqueos**"));
        // A language without texts falls back to English and asks to translate the titles.
        let other = structure("daily", &[], "xx");
        assert!(other.contains("**Blockers**") && other.contains("Translate its section titles"), "{other}");
        assert!(structure("daily", &[], "es").contains("already in the language of the notes"));
    }

    #[test]
    fn automatic_includes_every_template_and_asks_which_one() {
        assert_eq!(list(&[], "en")[0].id, AUTOMATIC);
        assert_eq!(DEFAULT_TEMPLATE, AUTOMATIC);
        for lang in ["en", "es"] {
            let text = structure(AUTOMATIC, &[], lang);
            for t in list(&[], lang).iter().skip(1) {
                assert!(text.contains(&t.structure), "{lang}: {}", t.id);
                assert!(text.contains(&format!("id=\"{}\" name=\"{}\"", t.id, t.name)), "{lang}: {}", t.id);
            }
            // The marker the app reads is the same in every language.
            assert!(text.contains("<!-- template: daily -->"));
        }
        assert!(!is_concrete(AUTOMATIC, &[]));
    }

    #[test]
    fn the_chosen_template_is_split_from_the_notes() {
        let (notes, used) = split_used("# Daily\n\n## Por persona\n…\n\n<!-- template: daily -->\n", &[]);
        assert_eq!(notes, "# Daily\n\n## Por persona\n…");
        assert_eq!(used.as_deref(), Some("daily"));
        let (_, unknown) = split_used("# Notas\n<!-- template: inventada -->", &[]);
        assert_eq!(unknown, None);
        let (same, none) = split_used("# Notas", &[]);
        assert_eq!((same.as_str(), none), ("# Notas", None));
    }

    #[test]
    fn ids_are_unique_and_default_exists() {
        let all = list(&[], "en");
        let ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len());
        assert!(ids.contains(&DEFAULT_TEMPLATE));
        assert!(ids.contains(&FALLBACK_TEMPLATE));
        // Ids saved by earlier versions keep working.
        assert_eq!(
            ids,
            [
                "automatica", "reunion", "daily", "uno-a-uno", "entrevista", "clase", "charla", "podcast",
                "nota-de-voz", "preguntas"
            ]
        );
    }

    fn retro() -> CustomTemplate {
        CustomTemplate {
            id: "propia-retro".into(),
            name: "Retro \"ágil\"".into(),
            description: "Retrospectiva del sprint".into(),
            structure: "## Bien\n## Mejorar\n## Acciones".into(),
        }
    }

    #[test]
    fn custom_templates_are_listed_used_and_get_a_title() {
        let custom = [retro()];
        let all = list(&custom, "en");
        let last = all.last().unwrap();
        assert!(last.custom && last.id == "propia-retro");
        assert!(all.iter().filter(|t| !t.custom).all(|t| is_builtin(&t.id)));
        assert!(!is_builtin("propia-retro"));

        // Written by the user in Spanish, they are sent as they are in any language.
        for lang in ["en", "es"] {
            let own = structure("propia-retro", &custom, lang);
            assert!(own.contains("# <Short, descriptive title"), "{own}");
            assert!(own.contains("## Acciones") && own.contains("Keep its section titles exactly as written"));
            let auto = structure(AUTOMATIC, &custom, lang);
            assert!(auto.contains("id=\"propia-retro\" name=\"Retro 'ágil'\" for=\"Retrospectiva del sprint\""), "{auto}");
        }
        assert_eq!(split_used("# R\n<!-- template: propia-retro -->", &custom).1.as_deref(), Some("propia-retro"));
        // Once deleted, it falls back to the meeting template.
        assert_eq!(structure("propia-retro", &[], "en"), structure(FALLBACK_TEMPLATE, &[], "en"));
    }

    #[test]
    fn unknown_template_falls_back_to_meeting() {
        assert_eq!(structure("no-existe", &[], "es"), structure(FALLBACK_TEMPLATE, &[], "es"));
        assert!(structure("daily", &[], "es").contains("Bloqueos"));
    }
}
