//! Ajustes de la app (JSON en la carpeta de configuración) y claves de API
//! (Llavero de macOS, nunca en ficheros).

use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

const KEYCHAIN_SERVICE: &str = "com.meetingnotes.desktop";

/// Proveedor de IA para generar las notas (decisión D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum NotesProvider {
    /// Sin IA: solo transcripción.
    #[default]
    None,
    /// API de Anthropic (Claude) con API key.
    Anthropic,
    /// Servidor compatible con la API de OpenAI (Ollama, LM Studio…).
    OpenaiCompatible,
    /// Claude Code en modo no interactivo (`claude -p`), con la sesión del usuario.
    ClaudeCli,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub notes_provider: NotesProvider,
    pub anthropic_model: String,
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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            notes_provider: NotesProvider::None,
            anthropic_model: "claude-opus-5-5".to_string(),
            openai_base_url: "http://localhost:11434/v1".to_string(),
            openai_model: "llama3.1".to_string(),
            auto_notes: true,
            live_notes: false,
            live_notes_interval_min: 3,
            notes_instructions: String::new(),
            vocabulary: String::new(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_else(|e| {
                log::warn!("Ajustes ilegibles, se usan los de por defecto: {e}");
                Settings::default()
            }),
            Err(_) => Settings::default(),
        }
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
        Ok(())
    }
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
    fn roundtrip_file() {
        let path = std::env::temp_dir().join(format!("mn-settings-{}.json", std::process::id()));
        let s = Settings {
            notes_provider: NotesProvider::OpenaiCompatible,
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
