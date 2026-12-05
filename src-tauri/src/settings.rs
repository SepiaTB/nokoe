//! Ajustes de la app (JSON en la carpeta de configuración) y claves de API
//! (Llavero de macOS, nunca en ficheros).

use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::notes::templates::{self, CustomTemplate};

const KEYCHAIN_SERVICE: &str = "com.meetingnotes.desktop";

/// Proveedor de IA para generar las notas (decisiones D7 y D21).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum NotesProvider {
    /// Claude Code en modo no interactivo (`claude -p`), con la sesión del usuario.
    #[default]
    ClaudeCli,
    /// API de Anthropic (Claude) con API key.
    Anthropic,
    /// Servidor local compatible con la API de OpenAI (Ollama, LM Studio…), sin clave.
    Local,
    /// Servicio en la nube compatible con la API de OpenAI (Gemini, OpenRouter, Groq…),
    /// con API key.
    OpenaiCompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Generar notas con IA. Si está apagado, solo se transcribe.
    pub notes_enabled: bool,
    pub notes_provider: NotesProvider,
    pub anthropic_model: String,
    pub local_base_url: String,
    pub local_model: String,
    pub openai_base_url: String,
    pub openai_model: String,
    /// Generar las notas automáticamente al parar la grabación.
    pub auto_notes: bool,
    /// Actualizar unas notas parciales mientras dura la reunión.
    pub live_notes: bool,
    pub live_notes_interval_min: u32,
    /// Instrucciones extra para las notas (formato, idioma, enfoque…).
    pub notes_instructions: String,
    /// Nombres propios y términos que suelen aparecer, para que la IA corrija la
    /// transcripción (separados por comas o saltos de línea).
    pub vocabulary: String,
    /// Nombre de quien usa la app, para que las notas lo usen en lugar de «Yo».
    pub user_name: String,
    /// Separar las voces de «Otros» al terminar cada reunión (D31).
    pub diarization_enabled: bool,
    /// Plantilla de notas por defecto (D32).
    pub default_template: String,
    /// Plantillas de notas escritas por el usuario (D37).
    pub custom_templates: Vec<CustomTemplate>,
    /// Carpeta a la que se exporta cada reunión al generar sus notas (D38). Vacía:
    /// no se exporta.
    pub export_folder: String,
    /// Modelo de transcripción (D40), del catálogo de `models.rs`.
    pub speech_model: String,
    /// Idioma de la transcripción para Whisper («ca», «es»…); vacío: automático.
    /// Parakeet lo detecta siempre solo.
    pub transcription_language: String,
    /// Idiomas que usa el usuario, para recomendar modelos (D40).
    pub languages: Vec<String>,
    /// Versión del formato de los ajustes, para migrar los antiguos (ver `migrate`).
    pub version: u32,
}

/// Versión actual del formato de los ajustes.
const SETTINGS_VERSION: u32 = 1;

impl Default for Settings {
    fn default() -> Self {
        Self {
            notes_enabled: false,
            notes_provider: NotesProvider::ClaudeCli,
            anthropic_model: "claude-opus-5-5".to_string(),
            local_base_url: "http://localhost:11434/v1".to_string(),
            local_model: String::new(),
            openai_base_url: String::new(),
            openai_model: String::new(),
            auto_notes: true,
            live_notes: false,
            live_notes_interval_min: 3,
            notes_instructions: String::new(),
            vocabulary: String::new(),
            user_name: String::new(),
            diarization_enabled: true,
            default_template: templates::DEFAULT_TEMPLATE.to_string(),
            custom_templates: Vec::new(),
            export_folder: String::new(),
            speech_model: crate::models::DEFAULT_SPEECH_MODEL.to_string(),
            transcription_language: String::new(),
            languages: vec!["es".into(), "en".into()],
            version: SETTINGS_VERSION,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Settings::default();
        };
        serde_json::from_str::<Value>(&raw)
            .map(migrate)
            .and_then(serde_json::from_value)
            .unwrap_or_else(|e| {
                log::warn!("Ajustes ilegibles, se usan los de por defecto: {e}");
                Settings::default()
            })
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if self.live_notes_interval_min == 0 || self.live_notes_interval_min > 60 {
            return Err(anyhow!("El intervalo de notas en vivo debe estar entre 1 y 60 minutos"));
        }
        if self.anthropic_model.trim().is_empty() {
            return Err(anyhow!("Indica un modelo de Claude"));
        }
        let mut ids = std::collections::HashSet::new();
        for t in &self.custom_templates {
            if t.name.trim().is_empty() {
                return Err(anyhow!("Cada plantilla propia necesita un nombre"));
            }
            if t.structure.trim().is_empty() {
                return Err(anyhow!("La plantilla «{}» no tiene estructura", t.name.trim()));
            }
            if t.id.trim().is_empty() || templates::is_builtin(&t.id) || !ids.insert(t.id.as_str()) {
                return Err(anyhow!("La plantilla «{}» tiene un identificador no válido", t.name.trim()));
            }
        }
        Ok(())
    }
}

/// Ajustes de versiones anteriores:
/// - «none» era un proveedor más y ahora es `notesEnabled: false` (D21).
/// - Versión 1 (0.7.0): la plantilla por defecto pasa de «Reunión» a «Automática» (D36).
///   Hasta entonces nadie la había elegido a propósito: era la única por defecto.
fn migrate(mut value: Value) -> Value {
    if let Some(obj) = value.as_object_mut() {
        let version = obj.get("version").and_then(Value::as_u64).unwrap_or(0);
        if version < 1 && obj.get("defaultTemplate").and_then(Value::as_str) == Some("reunion") {
            obj.insert("defaultTemplate".into(), Value::from(templates::AUTOMATIC));
        }
        obj.insert("version".into(), Value::from(SETTINGS_VERSION));
        if !obj.contains_key("notesEnabled") {
            let provider = obj.get("notesProvider").and_then(Value::as_str).unwrap_or("none");
            let enabled = provider != "none";
            if !enabled {
                obj.remove("notesProvider");
            }
            obj.insert("notesEnabled".into(), Value::Bool(enabled));
        }
    }
    value
}

pub fn settings_path(config_dir: &Path) -> PathBuf {
    config_dir.join("settings.json")
}

/// Claves guardadas en el Llavero.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SecretKind {
    AnthropicApiKey,
    OpenaiApiKey,
}

impl SecretKind {
    fn account(&self) -> &'static str {
        match self {
            SecretKind::AnthropicApiKey => "anthropic-api-key",
            SecretKind::OpenaiApiKey => "openai-api-key",
        }
    }
}

fn entry(kind: SecretKind) -> Result<keyring::Entry> {
    keyring::Entry::new(KEYCHAIN_SERVICE, kind.account())
        .map_err(|e| anyhow!("No se pudo acceder al Llavero: {e}"))
}

pub fn set_secret(kind: SecretKind, value: &str) -> Result<()> {
    let value = value.trim();
    if value.is_empty() {
        return delete_secret(kind);
    }
    entry(kind)?
        .set_password(value)
        .map_err(|e| anyhow!("No se pudo guardar la clave en el Llavero: {e}"))
}

pub fn get_secret(kind: SecretKind) -> Option<String> {
    entry(kind).ok()?.get_password().ok()
}

pub fn has_secret(kind: SecretKind) -> bool {
    get_secret(kind).is_some()
}

pub fn delete_secret(kind: SecretKind) -> Result<()> {
    match entry(kind)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(anyhow!("No se pudo borrar la clave del Llavero: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_survive_partial_json() {
        let s: Settings = serde_json::from_str(r#"{"notesProvider":"claude-cli"}"#).unwrap();
        assert_eq!(s.notes_provider, NotesProvider::ClaudeCli);
        assert_eq!(s.anthropic_model, "claude-opus-5-5");
        assert_eq!(s.live_notes_interval_min, 3);
    }

    #[test]
    fn old_none_provider_becomes_disabled_notes() {
        let s: Settings = serde_json::from_value(migrate(serde_json::json!({
            "notesProvider": "none",
            "vocabulary": "Parakeet"
        })))
        .unwrap();
        assert!(!s.notes_enabled);
        assert_eq!(s.notes_provider, NotesProvider::ClaudeCli);
        assert_eq!(s.vocabulary, "Parakeet");
    }

    #[test]
    fn old_provider_keeps_notes_enabled() {
        let s: Settings =
            serde_json::from_value(migrate(serde_json::json!({ "notesProvider": "anthropic" }))).unwrap();
        assert!(s.notes_enabled);
        assert_eq!(s.notes_provider, NotesProvider::Anthropic);
    }

    #[test]
    fn old_meeting_template_default_becomes_automatic_once() {
        let old = migrate(serde_json::json!({ "defaultTemplate": "reunion" }));
        assert_eq!(old["defaultTemplate"], "automatica");
        assert_eq!(old["version"], 1);
        let chosen = migrate(serde_json::json!({ "defaultTemplate": "reunion", "version": 1 }));
        assert_eq!(chosen["defaultTemplate"], "reunion");
        let daily = migrate(serde_json::json!({ "defaultTemplate": "daily" }));
        assert_eq!(daily["defaultTemplate"], "daily");
    }

    #[test]
    fn custom_templates_are_validated() {
        let template = |id: &str, name: &str, structure: &str| CustomTemplate {
            id: id.into(),
            name: name.into(),
            description: String::new(),
            structure: structure.into(),
        };
        let mut s = Settings::default();
        s.custom_templates = vec![template("propia-1", "Retro", "## Bien")];
        assert!(s.validate().is_ok());
        for bad in [
            template("propia-2", " ", "## Bien"),
            template("propia-2", "Retro", "  "),
            template("daily", "Retro", "## Bien"),
            template("propia-1", "Otra", "## Bien"),
        ] {
            s.custom_templates = vec![template("propia-1", "Retro", "## Bien"), bad];
            assert!(s.validate().is_err());
        }
    }

    #[test]
    fn roundtrip_file() {
        let path = std::env::temp_dir().join(format!("mn-settings-{}.json", std::process::id()));
        let s = Settings {
            notes_enabled: true,
            notes_provider: NotesProvider::Local,
            live_notes: true,
            ..Default::default()
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn invalid_interval_is_rejected() {
        let s = Settings {
            live_notes_interval_min: 0,
            ..Default::default()
        };
        assert!(s.validate().is_err());
    }
}
