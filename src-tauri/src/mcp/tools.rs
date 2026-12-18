//! What the MCP tools do (D85): plain functions over the store, so they can be tested
//! without MCP. Every access goes through `MeetingStore` methods, which check the id
//! against the store's allow-list; no path is built from an id here, and nothing writes.

use anyhow::{anyhow, Result};
use serde::Serialize;

use crate::meetings::{fold, format_transcript_with_names, MeetingKind, MeetingStore};

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MeetingItem {
    pub id: String,
    pub title: String,
    /// RFC 3339 start.
    pub date: String,
    pub duration_seconds: u64,
    pub kind: MeetingKind,
    pub has_notes: bool,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Match {
    /// `title`, `notes` or `transcript`.
    #[serde(rename = "in")]
    pub found_in: &'static str,
    pub text: String,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub date: String,
    pub kind: MeetingKind,
    pub matches: Vec<Match>,
}

pub const DEFAULT_LIST: usize = 20;
pub const MAX_LIST: usize = 200;
pub const DEFAULT_SEARCH: usize = 10;
pub const MAX_SEARCH: usize = 50;
pub const MAX_MATCHES: usize = 5;
pub const MAX_MATCH_CHARS: usize = 300;

/// `value` clamped to 1..=max; `None` gives `default`.
fn clamp_limit(value: Option<u32>, default: usize, max: usize) -> usize {
    value.map_or(default, |v| (v as usize).clamp(1, max))
}

/// The meetings, newest first, optionally only those whose title contains `query`.
pub fn list_meetings(store: &MeetingStore, query: Option<&str>, limit: Option<u32>) -> Result<Vec<MeetingItem>> {
    let query = query.map(|q| fold(q.trim())).filter(|q| !q.is_empty());
    Ok(store
        .list()?
        .into_iter()
        .filter(|s| query.as_ref().is_none_or(|q| fold(&s.meta.title).contains(q.as_str())))
        .take(clamp_limit(limit, DEFAULT_LIST, MAX_LIST))
        .map(|s| MeetingItem {
            date: s.meta.started_at.to_rfc3339(),
            duration_seconds: s.meta.duration_ms / 1000,
            kind: s.meta.kind,
            has_notes: s.has_notes,
            id: s.meta.id,
            title: s.meta.title,
        })
        .collect())
}

/// The AI notes of one meeting.
pub fn get_notes(store: &MeetingStore, id: &str) -> Result<String> {
    // First: it checks the id against the allow-list and that the meeting exists.
    store.load_meta(id)?;
    match store.load_notes(id)? {
        Some(notes) if !notes.trim().is_empty() => Ok(notes),
        _ => Err(anyhow!("This meeting has no AI notes yet. Use get_transcript to read what was said.")),
    }
}

/// The transcript of one meeting, with a header, the speakers' names and no echoes.
pub fn get_transcript(store: &MeetingStore, id: &str) -> Result<String> {
    let meta = store.load_meta(id)?;
    let segments = store.load_transcript(id)?;
    let body = format_transcript_with_names(&segments, &meta.speaker_names);
    if body.is_empty() {
        return Err(anyhow!("This meeting has no transcript."));
    }
    let mut out = format!(
        "Title: {}\nDate: {}\nDuration: {} min\n",
        meta.title,
        meta.started_at.format("%Y-%m-%d %H:%M"),
        (meta.duration_ms / 60_000).max(1)
    );
    if !meta.participants.is_empty() {
        out.push_str(&format!("Participants: {}\n", meta.participants.join(", ")));
    }
    out.push('\n');
    out.push_str(&body);
    Ok(out)
}

/// The meetings whose title, notes or transcript contain `query`, newest first, each
/// with its matching lines.
pub fn search(store: &MeetingStore, query: &str, limit: Option<u32>) -> Result<Vec<SearchHit>> {
    let query = fold(query.trim());
    if query.is_empty() {
        return Err(anyhow!("Write the words to look for."));
    }
    let limit = clamp_limit(limit, DEFAULT_SEARCH, MAX_SEARCH);
    let mut hits = Vec::new();
    for summary in store.list()? {
        if hits.len() >= limit {
            break;
        }
        let meta = summary.meta;
        let (Ok(notes), Ok(segments)) = (store.load_notes(&meta.id), store.load_transcript(&meta.id)) else {
            continue;
        };
        // The transcript as `get_transcript` gives it: echoes never match, and the lines
        // carry the time and the speaker.
        let transcript = format_transcript_with_names(&segments, &meta.speaker_names);
        let mut matches = Vec::new();
        if fold(&meta.title).contains(&query) {
            matches.push(Match { found_in: "title", text: meta.title.clone() });
        }
        let notes_lines = notes.iter().flat_map(|n| n.lines()).map(str::trim).filter(|l| !l.is_empty());
        let lines = notes_lines.map(|l| ("notes", l)).chain(transcript.lines().map(|l| ("transcript", l)));
        for (found_in, line) in lines {
            if matches.len() >= MAX_MATCHES {
                break;
            }
            if fold(line).contains(&query) {
                matches.push(Match { found_in, text: shorten(line) });
            }
        }
        if !matches.is_empty() {
            hits.push(SearchHit {
                date: meta.started_at.to_rfc3339(),
                kind: meta.kind,
                id: meta.id,
                title: meta.title,
                matches,
            });
        }
    }
    Ok(hits)
}

/// A line of at most `MAX_MATCH_CHARS` characters: a longer one is cut from its start
/// and ends with "…".
fn shorten(line: &str) -> String {
    if line.chars().count() <= MAX_MATCH_CHARS {
        return line.to_string();
    }
    line.chars().take(MAX_MATCH_CHARS - 1).chain(std::iter::once('…')).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::PathBuf;

    use chrono::{DateTime, Local, TimeZone};

    use super::*;
    use crate::audio::Channel;
    use crate::meetings::Segment;

    /// A base folder under the system's temporary folder, the store at `<base>/meetings`
    /// and a second store at `<base>/outside`, for the allow-list tests.
    pub(crate) fn temp_stores() -> (MeetingStore, MeetingStore, PathBuf) {
        // A counter as well as the time: on macOS the clock can give the same value to two
        // tests running in parallel.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!(
            "nokoe-mcp-{}-{}-{n}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        (MeetingStore::new(base.join("meetings")), MeetingStore::new(base.join("outside")), base)
    }

    pub(crate) fn at(month: u32, day: u32, hour: u32, minute: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, month, day, hour, minute, 0).unwrap()
    }

    /// A line of the separated voice 0, whom the tests name "Ana".
    pub(crate) fn ana(start_ms: u64, text: &str) -> Segment {
        Segment {
            id: format!("system-{start_ms}"),
            channel: Channel::System,
            start_ms,
            end_ms: start_ms + 1_000,
            text: text.into(),
            echo: false,
            speaker: Some(0),
        }
    }

    pub(crate) fn echo(start_ms: u64, text: &str) -> Segment {
        Segment {
            id: format!("mic-{start_ms}"),
            channel: Channel::Mic,
            start_ms,
            end_ms: start_ms + 1_000,
            text: text.into(),
            echo: true,
            speaker: None,
        }
    }

    /// A meeting with a title and these segments, its voice 0 named "Ana".
    pub(crate) fn meeting(store: &MeetingStore, started_at: DateTime<Local>, title: &str, segments: &[Segment]) -> String {
        let (meta, _) = store.create(started_at).unwrap();
        store.rename(&meta.id, title).unwrap();
        store.save_transcript(&meta.id, segments).unwrap();
        store.set_speaker_name(&meta.id, 0, "Ana").unwrap();
        meta.id
    }

    fn set_duration(store: &MeetingStore, id: &str, duration_ms: u64) {
        let mut meta = store.load_meta(id).unwrap();
        meta.duration_ms = duration_ms;
        store.save_meta(&meta).unwrap();
    }

    fn titles(items: &[MeetingItem]) -> Vec<&str> {
        items.iter().map(|i| i.title.as_str()).collect()
    }

    #[test]
    fn limits_are_clamped() {
        assert_eq!(clamp_limit(None, 20, 200), 20);
        assert_eq!(clamp_limit(Some(0), 20, 200), 1);
        assert_eq!(clamp_limit(Some(7), 20, 200), 7);
        assert_eq!(clamp_limit(Some(1000), 20, 200), 200);
        assert_eq!(clamp_limit(None, DEFAULT_SEARCH, MAX_SEARCH), 10);
        assert_eq!(clamp_limit(Some(51), DEFAULT_SEARCH, MAX_SEARCH), 50);
    }

    #[test]
    fn list_meetings_newest_first_with_its_fields() {
        let (store, _, base) = temp_stores();
        let (meeting, _) = store.create(at(3, 2, 9, 30)).unwrap();
        store.save_notes(&meeting.id, "# Notes").unwrap();
        set_duration(&store, &meeting.id, 150_000);
        let (import, _) = store.create_kind(at(3, 3, 10, 0), MeetingKind::Import).unwrap();
        set_duration(&store, &import.id, 90_500);
        let (note, _) = store.create_kind(at(3, 4, 11, 0), MeetingKind::Note).unwrap();

        let items = list_meetings(&store, None, None).unwrap();
        let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, [note.id.as_str(), import.id.as_str(), meeting.id.as_str()]);
        let kinds: Vec<MeetingKind> = items.iter().map(|i| i.kind).collect();
        assert_eq!(kinds, [MeetingKind::Note, MeetingKind::Import, MeetingKind::Meeting]);
        let has_notes: Vec<bool> = items.iter().map(|i| i.has_notes).collect();
        assert_eq!(has_notes, [false, false, true]);
        let durations: Vec<u64> = items.iter().map(|i| i.duration_seconds).collect();
        assert_eq!(durations, [0, 90, 150]);
        for (item, started_at) in items.iter().zip([note.started_at, import.started_at, meeting.started_at]) {
            assert_eq!(DateTime::parse_from_rfc3339(&item.date).unwrap(), started_at);
        }
        std::fs::remove_dir_all(base).ok();
    }

    #[test]
    fn list_meetings_filters_titles_and_limits() {
        let (store, _, base) = temp_stores();
        meeting(&store, at(3, 2, 9, 0), "Reunión de equipo", &[ana(1_000, "Hola.")]);
        meeting(&store, at(3, 3, 9, 0), "Weekly sync", &[ana(1_000, "La reunión de ayer.")]);
        meeting(&store, at(3, 4, 9, 0), "Budget", &[ana(1_000, "Números.")]);

        assert_eq!(titles(&list_meetings(&store, Some("reunion"), None).unwrap()), ["Reunión de equipo"]);
        assert_eq!(list_meetings(&store, Some("  "), None).unwrap().len(), 3);
        assert_eq!(list_meetings(&store, None, Some(1)).unwrap().len(), 1);
        assert_eq!(list_meetings(&store, None, Some(0)).unwrap().len(), 1);
        assert_eq!(list_meetings(&store, None, None).unwrap().len(), 3);
        std::fs::remove_dir_all(base).ok();
    }

    #[test]
    fn get_notes_reads_the_notes_or_says_to_use_the_transcript() {
        let (store, _, base) = temp_stores();
        let with_notes = meeting(&store, at(3, 2, 9, 0), "Weekly sync", &[ana(1_000, "Hola.")]);
        store.save_notes(&with_notes, "# Summary\n\n- Budget approved.\n\n").unwrap();
        assert_eq!(get_notes(&store, &with_notes).unwrap(), "# Summary\n\n- Budget approved.");

        let without = meeting(&store, at(3, 3, 9, 0), "No notes", &[ana(1_000, "Hola.")]);
        let error = format!("{:#}", get_notes(&store, &without).unwrap_err());
        assert!(error.contains("get_transcript"), "{error}");

        let blank = meeting(&store, at(3, 4, 9, 0), "Blank notes", &[ana(1_000, "Hola.")]);
        store.save_notes(&blank, "  \n").unwrap();
        let error = format!("{:#}", get_notes(&store, &blank).unwrap_err());
        assert!(error.contains("get_transcript"), "{error}");
        std::fs::remove_dir_all(base).ok();
    }

    #[test]
    fn get_transcript_has_a_header_names_and_no_echoes() {
        let (store, _, base) = temp_stores();
        let id = meeting(
            &store,
            at(3, 2, 9, 30),
            "Weekly sync",
            &[ana(5_000, "Empezamos con el presupuesto."), echo(6_000, "Solo eco.")],
        );
        set_duration(&store, &id, 150_000);
        store.set_participants(&id, &["Ana".to_string(), "Brais".to_string()]).unwrap();
        let text = get_transcript(&store, &id).unwrap();
        assert!(
            text.starts_with("Title: Weekly sync\nDate: 2026-03-02 09:30\nDuration: 2 min\nParticipants: Ana, Brais\n\n"),
            "{text}"
        );
        assert!(text.lines().any(|l| l == "[00:05] Ana: Empezamos con el presupuesto."), "{text}");
        assert!(!text.contains("Solo eco."), "{text}");

        let short = meeting(&store, at(3, 3, 10, 15), "Short one", &[ana(1_000, "Hola.")]);
        let text = get_transcript(&store, &short).unwrap();
        assert!(text.starts_with("Title: Short one\nDate: 2026-03-03 10:15\nDuration: 1 min\n\n"), "{text}");

        let empty = meeting(&store, at(3, 4, 9, 0), "Empty", &[]);
        let only_echo = meeting(&store, at(3, 5, 9, 0), "Only echo", &[echo(1_000, "Solo eco.")]);
        for id in [empty, only_echo] {
            assert_eq!(format!("{:#}", get_transcript(&store, &id).unwrap_err()), "This meeting has no transcript.");
        }
        std::fs::remove_dir_all(base).ok();
    }

    #[test]
    fn ids_outside_the_store_are_refused() {
        let (store, outside, base) = temp_stores();
        meeting(&store, at(3, 1, 9, 0), "Inside", &[ana(1_000, "Hola.")]);
        let planted = meeting(&outside, at(3, 2, 9, 0), "Outside", &[ana(1_000, "SECRET WORDS")]);
        outside.save_notes(&planted, "SECRET NOTES").unwrap();
        // The planted meeting is real, and reachable from the store's folder by `..`.
        assert!(store.root().join("..").join("outside").join(&planted).join("notes.md").exists());

        let through = format!("../outside/{planted}");
        for id in [through.as_str(), "../x", "..", "a/b", "", "C:x", "x:stream"] {
            for result in [get_notes(&store, id), get_transcript(&store, id)] {
                let error = format!("{:#}", result.expect_err(id));
                assert!(!error.contains("SECRET"), "{id}: {error}");
            }
        }

        let unknown = "2026-01-01_000000";
        for result in [get_notes(&store, unknown), get_transcript(&store, unknown)] {
            let error = format!("{:#}", result.unwrap_err());
            assert!(error.contains("Transcript not found"), "{error}");
            assert!(!error.contains("get_transcript"), "{error}");
        }
        std::fs::remove_dir_all(base).ok();
    }

    fn found(hits: &[SearchHit]) -> Vec<(&str, Vec<(&str, &str)>)> {
        hits.iter()
            .map(|h| (h.title.as_str(), h.matches.iter().map(|m| (m.found_in, m.text.as_str())).collect()))
            .collect()
    }

    #[test]
    fn search_finds_titles_notes_and_transcripts() {
        let (store, _, base) = temp_stores();
        let sync = meeting(
            &store,
            at(3, 2, 9, 0),
            "Weekly sync",
            &[ana(5_000, "Empezamos con el presupuesto."), echo(6_000, "Un eco con plátano.")],
        );
        store.save_notes(&sync, "# Summary\n\n   - Roadmap agreed.   \n").unwrap();
        meeting(&store, at(3, 3, 9, 0), "Reunión de equipo", &[ana(1_000, "Hola.")]);

        // Only in a title, only in the notes, only in the transcript.
        assert_eq!(found(&search(&store, "equipo", None).unwrap()), [("Reunión de equipo", vec![("title", "Reunión de equipo")])]);
        assert_eq!(found(&search(&store, "roadmap", None).unwrap()), [("Weekly sync", vec![("notes", "- Roadmap agreed.")])]);
        let transcript = vec![("transcript", "[00:05] Ana: Empezamos con el presupuesto.")];
        assert_eq!(found(&search(&store, "empezamos", None).unwrap()), [("Weekly sync", transcript.clone())]);
        // Accents and case ignored.
        assert_eq!(found(&search(&store, "PRESUPUESTO", None).unwrap()), [("Weekly sync", transcript)]);
        assert_eq!(found(&search(&store, "reunion", None).unwrap()), [("Reunión de equipo", vec![("title", "Reunión de equipo")])]);
        // Echoes, and the keys of the raw files, never match.
        assert!(search(&store, "plátano", None).unwrap().is_empty());
        assert!(search(&store, "channel", None).unwrap().is_empty());

        // At most five matches per meeting, the first five in order.
        let many = meeting(&store, at(3, 4, 9, 0), "Many", &[ana(1_000, "Hola.")]);
        let lines: Vec<String> = (1..=7).map(|n| format!("Kiwi line {n}")).collect();
        store.save_notes(&many, &lines.join("\n")).unwrap();
        let hits = search(&store, "kiwi", None).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].matches.len(), MAX_MATCHES);
        let texts: Vec<&str> = hits[0].matches.iter().map(|m| m.text.as_str()).collect();
        assert_eq!(texts, lines[..5].iter().map(String::as_str).collect::<Vec<_>>());

        // A long line is cut to 300 characters; one of exactly 300 is kept whole.
        let long = meeting(&store, at(3, 5, 9, 0), "Long", &[ana(1_000, "Hola.")]);
        let long_line = format!("Mango {}", "a".repeat(394));
        let exact_line = format!("Papaya {}", "b".repeat(293));
        assert_eq!((long_line.chars().count(), exact_line.chars().count()), (400, 300));
        store.save_notes(&long, &format!("{long_line}\n{exact_line}")).unwrap();
        let text = &search(&store, "mango", None).unwrap()[0].matches[0].text;
        assert_eq!(text.chars().count(), 300);
        assert_eq!(*text, format!("{}…", long_line.chars().take(299).collect::<String>()));
        assert_eq!(search(&store, "papaya", None).unwrap()[0].matches[0].text, exact_line);

        // Cut by characters, not bytes: accents and emoji count as one each.
        let wide = meeting(&store, at(3, 5, 10, 0), "Wide", &[ana(1_000, "Hola.")]);
        let wide_line = format!("Guayaba {}", "ñ🎉".repeat(200));
        store.save_notes(&wide, &wide_line).unwrap();
        let text = &search(&store, "guayaba", None).unwrap()[0].matches[0].text;
        assert_eq!(*text, format!("{}…", wide_line.chars().take(299).collect::<String>()));

        // Two matching meetings with a limit of one: the newer one.
        let older = meeting(&store, at(3, 6, 9, 0), "Older melon", &[]);
        let newer = meeting(&store, at(3, 7, 9, 0), "Newer melon", &[]);
        let ids = |hits: Vec<SearchHit>| hits.into_iter().map(|h| h.id).collect::<Vec<_>>();
        assert_eq!(ids(search(&store, "melon", None).unwrap()), [newer.clone(), older]);
        assert_eq!(ids(search(&store, "melon", Some(1)).unwrap()), [newer]);

        for empty in ["", "   "] {
            assert_eq!(format!("{:#}", search(&store, empty, None).unwrap_err()), "Write the words to look for.");
        }
        std::fs::remove_dir_all(base).ok();
    }
}
