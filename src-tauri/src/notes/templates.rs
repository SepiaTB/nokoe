//! Plantillas de notas por tipo de reunión (D32): cada una es la estructura que se
//! pide a la IA. Todas empiezan con un título `# …`, que se usa como título de la
//! reunión. Además de las de serie están «Automática» (D36) y las propias del
//! usuario, que se guardan en los ajustes (D37).

use serde::{Deserialize, Serialize};

/// Plantilla «Automática» (D36): la IA elige la estructura entre las demás.
pub const AUTOMATIC: &str = "automatica";
pub const DEFAULT_TEMPLATE: &str = AUTOMATIC;
/// La que se usa con un identificador desconocido o si la IA no sabe cuál elegir.
pub const FALLBACK_TEMPLATE: &str = "reunion";

const AUTOMATIC_INFO: StaticInfo = StaticInfo {
    id: AUTOMATIC,
    name: "Automática",
    description: "La IA elige la estructura que encaja con cada reunión",
};

const AUTOMATIC_MARK: &str = "plantilla";

/// Plantilla para la interfaz, con su estructura para poder duplicarla.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Vacía en «Automática», que no tiene estructura propia.
    pub structure: String,
    /// Escrita por el usuario (D37).
    pub custom: bool,
}

/// Plantilla escrita por el usuario en Ajustes (D37).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomTemplate {
    pub id: String,
    pub name: String,
    /// Para qué tipo de reunión es; también ayuda a «Automática» a elegirla.
    #[serde(default)]
    pub description: String,
    pub structure: String,
}

struct StaticInfo {
    id: &'static str,
    name: &'static str,
    description: &'static str,
}

impl StaticInfo {
    fn to_info(&self, structure: &str) -> TemplateInfo {
        TemplateInfo {
            id: self.id.into(),
            name: self.name.into(),
            description: self.description.into(),
            structure: structure.into(),
            custom: false,
        }
    }
}

struct Template {
    info: StaticInfo,
    structure: &'static str,
}

const TEMPLATES: &[Template] = &[
    Template {
        info: StaticInfo {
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
        info: StaticInfo {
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
        info: StaticInfo {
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
        info: StaticInfo {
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
        info: StaticInfo {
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
        info: StaticInfo {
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

/// Plantillas disponibles, en el orden en que se muestran: «Automática», las de serie
/// y las propias.
pub fn list(custom: &[CustomTemplate]) -> Vec<TemplateInfo> {
    let mut all = vec![AUTOMATIC_INFO.to_info("")];
    all.extend(TEMPLATES.iter().map(|t| t.info.to_info(t.structure)));
    all.extend(custom.iter().map(|c| TemplateInfo {
        id: c.id.clone(),
        name: c.name.clone(),
        description: c.description.clone(),
        structure: c.structure.clone(),
        custom: true,
    }));
    all
}

/// Si el identificador es de una plantilla de serie (incluida «Automática»).
pub fn is_builtin(id: &str) -> bool {
    id == AUTOMATIC || TEMPLATES.iter().any(|t| t.info.id == id)
}

/// Plantillas con estructura: todas menos «Automática».
fn concrete(custom: &[CustomTemplate]) -> Vec<TemplateInfo> {
    list(custom).into_iter().filter(|t| t.id != AUTOMATIC).collect()
}

/// Si es una plantilla con estructura propia (no «Automática» ni desconocida).
pub fn is_concrete(id: &str, custom: &[CustomTemplate]) -> bool {
    concrete(custom).iter().any(|t| t.id == id)
}

/// Lo que se pide a la IA para una plantilla. Un identificador desconocido (por
/// ejemplo, una plantilla propia borrada) usa la de reunión; «Automática» incluye
/// todas para que elija.
pub fn structure(id: &str, custom: &[CustomTemplate]) -> String {
    if id == AUTOMATIC {
        return automatic_structure(custom);
    }
    let all = concrete(custom);
    let template = all
        .iter()
        .find(|t| t.id == id)
        .or_else(|| all.iter().find(|t| t.id == FALLBACK_TEMPLATE))
        .expect("la plantilla de reunión existe");
    format!("Usa esta estructura:\n\n{}", with_title(&template.structure))
}

/// Las notas necesitan un título `# …` para titular la reunión: si una plantilla
/// propia no lo trae, se añade.
fn with_title(structure: &str) -> String {
    let structure = structure.trim();
    if structure.starts_with("# ") {
        structure.to_string()
    } else {
        format!("# <Título breve y descriptivo de la reunión>\n\n{structure}")
    }
}

fn automatic_structure(custom: &[CustomTemplate]) -> String {
    let attr = |text: &str| text.replace('"', "'");
    let mut text = String::from(
        "Elige la plantilla que mejor encaje con esta reunión y sigue su estructura. Si ninguna \
         encaja claramente, usa la de reunión.\n",
    );
    for t in concrete(custom) {
        text.push_str(&format!(
            "\n<plantilla id=\"{}\" nombre=\"{}\" para=\"{}\">\n{}\n</plantilla>\n",
            attr(&t.id),
            attr(&t.name),
            attr(&t.description),
            with_title(&t.structure)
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
pub fn split_used(markdown: &str, custom: &[CustomTemplate]) -> (String, Option<String>) {
    let (notes, used) = super::prompts::take_comment(markdown, AUTOMATIC_MARK);
    let used = used.map(|u| u.trim().trim_matches('`').to_string());
    (notes, used.filter(|u| is_concrete(u, custom)))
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
        assert_eq!(list(&[])[0].id, AUTOMATIC);
        assert_eq!(DEFAULT_TEMPLATE, AUTOMATIC);
        let text = structure(AUTOMATIC, &[]);
        for t in TEMPLATES {
            assert!(text.contains(t.structure), "{}", t.info.id);
            assert!(text.contains(&format!("id=\"{}\"", t.info.id)));
        }
        assert!(text.contains("<!-- plantilla: daily -->"));
        assert!(!is_concrete(AUTOMATIC, &[]));
    }

    #[test]
    fn the_chosen_template_is_split_from_the_notes() {
        let (notes, used) = split_used("# Daily\n\n## Por persona\n…\n\n<!-- plantilla: daily -->\n", &[]);
        assert_eq!(notes, "# Daily\n\n## Por persona\n…");
        assert_eq!(used.as_deref(), Some("daily"));
        let (_, unknown) = split_used("# Notas\n<!-- plantilla: inventada -->", &[]);
        assert_eq!(unknown, None);
        let (same, none) = split_used("# Notas", &[]);
        assert_eq!((same.as_str(), none), ("# Notas", None));
    }

    #[test]
    fn ids_are_unique_and_default_exists() {
        let all = list(&[]);
        let ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len());
        assert!(ids.contains(&DEFAULT_TEMPLATE));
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
        let all = list(&custom);
        let last = all.last().unwrap();
        assert!(last.custom && last.id == "propia-retro");
        assert!(all.iter().filter(|t| !t.custom).all(|t| is_builtin(&t.id)));
        assert!(!is_builtin("propia-retro"));

        let own = structure("propia-retro", &custom);
        assert!(own.contains("# <Título breve"), "{own}");
        assert!(own.contains("## Acciones"));
        let auto = structure(AUTOMATIC, &custom);
        assert!(auto.contains("id=\"propia-retro\" nombre=\"Retro 'ágil'\" para=\"Retrospectiva del sprint\""), "{auto}");
        assert_eq!(split_used("# R\n<!-- plantilla: propia-retro -->", &custom).1.as_deref(), Some("propia-retro"));
        // Borrada, vuelve a la de reunión.
        assert_eq!(structure("propia-retro", &[]), structure(FALLBACK_TEMPLATE, &[]));
    }

    #[test]
    fn unknown_template_falls_back_to_meeting() {
        assert_eq!(structure("no-existe", &[]), structure(FALLBACK_TEMPLATE, &[]));
        assert!(structure("daily", &[]).contains("Bloqueos"));
    }
}
