//! Plantillas de notas por tipo de reunión (D32): cada una es la estructura que se
//! pide a la IA. Todas empiezan con un título `# …`, que se usa como título de la
//! reunión.

use serde::Serialize;

pub const DEFAULT_TEMPLATE: &str = "reunion";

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

/// Plantillas disponibles, en el orden en que se muestran.
pub fn list() -> Vec<TemplateInfo> {
    TEMPLATES.iter().map(|t| t.info.clone()).collect()
}

/// Estructura de una plantilla. Un identificador desconocido usa la de reunión.
pub fn structure(id: &str) -> &'static str {
    TEMPLATES
        .iter()
        .find(|t| t.info.id == id)
        .unwrap_or(&TEMPLATES[0])
        .structure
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
        assert_eq!(structure("no-existe"), structure(DEFAULT_TEMPLATE));
        assert!(structure("daily").contains("Bloqueos"));
    }
}
