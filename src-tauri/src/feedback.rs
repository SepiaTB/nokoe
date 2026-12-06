//! What "Report a problem" (About) fills in: the system, the setup and the end of the
//! log. Nothing is sent from here: the window shows it, the user edits it, and the
//! browser opens GitHub's form.

use serde::Serialize;

use crate::settings::Settings;

/// Lines and characters of the log the window gets at most. The window drops more of
/// the oldest lines if the URL would be too long.
pub const LOG_TAIL_LINES: usize = 40;
pub const LOG_TAIL_CHARS: usize = 3_000;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackInfo {
    pub system: String,
    pub setup: String,
    pub log: String,
}

/// OS name, version and CPU architecture, e.g. "Mac OS 15.2.0 (aarch64)".
pub fn system_description() -> String {
    let info = os_info::get();
    format!("{} {} ({})", info.os_type(), info.version(), std::env::consts::ARCH)
}

/// Non-personal summary of the current setup, in English.
pub fn setup_description(settings: &Settings) -> String {
    let lang = if settings.transcription_language.is_empty() {
        "automatic"
    } else {
        settings.transcription_language.as_str()
    };
    let notes = if !settings.notes_enabled {
        "off".to_string()
    } else {
        let mut s = settings.notes_provider.clone();
        if let Some(cfg) = settings.connectors.get(&settings.notes_provider) {
            if !cfg.model.trim().is_empty() {
                s.push_str(&format!(", model {}", cfg.model.trim()));
            }
        }
        if settings.auto_notes {
            s.push_str(" (automatic)");
        }
        s
    };
    let on_off = |b: bool| if b { "on" } else { "off" };
    [
        format!("Transcription model: {}", settings.speech_model),
        format!("Transcription language: {lang}"),
        format!("AI notes: {notes}"),
        format!("Voice separation: {}", on_off(settings.diarization_enabled)),
        format!("Meeting detection: {}", on_off(settings.meeting_detection)),
    ]
    .join("\n")
}

/// `text` with every occurrence of `home` replaced by `~`, written with `/` or `\` and in
/// any ASCII case: Windows paths show up both ways and ignore case.
fn hide_home(text: &str, home: &str) -> String {
    // Both changes swap one ASCII byte for another, so a match found in the folded text
    // is the same byte range of `text`.
    let fold = |s: &str| s.replace('\\', "/").to_ascii_lowercase();
    let (haystack, needle) = (fold(text), fold(home));
    let mut hidden = String::with_capacity(text.len());
    let mut last = 0;
    for (start, _) in haystack.match_indices(needle.as_str()) {
        hidden.push_str(&text[last..start]);
        hidden.push('~');
        last = start + needle.len();
    }
    hidden.push_str(&text[last..]);
    hidden
}

/// Last lines of the log, with the home folder replaced by `~` and capped to
/// `max_lines` and `max_chars` (dropping whole lines from the start first).
pub fn log_tail(text: &str, home: Option<&str>, max_lines: usize, max_chars: usize) -> String {
    let redacted;
    let source = match home {
        Some(h) if h.len() > 1 => {
            redacted = hide_home(text, h);
            redacted.as_str()
        }
        _ => text,
    };

    let mut lines: Vec<&str> = source
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() > max_lines {
        lines.drain(..lines.len() - max_lines);
    }
    if lines.is_empty() {
        return String::new();
    }

    let mut joined = lines.join("\n");
    while joined.chars().count() > max_chars && lines.len() > 1 {
        lines.remove(0);
        joined = lines.join("\n");
    }
    let count = joined.chars().count();
    if count > max_chars {
        joined = joined.chars().skip(count - max_chars).collect();
    }
    joined
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ConnectorConfig;

    #[test]
    fn log_tail_keeps_the_last_whole_lines() {
        let log: String = (0..100).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
        let tail = log_tail(&log, None, 40, 10_000);
        let lines: Vec<&str> = tail.lines().collect();
        assert_eq!(lines.len(), 40);
        assert_eq!(lines.first(), Some(&"line 60"));
        assert_eq!(lines.last(), Some(&"line 99"));

        let short = log_tail(&log, None, 40, 50);
        assert!(short.chars().count() <= 50);
        assert!(short.ends_with("line 99"));
        for line in short.lines() {
            assert!(line.starts_with("line "), "expected whole line, got {line:?}");
        }
    }

    #[test]
    fn log_tail_cuts_a_single_long_line_from_its_start() {
        let long = format!("{}end", "x".repeat(5_000));
        let tail = log_tail(&long, None, 40, 100);
        assert_eq!(tail.chars().count(), 100);
        assert!(tail.ends_with("end"));
    }

    #[test]
    fn log_tail_shows_the_home_folder_as_a_tilde() {
        let line = "[INFO] Audio imported (/Users/someone/Music/demo.m4a)";
        let redacted = log_tail(line, Some("/Users/someone"), 40, 3_000);
        assert!(redacted.contains("~/Music/demo.m4a"));
        assert!(!redacted.contains("/Users/someone"));

        // Windows: the same folder written with `/` instead of `\`, or in another case.
        let windows_home = Some(r"C:\Users\someone");
        assert_eq!(
            log_tail("[INFO] Audio imported (C:/Users/someone/Música/demo.m4a)", windows_home, 40, 3_000),
            "[INFO] Audio imported (~/Música/demo.m4a)"
        );
        assert_eq!(
            log_tail(r"[INFO] Audio imported (c:\users\someone\Music\demo.m4a)", windows_home, 40, 3_000),
            r"[INFO] Audio imported (~\Music\demo.m4a)"
        );

        for ignored in [Some("/"), Some(""), None] {
            assert_eq!(log_tail(line, ignored, 40, 3_000), line);
        }
    }

    #[test]
    fn log_tail_of_an_empty_log_is_empty() {
        assert_eq!(log_tail("", None, 40, 3_000), "");
        assert_eq!(log_tail("\n\n", None, 40, 3_000), "");
    }

    #[test]
    fn setup_says_what_matters_and_nothing_personal() {
        let mut s = Settings::default();
        s.notes_enabled = true;
        s.notes_provider = "local".into();
        s.auto_notes = true;
        s.connectors.insert(
            "local".into(),
            ConnectorConfig {
                base_url: "http://10.0.0.5:11434/v1".into(),
                model: "llama3.1:8b".into(),
                reasoning: String::new(),
            },
        );
        s.microphone = "Studio USB Mic 9000".into();
        s.user_name = "Alex Example".into();
        s.vocabulary = "SecretProject".into();

        let desc = setup_description(&s);
        assert!(desc.contains("Transcription model: parakeet-v3"));
        assert!(desc.contains("AI notes: local, model llama3.1:8b (automatic)"));
        assert!(desc.contains("Voice separation: on"));
        assert!(!desc.contains("Studio USB Mic 9000"));
        assert!(!desc.contains("Alex Example"));
        assert!(!desc.contains("SecretProject"));
        assert!(!desc.contains("10.0.0.5"));

        s.notes_enabled = false;
        assert!(setup_description(&s).contains("AI notes: off"));
    }

    #[test]
    fn system_description_names_the_architecture() {
        let desc = system_description();
        assert!(!desc.is_empty());
        assert!(desc.ends_with(&format!("({})", std::env::consts::ARCH)));
    }
}
