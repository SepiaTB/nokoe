//! The app language for the core's texts (D48, D57): the menu bar menu, the default
//! titles and the messages that reach the window.
//!
//! They come from the same files as the UI (`src/i18n/locales/<code>.json`), built
//! into the binary. English is the fallback for a missing key or an unknown language.
//! The language is the one in the settings (`appLanguage`) or, if it is empty, the
//! system's, resolved the same way as in the UI.
//!
//! ```ignore
//! anyhow!(tr!("errors.alreadyRecording"));
//! tr!("errors.startFailed", error = e);
//! tr!("providers.models", count = 3);   // `models_one` or `models_other`
//! ```

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

use serde_json::Value;

/// Translation files. To add a language, add its file in `src/i18n/locales/` and a
/// line here (a test checks that every file is listed).
pub(crate) const LOCALES: &[(&str, &str)] = &[
    ("en", include_str!("../../src/i18n/locales/en.json")),
    ("es", include_str!("../../src/i18n/locales/es.json")),
    ("ca", include_str!("../../src/i18n/locales/ca.json")),
];

pub const DEFAULT_LANGUAGE: &str = "en";

static CURRENT: RwLock<&'static str> = RwLock::new(DEFAULT_LANGUAGE);

fn tables() -> &'static HashMap<&'static str, Value> {
    static TABLES: OnceLock<HashMap<&'static str, Value>> = OnceLock::new();
    TABLES.get_or_init(|| {
        LOCALES
            .iter()
            .map(|(code, json)| (*code, serde_json::from_str(json).expect("valid translation file")))
            .collect()
    })
}

/// Code of a supported language, as a `'static` value.
fn supported(code: &str) -> Option<&'static str> {
    LOCALES.iter().map(|(c, _)| *c).find(|c| *c == code)
}

/// The first supported language among the preferences ("es-ES", "ca_ES"…), or
/// English. The same rule as `resolveLanguage` in the UI.
pub fn resolve<S: AsRef<str>>(preferred: impl IntoIterator<Item = S>) -> &'static str {
    preferred
        .into_iter()
        .find_map(|tag| {
            let base = tag.as_ref().to_lowercase();
            let base = base.split(['-', '_']).next().unwrap_or_default().to_string();
            supported(&base)
        })
        .unwrap_or(DEFAULT_LANGUAGE)
}

/// The app language that matches the system's preferred languages.
pub fn system_language() -> &'static str {
    resolve(sys_locale::get_locales())
}

/// The language for a value of the `appLanguage` setting (empty: the system's).
pub fn effective(setting: &str) -> &'static str {
    match supported(setting.trim()) {
        Some(code) => code,
        None => system_language(),
    }
}

/// Changes the language of the core's texts. Called on startup and when the
/// settings are saved.
pub fn set_language(setting: &str) {
    let lang = effective(setting);
    *CURRENT.write().unwrap() = lang;
    log::info!("App language: {lang}");
}

pub fn current() -> &'static str {
    *CURRENT.read().unwrap()
}

/// The language's own name ("English", "Español"), from its file.
pub fn language_name(lang: &str) -> String {
    lookup(lang, "language.name").unwrap_or_else(|| lang.to_string())
}

/// Whether `lang` has its own text for `key` (without falling back to English).
pub fn has(lang: &str, key: &str) -> bool {
    lookup(lang, key).is_some()
}

fn lookup(lang: &str, key: &str) -> Option<String> {
    let mut value = tables().get(lang)?;
    for part in key.split('.') {
        value = value.get(part)?;
    }
    value.as_str().map(str::to_string)
}

/// The text for `key` in `lang` (or in English), with the `{{name}}` variables
/// replaced. With a `count` variable, it uses the plural form (`key_one` or
/// `key_other`). A missing key returns the key itself.
pub fn text(lang: &str, key: &str, args: &[(&str, String)]) -> String {
    let count = args.iter().find(|(name, _)| *name == "count").map(|(_, v)| v.as_str());
    let plural = count.map(|c| format!("{key}_{}", if c == "1" { "one" } else { "other" }));
    let find = |lang: &str| plural.as_deref().and_then(|k| lookup(lang, k)).or_else(|| lookup(lang, key));
    let mut out = find(lang).or_else(|| find(DEFAULT_LANGUAGE)).unwrap_or_else(|| key.to_string());
    for (name, value) in args {
        out = out.replace(&format!("{{{{{name}}}}}", name = name), value);
    }
    out
}

/// Text in the current language: `tr!("key")` or `tr!("key", name = value, …)`.
#[macro_export]
macro_rules! tr {
    ($key:expr) => {
        $crate::i18n::text($crate::i18n::current(), $key, &[])
    };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::text(
            $crate::i18n::current(),
            $key,
            &[$((stringify!($name), $value.to_string())),+],
        )
    };
}

/// Default title of a new recording or import ("Recording 2026-12-04 10:00"), in
/// the current language.
pub fn default_title(lang: &str, started_at: chrono::DateTime<chrono::Local>) -> String {
    let format = text(lang, "core.titleDateFormat", &[]);
    text(lang, "core.defaultTitle", &[("date", started_at.format(&format).to_string())])
}

/// Default title of a new quick note ("Quick note 2026-12-04 10:00", D59).
pub fn default_note_title(lang: &str, started_at: chrono::DateTime<chrono::Local>) -> String {
    let format = text(lang, "core.titleDateFormat", &[]);
    text(lang, "core.defaultNoteTitle", &[("date", started_at.format(&format).to_string())])
}

/// Whether the title is still the default one, in any language (it can be replaced
/// with the one from the notes).
pub fn is_default_title(title: &str, started_at: chrono::DateTime<chrono::Local>) -> bool {
    if LOCALES.iter().any(|(lang, _)| title == default_note_title(lang, started_at)) {
        return true;
    }
    // Before the app was translated (D48), they were always "Reunión del …".
    let legacy = format!("Reunión del {}", started_at.format("%d/%m/%Y %H:%M"));
    title == legacy || LOCALES.iter().any(|(lang, _)| title == default_title(lang, started_at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn every_locale_file_is_built_in_and_valid() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/i18n/locales");
        let mut files: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".json").map(str::to_string))
            .collect();
        files.sort();
        let mut listed: Vec<String> = LOCALES.iter().map(|(c, _)| c.to_string()).collect();
        listed.sort();
        assert_eq!(files, listed, "add the new language to LOCALES in i18n.rs");
        for (code, _) in LOCALES {
            assert!(tables().contains_key(code));
            assert!(!language_name(code).is_empty());
        }
    }

    /// The macOS permission prompts: English in Info.plist, and the same keys in every
    /// InfoPlist.strings that tauri.conf.json copies into the app (D57).
    #[test]
    fn permission_prompts_are_translated() {
        let plist = include_str!("../Info.plist");
        let keys = ["NSMicrophoneUsageDescription", "NSAudioCaptureUsageDescription"];
        for key in keys {
            assert!(plist.contains(&format!("<key>{key}</key>")), "{key} missing in Info.plist");
        }
        assert!(plist.contains("uses the microphone"), "the Info.plist texts are the English ones");
        assert!(plist.contains("captures the system audio"), "the Info.plist texts are the English ones");
        assert!(!plist.contains("micrófono"), "Info.plist still has Spanish in it");

        // English is the base language, and macOS is told about every language of the app.
        let after = |key: &str| {
            let rest = plist.split(&format!("<key>{key}</key>")).nth(1);
            rest.unwrap_or_else(|| panic!("{key} missing in Info.plist")).trim_start()
        };
        assert!(after("CFBundleDevelopmentRegion").starts_with("<string>en</string>"), "the base language must be en");
        let localizations = after("CFBundleLocalizations");
        assert!(localizations.starts_with("<array>"), "CFBundleLocalizations must be an array");
        let localizations = localizations.split("</array>").next().unwrap_or_default();
        for (code, _) in LOCALES {
            assert!(
                localizations.contains(&format!("<string>{code}</string>")),
                "{code} missing in CFBundleLocalizations in Info.plist"
            );
        }

        // Every other language has its InfoPlist.strings, copied into the app.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let bundled = &config["bundle"]["macOS"]["files"];
        let mut translated: Vec<String> =
            LOCALES.iter().map(|(code, _)| code.to_string()).filter(|code| code != DEFAULT_LANGUAGE).collect();
        for lang in &translated {
            let destination = format!("Resources/{lang}.lproj/InfoPlist.strings");
            let source = format!("locales/macos/{lang}.lproj/InfoPlist.strings");
            assert_eq!(
                bundled[&destination].as_str(),
                Some(source.as_str()),
                "tauri.conf.json does not copy {lang}.lproj into the app"
            );
            let strings = std::fs::read_to_string(dir.join(&source)).unwrap_or_else(|e| panic!("{source}: {e}"));
            for key in keys {
                let line = strings.lines().find(|l| l.starts_with(&format!("\"{key}\" = \"")));
                let line = line.unwrap_or_else(|| panic!("{key} missing in {lang}.lproj"));
                assert!(line.ends_with("\";"), "{lang}: {key} must end with \";");
            }
        }
        let mut folders: Vec<String> = std::fs::read_dir(dir.join("locales/macos"))
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".lproj").map(str::to_string))
            .collect();
        folders.sort();
        translated.sort();
        assert_eq!(folders, translated, "one locales/macos/<code>.lproj per language in LOCALES except English");
    }

    #[test]
    fn every_language_has_the_core_texts() {
        // Keys the core uses, in every file (the UI's test checks they all match English).
        for (lang, _) in LOCALES {
            for key in ["tray.quit", "tray.recording", "core.defaultTitle", "core.cliRecordingTitle", "core.cliRecordingBody", "errors.alreadyRecording", "errors.unknownPrivacyPane", "errors.soundTestRunning", "providers.models_other"] {
                assert!(lookup(lang, key).is_some(), "{lang}: {key}");
            }
        }
    }

    #[test]
    fn resolves_like_the_ui() {
        // Catalan first: the app is in Catalan; a language it lacks is skipped.
        assert_eq!(resolve(["ca-ES", "es-ES", "en-US"]), "ca");
        assert_eq!(resolve(["eu-ES", "es-ES", "en-US"]), "es");
        assert_eq!(resolve(["es_ES"]), "es");
        assert_eq!(resolve(["de-DE"]), "en");
        assert_eq!(resolve(Vec::<String>::new()), "en");
        assert_eq!(effective("es"), "es");
        assert!(supported(effective("")).is_some());
    }

    #[test]
    fn text_replaces_variables_and_picks_the_plural() {
        assert_eq!(text("es", "tray.recording", &[("elapsed", "01:05".into())]), "● Grabando · 01:05");
        assert_eq!(text("en", "providers.models", &[("count", "1".into())]), "1 model available");
        assert_eq!(text("es", "providers.models", &[("count", "3".into())]), "3 modelos disponibles");
        // Unknown language or key: English, or the key itself.
        assert_eq!(text("xx", "tray.quit", &[]), "Quit");
        assert_eq!(text("es", "does.not.exist", &[]), "does.not.exist");
        assert_eq!(language_name("es"), "Español");
    }

    #[test]
    fn default_titles_are_recognized_in_every_language() {
        let at = chrono::Local.with_ymd_and_hms(2026, 12, 4, 10, 30, 0).unwrap();
        assert_eq!(default_title("en", at), "Recording 2026-12-04 10:30");
        assert_eq!(default_title("es", at), "Grabación del 04/12/2026 10:30");
        for (lang, _) in LOCALES {
            assert!(is_default_title(&default_title(lang, at), at));
        }
        assert!(is_default_title("Reunión del 04/12/2026 10:30", at));
        assert_eq!(default_note_title("en", at), "Quick note 2026-12-04 10:30");
        assert_eq!(default_note_title("es", at), "Nota rápida del 04/12/2026 10:30");
        for (lang, _) in LOCALES {
            assert!(is_default_title(&default_note_title(lang, at), at));
        }
        assert!(!is_default_title("Recording studio plan", at));
    }

    #[test]
    fn every_date_format_is_valid() {
        // An invalid chrono format would panic when the menu or a title is built.
        let at = chrono::Local.with_ymd_and_hms(2026, 12, 4, 10, 30, 0).unwrap();
        for (lang, _) in LOCALES {
            for key in ["core.titleDateFormat", "core.shortDateFormat"] {
                let format = text(lang, key, &[]);
                assert!(!at.format(&format).to_string().is_empty(), "{lang}: {key}");
            }
        }
        assert_eq!(at.format(&text("en", "core.shortDateFormat", &[])).to_string(), "Dec 4");
    }
}
