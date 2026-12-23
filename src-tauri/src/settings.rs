//! App settings (JSON in the config folder) and API keys (macOS Keychain, never
//! in files).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::notes::providers;
use crate::notes::templates::{self, CustomTemplate};

/// The app identifier (D70). The keys of meeting-notes are moved here by `rename`.
pub const KEYCHAIN_SERVICE: &str = "app.nokoe";

/// What the user chose in one AI connector (D51). Empty fields use the connector's
/// default (see `notes::providers`). The API keys are not here: they live in the
/// Keychain.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ConnectorConfig {
    pub base_url: String,
    pub model: String,
    /// Reasoning (effort) level.
    pub reasoning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Generate notes with AI. When off, the app only transcribes.
    pub notes_enabled: bool,
    /// Id of the AI connector (D51), one of `notes::providers::CONNECTORS`.
    pub notes_provider: String,
    /// Settings of each connector, by id.
    pub connectors: BTreeMap<String, ConnectorConfig>,
    /// Generate the notes on their own after each recording, import or re-transcription (D82). Off for new installs; otherwise the notes are generated from the transcript's "Generate notes".
    pub auto_notes: bool,
    /// Keep partial notes updated while the meeting goes on.
    pub live_notes: bool,
    pub live_notes_interval_min: u32,
    /// Extra instructions for the notes (format, language, focus…).
    pub notes_instructions: String,
    /// Proper names and terms that come up often, so the AI can fix the transcript
    /// (separated by commas or line breaks).
    pub vocabulary: String,
    /// Name of the person using the app, so the notes use it instead of "Me".
    pub user_name: String,
    /// Separate the voices in "Others" when each meeting ends (D31).
    pub diarization_enabled: bool,
    /// Default notes template (D32).
    pub default_template: String,
    /// Notes templates written by the user (D37).
    pub custom_templates: Vec<CustomTemplate>,
    /// Folder each meeting is exported to when its notes are generated (D38). Empty:
    /// no export.
    pub export_folder: String,
    /// Transcription model (D40), from the catalog in `models.rs`.
    pub speech_model: String,
    /// Transcription language for Whisper ("ca", "es"…); empty: automatic.
    /// Parakeet always detects it on its own.
    pub transcription_language: String,
    /// Languages the user speaks, to recommend models (D40).
    pub languages: Vec<String>,
    /// App language ("en", "es"…) for the window, the menu bar menu and the AI notes;
    /// empty: the system's (D48, see `i18n`).
    pub app_language: String,
    /// The microphone to record, by device name; empty: the system's default. If it
    /// is not connected, the default is used.
    pub microphone: String,
    /// Fixes for words the transcription keeps getting wrong, one `wrong = right` per
    /// line, applied to the transcript itself (`transcription::corrections`).
    pub corrections: String,
    /// Offer to record when a watched app opens the microphone, and stop when the
    /// call ends (D64). On macOS and Windows.
    pub meeting_detection: bool,
    /// The apps that count as a meeting, ids from `detection::MEETING_APPS`.
    pub detection_apps: Vec<String>,
    /// The first-run setup was finished or skipped (D84). `migrate` sets it for
    /// settings from earlier versions, and `AppState::new` for installs that already
    /// have a model or a transcript, so people who already use the app never see it.
    pub setup_done: bool,
    /// Settings format version, to migrate old settings (see `migrate`).
    pub version: u32,
}

/// Current settings format version.
const SETTINGS_VERSION: u32 = 4;

impl Default for Settings {
    fn default() -> Self {
        Self {
            notes_enabled: false,
            notes_provider: "claude-cli".to_string(),
            connectors: BTreeMap::new(),
            auto_notes: false,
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
            app_language: String::new(),
            microphone: String::new(),
            corrections: String::new(),
            meeting_detection: false,
            detection_apps: crate::detection::DEFAULT_APPS.iter().map(|a| a.to_string()).collect(),
            setup_done: false,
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
                log::warn!("Unreadable settings, using the defaults: {e}");
                Settings::default()
            })
    }

    /// Saves them whole or not at all (`write_atomic`): a save that fails halfway (a full
    /// disk) must not leave a file that reads as the defaults the next time.
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        crate::meetings::write_atomic(path, serde_json::to_string_pretty(self)?.as_bytes())
    }

    pub fn validate(&self) -> Result<()> {
        if self.live_notes_interval_min == 0 || self.live_notes_interval_min > 60 {
            return Err(anyhow!(tr!("errors.liveInterval")));
        }
        if !crate::models::is_language_code(&self.transcription_language) {
            return Err(anyhow!(tr!("errors.invalidLanguage", value = self.transcription_language)));
        }
        if providers::find(&self.notes_provider).is_none() {
            return Err(anyhow!(tr!("errors.unknownProvider", id = self.notes_provider)));
        }
        // Models and levels of the command line connectors go as arguments.
        for connector in providers::CONNECTORS.iter().filter(|c| c.kind == providers::Kind::Cli) {
            let saved = self.connectors.get(connector.id).cloned().unwrap_or_default();
            for value in [&saved.model, &saved.reasoning] {
                if !providers::is_safe_arg(value.trim()) {
                    return Err(anyhow!(tr!("errors.invalidArg", value = value)));
                }
            }
        }
        let mut ids = std::collections::HashSet::new();
        for t in &self.custom_templates {
            if t.name.trim().is_empty() {
                return Err(anyhow!(tr!("errors.templateName")));
            }
            if t.structure.trim().is_empty() {
                return Err(anyhow!(tr!("errors.templateStructure", name = t.name.trim())));
            }
            if t.id.trim().is_empty() || templates::is_builtin(&t.id) || !ids.insert(t.id.as_str()) {
                return Err(anyhow!(tr!("errors.templateId", name = t.name.trim())));
            }
        }
        Ok(())
    }
}

/// Settings from earlier versions:
/// - "none" used to be one more provider and is now `notesEnabled: false` (D21).
/// - Version 1 (0.7.0): the default template changes from "Reunión" (meeting) to
///   "Automática" (automatic) (D36). Until then nobody had chosen it on purpose: it
///   was the only default.
/// - Version 2 (D60): the fields of each provider (`anthropicModel`, `localBaseUrl`,
///   `localModel`, `openaiBaseUrl`, `openaiModel`) move into `connectors.<id>`, so
///   whoever had a provider, a server or a model keeps it. The API keys were already
///   in the Keychain, under the same accounts.
/// - Version 3 (D82): `autoNotes` is off by default; from an earlier version it stays on only if notes are on.
/// - Version 4 (D84): `setupDone` arrives; a settings file from an earlier version belongs to someone who has used the app, so it is `true`.
fn migrate(mut value: Value) -> Value {
    if let Some(obj) = value.as_object_mut() {
        let version = obj.get("version").and_then(Value::as_u64).unwrap_or(0);
        if version < 1 && obj.get("defaultTemplate").and_then(Value::as_str) == Some("reunion") {
            obj.insert("defaultTemplate".into(), Value::from(templates::AUTOMATIC));
        }
        if version < 2 {
            migrate_connectors(obj);
        }
        // Before the version 3 step, which reads `notesEnabled`.
        if !obj.contains_key("notesEnabled") {
            let provider = obj.get("notesProvider").and_then(Value::as_str).unwrap_or("none");
            let enabled = provider != "none";
            if !enabled {
                obj.remove("notesProvider");
            }
            obj.insert("notesEnabled".into(), Value::Bool(enabled));
        }
        if version < 3 {
            // Decided by the maintainer (D82): automatic notes stay for whoever uses notes,
            // and go off for whoever has them off, so turning notes on later is on demand.
            let notes_on = obj.get("notesEnabled").and_then(Value::as_bool).unwrap_or(false);
            let auto = obj.get("autoNotes").and_then(Value::as_bool).unwrap_or(true);
            obj.insert("autoNotes".into(), Value::Bool(notes_on && auto));
        }
        if version < 4 && !obj.contains_key("setupDone") {
            obj.insert("setupDone".into(), Value::Bool(true));
        }
        obj.insert("version".into(), Value::from(SETTINGS_VERSION));
    }
    value
}

/// Version 2: per-provider fields into `connectors`.
fn migrate_connectors(obj: &mut serde_json::Map<String, Value>) {
    const MOVED: [(&str, &str, &str); 5] = [
        ("anthropicModel", "anthropic", "model"),
        ("localBaseUrl", "local", "baseUrl"),
        ("localModel", "local", "model"),
        ("openaiBaseUrl", "openai-compatible", "baseUrl"),
        ("openaiModel", "openai-compatible", "model"),
    ];
    let mut connectors = match obj.remove("connectors") {
        Some(Value::Object(map)) => map,
        _ => Default::default(),
    };
    for (old, id, field) in MOVED {
        let Some(value) = obj.remove(old) else { continue };
        if value.as_str().is_some_and(|v| !v.trim().is_empty()) {
            let entry = connectors.entry(id).or_insert_with(|| Value::Object(Default::default()));
            if let Some(entry) = entry.as_object_mut() {
                entry.insert(field.into(), value);
            }
        }
    }
    obj.insert("connectors".into(), Value::Object(connectors));
}

pub fn settings_path(config_dir: &Path) -> PathBuf {
    config_dir.join("settings.json")
}

/// Keychain entry of an API key (`account` is one of `providers::secret_accounts`).
fn entry(account: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(KEYCHAIN_SERVICE, account).map_err(|e| anyhow!(tr!("errors.keychainAccess", error = e)))
}

/// Only the accounts of the connectors can be written, whatever the window asks.
fn known(account: &str) -> Result<()> {
    if providers::secret_accounts().contains(&account) {
        Ok(())
    } else {
        Err(anyhow!(tr!("errors.unknownKey", account = account)))
    }
}

pub fn set_secret(account: &str, value: &str) -> Result<()> {
    known(account)?;
    let value = value.trim();
    if value.is_empty() {
        return delete_secret(account);
    }
    entry(account)?
        .set_password(value)
        .map_err(|e| anyhow!(tr!("errors.keychainSave", error = e)))
}

pub fn get_secret(account: &str) -> Option<String> {
    entry(account).ok()?.get_password().ok()
}

pub fn has_secret(account: &str) -> bool {
    get_secret(account).is_some()
}

pub fn delete_secret(account: &str) -> Result<()> {
    known(account)?;
    match entry(account)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(anyhow!(tr!("errors.keychainDelete", error = e))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcription_language_is_a_short_code() {
        let mut settings = Settings::default();
        for ok in ["", "es", "ca", "yue"] {
            settings.transcription_language = ok.into();
            assert!(settings.validate().is_ok(), "{ok:?}");
        }
        for bad in ["e\0s", "ES", "spanish", "e", "--language"] {
            settings.transcription_language = bad.into();
            assert!(settings.validate().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn defaults_survive_partial_json() {
        let s: Settings = serde_json::from_str(r#"{"notesProvider":"claude-cli"}"#).unwrap();
        assert_eq!(s.notes_provider, "claude-cli");
        assert!(s.connectors.is_empty());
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
        assert_eq!(s.notes_provider, "claude-cli");
        assert_eq!(s.vocabulary, "Parakeet");
    }

    #[test]
    fn old_provider_keeps_notes_enabled() {
        let s: Settings =
            serde_json::from_value(migrate(serde_json::json!({ "notesProvider": "anthropic" }))).unwrap();
        assert!(s.notes_enabled);
        assert_eq!(s.notes_provider, "anthropic");
    }

    #[test]
    fn provider_fields_move_into_connectors_and_are_kept() {
        let old = serde_json::json!({
            "notesProvider": "openai-compatible",
            "anthropicModel": "claude-sonnet-5-5",
            "localBaseUrl": "http://localhost:1234/v1",
            "localModel": "",
            "openaiBaseUrl": "https://api.groq.com/openai/v1",
            "openaiModel": "llama-3.3-70b",
            "vocabulary": "Tauri"
        });
        let s: Settings = serde_json::from_value(migrate(old.clone())).unwrap();
        assert_eq!(s.notes_provider, "openai-compatible");
        assert!(s.notes_enabled);
        assert_eq!(s.connectors["anthropic"].model, "claude-sonnet-5-5");
        assert_eq!(s.connectors["local"].base_url, "http://localhost:1234/v1");
        assert_eq!(s.connectors["openai-compatible"].base_url, "https://api.groq.com/openai/v1");
        assert_eq!(s.connectors["openai-compatible"].model, "llama-3.3-70b");
        assert_eq!(s.vocabulary, "Tauri");
        assert_eq!(s.version, SETTINGS_VERSION);
        // An empty field is not copied: the connector keeps its default.
        assert!(s.connectors["local"].model.is_empty());

        // It runs once: the new format is left alone, and so is a file with no provider fields.
        let migrated = migrate(old);
        assert_eq!(migrate(migrated.clone()), migrated);
        assert!(migrate(serde_json::json!({ "version": 1 }))["connectors"].as_object().unwrap().is_empty());
    }

    #[test]
    fn settings_from_before_the_setup_count_as_done() {
        assert_eq!(migrate(serde_json::json!({ "version": 2 }))["setupDone"], true);
        assert_eq!(migrate(serde_json::json!({}))["setupDone"], true);
        // Version 3 (notes on demand, D82) came before the setup: its files count as done too.
        assert_eq!(migrate(serde_json::json!({ "version": 3 }))["setupDone"], true);
        assert_eq!(
            migrate(serde_json::json!({ "version": 4, "setupDone": false }))["setupDone"],
            false
        );
        assert!(!Settings::default().setup_done);
        let s: Settings = serde_json::from_value(migrate(serde_json::json!({ "version": 2 }))).unwrap();
        assert!(s.setup_done);
        assert_eq!(s.version, SETTINGS_VERSION);
    }

    #[test]
    fn new_installs_generate_notes_on_demand() {
        let s = Settings::default();
        assert!(!s.auto_notes);
        assert_eq!(s.version, SETTINGS_VERSION);
    }

    #[test]
    fn older_settings_keep_automatic_notes_only_with_notes_on() {
        let load = |v: Value| serde_json::from_value::<Settings>(migrate(v)).unwrap();
        assert!(load(serde_json::json!({ "version": 2, "notesEnabled": true })).auto_notes);
        // From before D21 (no version, no `notesEnabled`): a provider other than "none" means notes on.
        let before_d21 = load(serde_json::json!({ "notesProvider": "anthropic" }));
        assert!(before_d21.notes_enabled && before_d21.auto_notes);
        let before_d21_off = load(serde_json::json!({ "notesProvider": "none" }));
        assert!(!before_d21_off.notes_enabled && !before_d21_off.auto_notes);
        assert!(!load(serde_json::json!({ "version": 2, "notesEnabled": false, "autoNotes": true })).auto_notes);
        assert!(!load(serde_json::json!({ "version": 2, "autoNotes": false })).auto_notes);
        assert!(!load(serde_json::json!({ "version": 3 })).auto_notes);

        let v2 = serde_json::json!({ "version": 2 });
        assert_eq!(migrate(migrate(v2.clone())), migrate(v2));

        // Through the real entry point: a version 2 file read by `Settings::load`.
        let path = std::env::temp_dir().join(format!("mn-settings-v2-{}.json", std::process::id()));
        std::fs::write(&path, r#"{ "version": 2, "notesEnabled": false, "autoNotes": true }"#).unwrap();
        let loaded = Settings::load(&path);
        std::fs::remove_file(&path).ok();
        assert!(!loaded.auto_notes);
        assert_eq!(loaded.version, SETTINGS_VERSION);
    }

    #[test]
    fn unknown_provider_and_unsafe_arguments_are_rejected() {
        let mut s = Settings::default();
        assert!(s.validate().is_ok());
        s.notes_provider = "nope".into();
        assert!(s.validate().is_err());
        s.notes_provider = "codex-cli".into();
        s.connectors.insert(
            "codex-cli".into(),
            ConnectorConfig {
                model: "--sandbox danger-full-access".into(),
                ..Default::default()
            },
        );
        assert!(s.validate().is_err());
    }

    #[test]
    fn old_meeting_template_default_becomes_automatic_once() {
        let old = migrate(serde_json::json!({ "defaultTemplate": "reunion" }));
        assert_eq!(old["defaultTemplate"], "automatica");
        assert_eq!(old["version"], SETTINGS_VERSION);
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
            notes_provider: "local".into(),
            live_notes: true,
            ..Default::default()
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn a_save_that_fails_keeps_the_settings_file() {
        let dir = std::env::temp_dir().join(format!("nokoe-settings-kept-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = settings_path(&dir);
        let saved = Settings { corrections: "Ikker = Iker".into(), ..Default::default() };
        saved.save(&path).unwrap();
        // A folder where the temporary file goes: the new settings cannot be written.
        std::fs::create_dir(path.with_extension("tmp")).unwrap();
        assert!(Settings::default().save(&path).is_err());
        assert_eq!(Settings::load(&path), saved);
        std::fs::remove_dir_all(dir).ok();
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
