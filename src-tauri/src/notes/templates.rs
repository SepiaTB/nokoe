//! Plantillas de notas por tipo de reunión (D32): cada una es la estructura que se
//! pide a la IA. Todas empiezan con un título `# …`, que se usa como título de la
//! reunión.

use serde::Serialize;

/// Plantilla «Automática» (D36): la IA elige la estructura entre las demás.
pub const AUTOMATIC: &str = "automatica";
pub const DEFAULT_TEMPLATE: &str = AUTOMATIC;
/// La que se usa con un identificador desconocido o si la IA no sabe cuál elegir.
pub const FALLBACK_TEMPLATE: &str = "reunion";

const AUTOMATIC_INFO: TemplateInfo = TemplateInfo {
    id: AUTOMATIC,
    name: "Automática",
    description: "La IA elige la estructura que encaja con cada reunión",
};

const AUTOMATIC_MARK: &str = "plantilla";

/// Plantilla para mostrar en la interfaz (sin la estructura completa).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

struct Template {
    info: TemplateInfo,
    structure: &'static str,
}

const TEMPLATES: &[Template] = &[
    Template {
        info: TemplateInfo {
            id: "reunion",
            name: "Reunión",
            description: "Resumen, decisiones, tareas, preguntas abiertas y temas",
        },
        structure: "\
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
Lista de los temas en orden, con los detalles importantes de cada uno.",
    },
    Template {
        info: TemplateInfo {
            id: "daily",
            name: "Daily o seguimiento",
            description: "Por persona: qué hizo, qué hará y bloqueos",
        },
        structure: "\
# <Daily: fecha o tema principal>

## Por persona
Una subsección `### Nombre` por cada persona que habló, con tres listas breves: \
**Hecho**, **Siguiente** y **Bloqueos** (escribe «Ninguno» si no hay).

## Acuerdos
Lo que se acordó entre todos. Omite la sección si no hay.

## Tareas
Tabla con columnas Tarea | Responsable | Fecha. Usa «—» cuando no se sepa.",
    },
    Template {
        info: TemplateInfo {
            id: "uno-a-uno",
            name: "1:1",
            description: "Temas, feedback, acuerdos y próximos temas",
        },
        structure: "\
# <1:1: tema principal>

## Resumen
Dos a cuatro frases con lo esencial.

## Temas
Lista de los temas hablados, con lo importante de cada uno.

## Feedback
El feedback que se dio en cada dirección, si lo hubo. Omite la sección si no hay.

## Acuerdos y tareas
Tabla con columnas Acuerdo o tarea | Responsable | Fecha. Usa «—» cuando no se sepa.

## Para la próxima
Temas que quedaron para la siguiente conversación. Omite la sección si no hay.",
    },
    Template {
        info: TemplateInfo {
            id: "entrevista",
            name: "Entrevista",
            description: "Con un candidato, cliente o usuario: puntos clave y siguientes pasos",
        },
        structure: "\
# <Entrevista con … (quién o sobre qué)>

## Resumen
Tres a cinco frases: con quién, para qué y conclusión principal.

## Puntos clave
Lo más relevante que contó la persona entrevistada, en una lista.

## Preguntas y respuestas
Las preguntas importantes que se hicieron, cada una con un resumen de la respuesta.

## Señales
Puntos fuertes, dudas o alertas que surgieron. Omite la sección si no hay.

## Siguientes pasos
Lo que se acordó hacer después, con responsable si se sabe.",
    },
    Template {
        info: TemplateInfo {
            id: "charla",
            name: "Charla, clase o podcast",
            description: "Ideas clave, datos destacados y para profundizar",
        },
        structure: "\
# <Título que describa la charla>

## Resumen
Tres a cinco frases con la idea central y quién habla.

## Ideas clave
Las ideas principales, una por punto, explicadas en una o dos frases.

## Datos y ejemplos destacados
Cifras, ejemplos o anécdotas que apoyan las ideas. Omite la sección si no hay.

## Temas en orden
Lista de los temas tal como se fueron tratando.

## Para profundizar
Libros, herramientas, personas o conceptos mencionados que valga la pena buscar. Omite la sección si no hay.",
    },
    Template {
        info: TemplateInfo {
            id: "preguntas",
            name: "Preguntas frecuentes",
            description: "Las preguntas que surgieron, con su respuesta",
        },
        structure: "\
# <Preguntas sobre … (tema)>

## Resumen
Dos a tres frases con el contexto.

## Preguntas y respuestas
Cada pregunta que surgió como `### Pregunta`, seguida de la respuesta que se dio. \
Agrupa las que se repiten.

## Sin respuesta
Las preguntas que quedaron sin responder. Omite la sección si no hay.",
    },
];

/// Plantillas disponibles, en el orden en que se muestran: primero «Automática».
pub fn list() -> Vec<TemplateInfo> {
    std::iter::once(AUTOMATIC_INFO)
        .chain(TEMPLATES.iter().map(|t| t.info.clone()))
        .collect()
}

/// Si es una plantilla con estructura propia (no «Automática» ni desconocida).
pub fn is_concrete(id: &str) -> bool {
    TEMPLATES.iter().any(|t| t.info.id == id)
}

/// Lo que se pide a la IA para una plantilla. Un identificador desconocido usa la de
/// reunión; «Automática» incluye todas para que elija.
pub fn structure(id: &str) -> String {
    if id == AUTOMATIC {
        return automatic_structure();
    }
    let template = TEMPLATES
        .iter()
        .find(|t| t.info.id == id)
        .or_else(|| TEMPLATES.iter().find(|t| t.info.id == FALLBACK_TEMPLATE))
        .expect("la plantilla de reunión existe");
    format!("Usa esta estructura:\n\n{}", template.structure)
}

fn automatic_structure() -> String {
    let mut text = String::from(
        "Elige la plantilla que mejor encaje con esta reunión y sigue su estructura. Si ninguna \
         encaja claramente, usa la de reunión.\n",
    );
    for t in TEMPLATES {
        text.push_str(&format!(
            "\n<plantilla id=\"{}\" nombre=\"{}\" para=\"{}\">\n{}\n</plantilla>\n",
            t.info.id, t.info.name, t.info.description, t.structure
        ));
    }
    text.push_str(&format!(
        "\nDespués de las notas, añade una última línea con el id de la plantilla que has usado, \
         con este formato exacto: `<!-- {AUTOMATIC_MARK}: daily -->`."
    ));
    text
}

/// Separa de las notas la línea con la plantilla que eligió la IA (D36). Solo cuenta
/// si es una plantilla que existe.
pub fn split_used(markdown: &str) -> (String, Option<String>) {
    let (notes, used) = super::prompts::take_comment(markdown, AUTOMATIC_MARK);
    (notes, used.map(|u| u.trim().trim_matches('`').to_string()).filter(|u| is_concrete(u)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_starts_with_a_title() {
        for t in TEMPLATES {
            assert!(t.structure.starts_with("# "), "{}", t.info.id);
        }
    }

    #[test]
    fn automatic_includes_every_template_and_asks_which_one() {
        assert_eq!(list()[0].id, AUTOMATIC);
        assert_eq!(DEFAULT_TEMPLATE, AUTOMATIC);
        let text = structure(AUTOMATIC);
        for t in TEMPLATES {
            assert!(text.contains(t.structure), "{}", t.info.id);
            assert!(text.contains(&format!("id=\"{}\"", t.info.id)));
        }
        assert!(text.contains("<!-- plantilla: daily -->"));
        assert!(!is_concrete(AUTOMATIC));
    }

    #[test]
    fn the_chosen_template_is_split_from_the_notes() {
        let (notes, used) = split_used("# Daily\n\n## Por persona\n…\n\n<!-- plantilla: daily -->\n");
        assert_eq!(notes, "# Daily\n\n## Por persona\n…");
        assert_eq!(used.as_deref(), Some("daily"));
        let (_, unknown) = split_used("# Notas\n<!-- plantilla: inventada -->");
        assert_eq!(unknown, None);
        let (same, none) = split_used("# Notas");
        assert_eq!((same.as_str(), none), ("# Notas", None));
    }

    #[test]
    fn ids_are_unique_and_default_exists() {
        let ids: Vec<&str> = list().iter().map(|t| t.id).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len());
        assert!(ids.contains(&DEFAULT_TEMPLATE));
    }

    #[test]
    fn unknown_template_falls_back_to_meeting() {
        assert_eq!(structure("no-existe"), structure(FALLBACK_TEMPLATE));
        assert!(structure("daily").contains("Bloqueos"));
    }
}
