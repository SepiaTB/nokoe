//! Meeting storage: one folder per meeting.
//!
//! ```text
//! meetings/<id>/
//!   meeting.json      metadata (title, dates, duration...)
//!   transcript.jsonl  one final segment per line
//!   notes.md          final AI-generated notes
//!   live-notes.md     latest live notes (if enabled)
//!   mic.wav           backup recording of the microphone (16 kHz)
//!   system.wav        backup recording of the system audio (16 kHz)
//! ```

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

use crate::audio::Channel;

/// A transcript fragment.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub id: String,
    pub channel: Channel,
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    /// System audio echo picked up by the mic: it doesn't count for the notes.
    #[serde(default)]
    pub echo: bool,
    /// Who is speaking, for system lines once the voices are separated (D31).
    /// Numbered from 0 in order of appearance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<u32>,
}

/// What a stored item is (D59). Notes are stored like meetings, in the same folder and
/// with the same files, so that export, "Ask" and search work on them too.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MeetingKind {
    /// Recorded with "Start recording".
    #[default]
    Meeting,
    /// Imported audio (D39).
    Import,
    /// A quick note (D59).
    Note,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingMeta {
    pub id: String,
    /// Old folders have no kind: they are meetings.
    #[serde(default)]
    pub kind: MeetingKind,
    /// For a quick note taken from a recording in progress: that recording (D59).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_meeting_id: Option<String>,
    pub title: String,
    pub started_at: DateTime<Local>,
    #[serde(default)]
    pub ended_at: Option<DateTime<Local>>,
    #[serde(default)]
    pub duration_ms: u64,
    /// The participants, so the notes use their names.
    #[serde(default)]
    pub participants: Vec<String>,
    /// Name given to each person detected when separating the voices.
    #[serde(default)]
    pub speaker_names: std::collections::BTreeMap<u32, String>,
    /// Names the notes AI infers for unnamed people (D35), until the user accepts or
    /// dismisses them.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub speaker_suggestions: std::collections::BTreeMap<u32, String>,
    /// Corrections the notes AI suggests for the transcript (#4), until the user
    /// applies or dismisses them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub correction_suggestions: Vec<SuggestedCorrection>,
    /// Notes template for this meeting, if it isn't the default one (D32).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Template the current notes were generated with. With "Automática" (automatic, D36)
    /// it's the one the AI picked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_used: Option<String>,
    /// File last exported to the folder set in Settings (D38), so the old one can be
    /// removed if the title changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exported_file: Option<String>,
    /// Where it was imported from, if it came from a URL (D52, D58).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
}

/// A correction the notes AI suggests for the transcript (#4): `wrong` as the
/// transcript writes it, `right` as it should be written.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedCorrection {
    pub wrong: String,
    pub right: String,
}

/// The transcript as it was before the first suggested correction applied to it
/// (#4), kept in the meeting's folder for the user. The app never reads it.
const TRANSCRIPT_BEFORE_CORRECTIONS: &str = "transcript.before-corrections.jsonl";

/// A question asked about the meeting and its answer (D33).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub question: String,
    pub answer: String,
    pub asked_at: DateTime<Local>,
}

/// Summary for the meeting list.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingSummary {
    #[serde(flatten)]
    pub meta: MeetingMeta,
    pub has_notes: bool,
    pub segment_count: usize,
    /// Size of the saved audio (the WAVs), in bytes.
    pub audio_bytes: u64,
    /// For quick notes: the first lines of the note, or of the transcript if it has no
    /// notes, to show in the list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
}

/// Disk space used by the meetings (D34).
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Storage {
    pub meetings: usize,
    pub total_bytes: u64,
    pub audio_bytes: u64,
    /// Audio of meetings older than N days (the audio that can be freed).
    pub old_audio_bytes: u64,
    pub old_audio_meetings: usize,
}

/// Full meeting for the detail view.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingDetail {
    pub meta: MeetingMeta,
    pub segments: Vec<Segment>,
    pub notes: Option<String>,
    pub live_notes: Option<String>,
    pub dir: String,
    pub audio_bytes: u64,
    /// What the app is doing with it now: `voices` (separating them, with the notes
    /// to follow) or `notes` (generating them). The store does not know; the command
    /// fills it in from the app state.
    pub processing: Option<&'static str>,
}

#[derive(Clone)]
pub struct MeetingStore {
    root: PathBuf,
}

impl MeetingStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn dir(&self, id: &str) -> Result<PathBuf> {
        if !is_valid_id(id) {
            return Err(anyhow!(tr!("errors.invalidId")));
        }
        Ok(self.root.join(id))
    }

    /// Creates the folder for a new meeting.
    pub fn create(&self, started_at: DateTime<Local>) -> Result<(MeetingMeta, PathBuf)> {
        self.create_kind(started_at, MeetingKind::Meeting)
    }

    /// Creates the folder for a new item of the given kind (the default title depends on it).
    pub fn create_kind(&self, started_at: DateTime<Local>, kind: MeetingKind) -> Result<(MeetingMeta, PathBuf)> {
        fs::create_dir_all(&self.root)?;
        let base = started_at.format("%Y-%m-%d_%H%M%S").to_string();
        let mut id = base.clone();
        let mut n = 2;
        while self.root.join(&id).exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        let dir = self.root.join(&id);
        fs::create_dir_all(&dir)?;
        let lang = crate::i18n::current();
        let meta = MeetingMeta {
            id,
            kind,
            source_meeting_id: None,
            title: match kind {
                MeetingKind::Note => crate::i18n::default_note_title(lang, started_at),
                _ => crate::i18n::default_title(lang, started_at),
            },
            started_at,
            ended_at: None,
            duration_ms: 0,
            participants: Vec::new(),
            speaker_names: Default::default(),
            speaker_suggestions: Default::default(),
            correction_suggestions: Vec::new(),
            template_used: None,
            exported_file: None,
            source_url: None,
            template: None,
        };
        self.save_meta(&meta)?;
        Ok((meta, dir))
    }

    pub fn save_meta(&self, meta: &MeetingMeta) -> Result<()> {
        let path = self.dir(&meta.id)?.join("meeting.json");
        write_atomic(&path, serde_json::to_string_pretty(meta)?.as_bytes())
    }

    pub fn load_meta(&self, id: &str) -> Result<MeetingMeta> {
        let path = self.dir(id)?.join("meeting.json");
        let raw = fs::read_to_string(&path)
            .with_context(|| tr!("errors.notFound", id = id))?;
        let mut meta: MeetingMeta = serde_json::from_str(&raw)?;
        // Also for meetings saved before S32, or a meeting.json edited by hand.
        keep_on_one_line(&mut meta);
        Ok(meta)
    }

    pub fn save_transcript(&self, id: &str, segments: &[Segment]) -> Result<()> {
        let mut out = String::new();
        for s in segments {
            out.push_str(&serde_json::to_string(s)?);
            out.push('\n');
        }
        write_atomic(&self.dir(id)?.join("transcript.jsonl"), out.as_bytes())
    }

    pub fn load_transcript(&self, id: &str) -> Result<Vec<Segment>> {
        let path = self.dir(id)?.join("transcript.jsonl");
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(path)?;
        let mut segments = Vec::new();
        for line in raw.lines().filter(|l| !l.trim().is_empty()) {
            match serde_json::from_str(line) {
                Ok(s) => segments.push(s),
                Err(e) => log::warn!("Unreadable transcript line in {id}: {e}"),
            }
        }
        Ok(segments)
    }

    pub fn save_notes(&self, id: &str, markdown: &str) -> Result<()> {
        write_atomic(&self.dir(id)?.join("notes.md"), with_final_newline(markdown).as_bytes())
    }

    pub fn load_notes(&self, id: &str) -> Result<Option<String>> {
        Ok(read_optional(&self.dir(id)?.join("notes.md"))?.map(|n| n.trim_end().to_string()))
    }

    pub fn save_live_notes(&self, id: &str, markdown: &str) -> Result<()> {
        write_atomic(&self.dir(id)?.join("live-notes.md"), with_final_newline(markdown).as_bytes())
    }

    pub fn load_live_notes(&self, id: &str) -> Result<Option<String>> {
        Ok(read_optional(&self.dir(id)?.join("live-notes.md"))?.map(|n| n.trim_end().to_string()))
    }

    pub fn list(&self) -> Result<Vec<MeetingSummary>> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let id = entry.file_name().to_string_lossy().to_string();
            let Ok(meta) = self.load_meta(&id) else {
                continue;
            };
            let dir = entry.path();
            let segment_count = fs::read_to_string(dir.join("transcript.jsonl"))
                .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
                .unwrap_or(0);
            let audio_bytes = ["mic.wav", "system.wav"]
                .iter()
                .map(|f| fs::metadata(dir.join(f)).map(|m| m.len()).unwrap_or(0))
                .sum();
            let preview = (meta.kind == MeetingKind::Note).then(|| self.preview(&id)).flatten();
            out.push(MeetingSummary {
                meta,
                has_notes: dir.join("notes.md").exists(),
                segment_count,
                audio_bytes,
                preview,
            });
        }
        out.sort_by(|a, b| b.meta.started_at.cmp(&a.meta.started_at));
        Ok(out)
    }

    /// What the list shows under the title of a note: the first lines of its notes,
    /// without the title, or the start of the transcript if there are no notes.
    fn preview(&self, id: &str) -> Option<String> {
        if let Ok(Some(notes)) = self.load_notes(id) {
            if let Some(p) = notes_preview(&notes) {
                return Some(p);
            }
        }
        let segments = self.load_transcript(id).ok()?;
        let text = segments.iter().filter(|s| !s.echo).map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
        truncate_preview(&text)
    }

    /// Saves a quick note taken from a recording (D59): a new item of kind `Note` with
    /// the sentences of the fragment `start_ms..end_ms` of `source`, shifted so that the
    /// note starts at 0. It has no audio. Fails if the fragment has no speech.
    pub fn create_fragment_note(
        &self,
        source: &MeetingMeta,
        segments: &[Segment],
        start_ms: u64,
        end_ms: u64,
    ) -> Result<MeetingMeta> {
        let fragment = fragment(segments, start_ms, end_ms);
        if fragment.is_empty() {
            return Err(anyhow!(tr!("errors.quickNoteEmpty")));
        }
        let started_at = source.started_at + chrono::Duration::milliseconds(start_ms as i64);
        let (mut meta, _) = self.create_kind(started_at, MeetingKind::Note)?;
        meta.source_meeting_id = Some(source.id.clone());
        meta.duration_ms = end_ms.saturating_sub(start_ms);
        meta.ended_at = Some(started_at + chrono::Duration::milliseconds(meta.duration_ms as i64));
        self.save_transcript(&meta.id, &fragment)?;
        self.save_meta(&meta)?;
        Ok(meta)
    }

    pub fn detail(&self, id: &str) -> Result<MeetingDetail> {
        Ok(MeetingDetail {
            meta: self.load_meta(id)?,
            segments: self.load_transcript(id)?,
            notes: self.load_notes(id)?,
            live_notes: self.load_live_notes(id)?,
            dir: self.dir(id)?.to_string_lossy().to_string(),
            audio_bytes: self.audio_bytes(id)?,
            processing: None,
        })
    }

    fn files_bytes(&self, id: &str, only_audio: bool) -> Result<u64> {
        let mut total = 0;
        for entry in fs::read_dir(self.dir(id)?)? {
            let path = entry?.path();
            let is_audio = path.extension().is_some_and(|e| e == "wav");
            if !only_audio || is_audio {
                total += fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            }
        }
        Ok(total)
    }

    /// Size of a meeting's WAVs.
    pub fn audio_bytes(&self, id: &str) -> Result<u64> {
        self.files_bytes(id, true)
    }

    /// Moves a meeting's audio to the Trash and keeps the transcript and the notes.
    /// Returns the bytes freed.
    pub fn delete_audio(&self, id: &str) -> Result<u64> {
        let freed = self.audio_bytes(id)?;
        for entry in fs::read_dir(self.dir(id)?)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "wav") {
                trash::delete(&path).map_err(|e| anyhow!(tr!("errors.trash", error = e)))?;
            }
        }
        Ok(freed)
    }

    /// Meetings older than `days` days that still have audio.
    fn old_with_audio(&self, days: i64) -> Result<Vec<MeetingSummary>> {
        let limit = Local::now() - chrono::Duration::days(days);
        Ok(self
            .list()?
            .into_iter()
            .filter(|m| m.meta.started_at < limit && m.audio_bytes > 0)
            .collect())
    }

    /// Total space, audio space, and audio space of meetings older than `days` days.
    pub fn storage(&self, days: i64) -> Result<Storage> {
        let all = self.list()?;
        let old = self.old_with_audio(days)?;
        let mut total_bytes = 0;
        for m in &all {
            total_bytes += self.files_bytes(&m.meta.id, false)?;
        }
        Ok(Storage {
            meetings: all.len(),
            total_bytes,
            audio_bytes: all.iter().map(|m| m.audio_bytes).sum(),
            old_audio_bytes: old.iter().map(|m| m.audio_bytes).sum(),
            old_audio_meetings: old.len(),
        })
    }

    /// Moves the audio of meetings older than `days` days to the Trash.
    pub fn delete_old_audio(&self, days: i64) -> Result<u64> {
        let mut freed = 0;
        for m in self.old_with_audio(days)? {
            freed += self.delete_audio(&m.meta.id)?;
        }
        Ok(freed)
    }

    /// Meetings whose title, notes or transcript contain `query`
    /// (ignoring case and accents).
    pub fn search(&self, query: &str) -> Result<Vec<MeetingSummary>> {
        let needle = fold(query.trim());
        let all = self.list()?;
        if needle.is_empty() {
            return Ok(all);
        }
        Ok(all
            .into_iter()
            .filter(|m| {
                if fold(&m.meta.title).contains(&needle) {
                    return true;
                }
                let Ok(dir) = self.dir(&m.meta.id) else {
                    return false;
                };
                ["notes.md", "transcript.jsonl"].iter().any(|f| {
                    fs::read_to_string(dir.join(f))
                        .map(|text| fold(&text).contains(&needle))
                        .unwrap_or(false)
                })
            })
            .collect())
    }

    /// Moves the meeting folder to the Trash (it can be recovered from the Finder).
    pub fn delete(&self, id: &str) -> Result<()> {
        let dir = self.dir(id)?;
        if !dir.join("meeting.json").exists() {
            return Err(anyhow!(tr!("errors.notFound", id = id)));
        }
        trash::delete(&dir).map_err(|e| anyhow!(tr!("errors.trash", error = e)))
    }

    /// Renames the meeting. The title is kept on one line (`one_line`, S32).
    pub fn rename(&self, id: &str, title: &str) -> Result<MeetingMeta> {
        let title = one_line(title);
        if title.is_empty() {
            return Err(anyhow!(tr!("errors.emptyTitle")));
        }
        let mut meta = self.load_meta(id)?;
        meta.title = title;
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Saves the speaker of each line after separating the voices.
    pub fn save_speakers(&self, id: &str, speakers: &[(String, Option<u32>)]) -> Result<()> {
        let mut segments = self.load_transcript(id)?;
        for s in &mut segments {
            if let Some((_, sp)) = speakers.iter().find(|(sid, _)| *sid == s.id) {
                s.speaker = *sp;
            }
        }
        self.save_transcript(id, &segments)
    }

    /// Conversation with the AI about the meeting (`preguntas.json`), empty if there is none.
    pub fn load_questions(&self, id: &str) -> Result<Vec<Question>> {
        match read_optional(&self.dir(id)?.join("preguntas.json"))? {
            Some(raw) => Ok(serde_json::from_str(&raw)?),
            None => Ok(Vec::new()),
        }
    }

    pub fn save_questions(&self, id: &str, questions: &[Question]) -> Result<()> {
        let path = self.dir(id)?.join("preguntas.json");
        if questions.is_empty() {
            let _ = fs::remove_file(path);
            return Ok(());
        }
        write_atomic(&path, serde_json::to_string_pretty(questions)?.as_bytes())
    }

    /// Sets the meeting's notes template (`None`: the default one).
    pub fn set_template(&self, id: &str, template: Option<String>) -> Result<MeetingMeta> {
        let mut meta = self.load_meta(id)?;
        meta.template = template.filter(|t| !t.trim().is_empty());
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Exports the meeting to a folder (D38) and returns the file path. If the title
    /// changed, the previous file is renamed to the new name before writing it.
    pub fn export_to_folder(&self, id: &str, folder: &Path) -> Result<PathBuf> {
        if !folder.is_dir() {
            return Err(anyhow!(tr!("errors.exportFolderMissing", folder = folder.display())));
        }
        let detail = self.detail(id)?;
        let mut meta = detail.meta;
        let mut name = export_file_name(&meta);
        if meta.exported_file.as_deref() != Some(name.as_str()) && folder.join(&name).exists() {
            // Another meeting already has the same date and title: tell them apart by the time.
            name = format!(
                "{} ({}).md",
                name.trim_end_matches(".md"),
                meta.started_at.format("%H.%M")
            );
        }
        let path = folder.join(&name);
        if let Some(old) = meta.exported_file.as_deref().filter(|old| *old != name) {
            let old = folder.join(old);
            if old.exists() {
                fs::rename(&old, &path)?;
            }
        }
        let markdown = export_markdown(&meta, detail.notes.as_deref(), &detail.segments);
        write_atomic(&path, markdown.as_bytes())?;
        if meta.exported_file.as_deref() != Some(name.as_str()) {
            meta.exported_file = Some(name);
            self.save_meta(&meta)?;
        }
        Ok(path)
    }

    /// Records which template the notes were generated with.
    pub fn set_template_used(&self, id: &str, template: Option<String>) -> Result<MeetingMeta> {
        let mut meta = self.load_meta(id)?;
        meta.template_used = template;
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Sets (or clears, with an empty name) the name of a detected person, on one line
    /// (`one_line`, S32). The AI's suggestion for that person no longer makes sense and
    /// is discarded.
    pub fn set_speaker_name(&self, id: &str, speaker: u32, name: &str) -> Result<MeetingMeta> {
        let name = one_line(name);
        let mut meta = self.load_meta(id)?;
        meta.speaker_suggestions.remove(&speaker);
        if name.is_empty() {
            meta.speaker_names.remove(&speaker);
        } else {
            meta.speaker_names.insert(speaker, name);
        }
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Saves the names the AI suggests (D35), replacing the previous ones, each on one
    /// line (`one_line`, S32). Only for people who don't have a name yet.
    pub fn set_speaker_suggestions(
        &self,
        id: &str,
        suggestions: std::collections::BTreeMap<u32, String>,
    ) -> Result<MeetingMeta> {
        let mut meta = self.load_meta(id)?;
        meta.speaker_suggestions = suggestions
            .into_iter()
            .map(|(n, name)| (n, one_line(&name)))
            .filter(|(n, name)| !name.is_empty() && !meta.speaker_names.contains_key(n))
            .collect();
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Accepts all pending name suggestions.
    pub fn accept_speaker_suggestions(&self, id: &str) -> Result<MeetingMeta> {
        let mut meta = self.load_meta(id)?;
        for (n, name) in std::mem::take(&mut meta.speaker_suggestions) {
            meta.speaker_names.entry(n).or_insert(name);
        }
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Dismisses a person's name suggestion.
    pub fn dismiss_speaker_suggestion(&self, id: &str, speaker: u32) -> Result<MeetingMeta> {
        let mut meta = self.load_meta(id)?;
        meta.speaker_suggestions.remove(&speaker);
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Changes the participants (each on one line, `one_line`, S32; no blanks or
    /// duplicates).
    pub fn set_participants(&self, id: &str, participants: &[String]) -> Result<MeetingMeta> {
        let mut clean: Vec<String> = Vec::new();
        for p in participants.iter().map(|p| one_line(p)) {
            if !p.is_empty() && !clean.iter().any(|c| c.eq_ignore_ascii_case(&p)) {
                clean.push(p);
            }
        }
        let mut meta = self.load_meta(id)?;
        meta.participants = clean;
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Saves the transcript corrections the AI suggests (#4), replacing the previous
    /// ones. The caller keeps only those worth showing
    /// (`transcription::corrections::worth_suggesting`).
    pub fn set_correction_suggestions(&self, id: &str, suggestions: Vec<SuggestedCorrection>) -> Result<MeetingMeta> {
        let mut meta = self.load_meta(id)?;
        meta.correction_suggestions = suggestions;
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Dismisses a suggested correction, by its wrong side.
    pub fn dismiss_correction_suggestion(&self, id: &str, wrong: &str) -> Result<MeetingMeta> {
        let mut meta = self.load_meta(id)?;
        meta.correction_suggestions.retain(|c| c.wrong != wrong);
        self.save_meta(&meta)?;
        Ok(meta)
    }

    /// Applies a suggested correction (#4) to the saved transcript, as the corrections
    /// in Settings are applied to a new one (whole words, ignoring case), drops it from
    /// the suggestions and gives it to `save_rule`, which adds it to the settings:
    /// cleaned again (`clean_suggestion`), as applied. The first time a suggested
    /// correction changes the transcript, the transcript as it was is kept in
    /// `transcript.before-corrections.jsonl`. If a save fails, `save_rule` included, what
    /// was already saved is put back, so the transcript is not left fixed without its rule
    /// and the suggestion can be applied again (if putting it back fails too, the log says
    /// so). A suggestion that is no longer there is refused; one that cannot be a rule (a
    /// `meeting.json` edited by hand) is refused and dropped.
    pub fn apply_correction_suggestion(
        &self,
        id: &str,
        wrong: &str,
        save_rule: impl FnOnce(&SuggestedCorrection) -> Result<()>,
    ) -> Result<MeetingMeta> {
        let meta_before = self.load_meta(id)?;
        let mut meta = meta_before.clone();
        let Some(at) = meta.correction_suggestions.iter().position(|c| c.wrong == wrong) else {
            return Err(anyhow!(tr!("errors.correctionGone")));
        };
        let suggestion = meta.correction_suggestions.remove(at);
        // Cleaned again, since meeting.json can be edited by hand: what reaches the
        // transcript and the settings is always the cleaned rule.
        let cleaned = crate::transcription::corrections::clean_suggestion(&suggestion.wrong, &suggestion.right);
        let Some((rule, wrong, right)) = cleaned.and_then(|(wrong, right)| {
            crate::transcription::corrections::Corrections::rule(&wrong, &right).map(|rule| (rule, wrong, right))
        }) else {
            self.save_meta(&meta)?;
            return Err(anyhow!(tr!("errors.correctionGone")));
        };
        let mut segments = self.load_transcript(id)?;
        let segments_before = segments.clone();
        rule.apply_all(&mut segments);
        let dir = self.dir(id)?;
        let transcript = dir.join("transcript.jsonl");
        // The file as it was, if the correction changes it.
        let mut file_before = None;
        if segments != segments_before {
            let raw = fs::read(&transcript)?;
            let kept = dir.join(TRANSCRIPT_BEFORE_CORRECTIONS);
            if !kept.exists() {
                write_atomic(&kept, &raw)?;
            }
            self.save_transcript(id, &segments)?;
            file_before = Some(raw);
        }
        let saved = self.save_meta(&meta).and_then(|()| save_rule(&SuggestedCorrection { wrong, right }));
        if let Err(e) = saved {
            let transcript_back = file_before.map_or(Ok(()), |raw| write_atomic(&transcript, &raw));
            for undone in [transcript_back, self.save_meta(&meta_before)] {
                if let Err(e) = undone {
                    log::error!("Could not put back meeting {id} after a correction that was not saved: {e:#}");
                }
            }
            return Err(e);
        }
        Ok(meta)
    }
}

/// The sentences of a recording that fall within `start_ms..end_ms` (a quick note taken
/// from a recording in progress, D59), without echoes and shifted so that the fragment
/// starts at 0. A sentence that overlaps the limits counts: the person pressing the
/// button does so in the middle of a sentence.
pub fn fragment(segments: &[Segment], start_ms: u64, end_ms: u64) -> Vec<Segment> {
    let mut out: Vec<Segment> = segments
        .iter()
        .filter(|s| !s.echo && !s.text.trim().is_empty() && s.end_ms > start_ms && s.start_ms < end_ms)
        .map(|s| Segment {
            start_ms: s.start_ms.saturating_sub(start_ms),
            end_ms: s.end_ms.saturating_sub(start_ms).min(end_ms.saturating_sub(start_ms)),
            ..s.clone()
        })
        .collect();
    out.sort_by_key(|s| s.start_ms);
    out
}

const PREVIEW_CHARS: usize = 140;

fn truncate_preview(text: &str) -> Option<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return None;
    }
    if text.chars().count() <= PREVIEW_CHARS {
        return Some(text);
    }
    let cut: String = text.chars().take(PREVIEW_CHARS - 1).collect();
    Some(format!("{}…", cut.trim_end()))
}

/// First lines of a note, without the title heading and the bullet marks.
fn notes_preview(markdown: &str) -> Option<String> {
    let body: Vec<&str> = markdown
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.trim_start_matches(['-', '*', '•']).trim())
        .collect();
    truncate_preview(&body.join(" · "))
}

/// Meeting ids come from the webview, so they are checked against what `create` makes
/// (`2026-12-04_093000`, `2026-12-04_093000-2`): an allow-list rather than a deny-list,
/// so nothing can point outside the meetings folder. That includes `.`, `..`, separators
/// and, on Windows, drive prefixes (`C:x`) and alternate data streams (`id:stream`).
fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.starts_with('.')
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Checks the path `export_meeting` is about to write to. It comes from the save
/// dialog opened by the core, which only offers Markdown, but it is checked anyway as a
/// second line of defence: an absolute path to a `.md` (or `.markdown`) file whose folder exists. That
/// keeps a compromised webview from writing shell profiles, launch agents and the like.
pub fn check_export_path(path: &Path) -> Result<()> {
    check_written_path(path, &["md", "markdown"], || tr!("errors.exportNotMarkdown"))
}

/// The same check for `export_subtitles`: an `.srt` or `.vtt` file.
pub fn check_subtitles_path(path: &Path) -> Result<()> {
    check_written_path(path, &["srt", "vtt"], || tr!("errors.exportNotSubtitles"))
}

/// An absolute path to a visible file with one of `extensions`, in a folder that exists.
fn check_written_path(path: &Path, extensions: &[&str], refused: impl Fn() -> String) -> Result<()> {
    let allowed = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)));
    let hidden = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_none_or(|n| n.starts_with('.'));
    if !path.is_absolute() || !allowed || hidden {
        return Err(anyhow!(refused()));
    }
    if !path.parent().is_some_and(Path::is_dir) {
        return Err(anyhow!(tr!("errors.folderMissing", folder = path.parent().unwrap_or(path).display())));
    }
    Ok(())
}

/// Subtitle formats for `export_subtitles`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleFormat {
    /// SubRip: `00:00:01,500 --> …`, numbered cues.
    Srt,
    /// WebVTT: a `WEBVTT` header and `00:00:01.500 --> …`.
    Vtt,
}

impl SubtitleFormat {
    /// The format of a file name, by its extension.
    pub fn of(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "srt" => Some(Self::Srt),
            "vtt" => Some(Self::Vtt),
            _ => None,
        }
    }
}

/// Characters per subtitle line, and lines per cue: the usual limits, so a cue can be
/// read while it is on screen.
const SUBTITLE_LINE: usize = 42;
const SUBTITLE_LINES: usize = 2;

/// Splits a sentence into cues of at most two lines, breaking between words (after a
/// punctuation mark when it can), and shares its time out by the length of each one.
fn subtitle_cues(text: &str, start_ms: u64, end_ms: u64) -> Vec<(u64, u64, String)> {
    let max = SUBTITLE_LINE * SUBTITLE_LINES;
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let ends_phrase = current.ends_with(['.', ',', ';', ':', '?', '!']);
        let too_long = current.chars().count() + 1 + word.chars().count() > max;
        if !current.is_empty() && (too_long || (ends_phrase && current.chars().count() > SUBTITLE_LINE)) {
            chunks.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    let total: usize = chunks.iter().map(|c| c.chars().count()).sum::<usize>().max(1);
    let span = end_ms.saturating_sub(start_ms);
    let mut at = start_ms;
    let mut done = 0usize;
    chunks
        .into_iter()
        .map(|chunk| {
            done += chunk.chars().count();
            let until = start_ms + span * done as u64 / total as u64;
            let cue = (at, until, two_lines(&chunk));
            at = until;
            cue
        })
        .collect()
}

/// A cue longer than one line, broken at the space nearest its middle.
fn two_lines(text: &str) -> String {
    if text.chars().count() <= SUBTITLE_LINE {
        return text.to_string();
    }
    let middle = text.len() / 2;
    // Without spaces (Chinese or Japanese, for example), at the character nearest the
    // middle: a byte index inside a character would panic.
    let split = text
        .match_indices(' ')
        .map(|(i, _)| i)
        .min_by_key(|i| i.abs_diff(middle))
        .or_else(|| text.char_indices().map(|(i, _)| i).filter(|&i| i > 0).min_by_key(|i| i.abs_diff(middle)))
        .unwrap_or(text.len());
    format!("{}\n{}", &text[..split], text[split..].trim_start())
}

/// The words for who speaks in what people read (D79): "Me", "Others" and "Person N" in a
/// language, from the keys the window uses (`common.me`, `common.others`, `common.person`).
pub struct SpeakerWords {
    pub me: String,
    pub others: String,
    /// `common.person`, with `{{number}}` where the number goes.
    pub person: String,
}

impl SpeakerWords {
    pub fn in_language(lang: &str) -> Self {
        let word = |key: &str| crate::i18n::text(lang, key, &[]);
        Self { me: word("common.me"), others: word("common.others"), person: word("common.person") }
    }

    /// Who says a line, in these words; a name given to a voice stays as it is.
    fn speaker(&self, segment: &Segment, names: &std::collections::BTreeMap<u32, String>) -> String {
        match (segment.channel, segment.speaker) {
            (Channel::System, Some(n)) => names
                .get(&n)
                .filter(|name| !name.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| self.person.replace("{{number}}", &(n + 1).to_string())),
            (Channel::Mic, _) => self.me.clone(),
            (Channel::System, None) => self.others.clone(),
        }
    }
}

/// The transcript as subtitles, in order and without echoes: each sentence in cues of
/// at most two short lines. Who speaks goes first ("Ana: …") only when there is more
/// than one voice; a video imported from a URL usually has just one.
/// Who speaks is named in the app language (D79), with the words the caller passes.
/// A cue's text cannot start a cue of its own, nor a tag in WebVTT (`cue_text`, S32).
pub fn export_subtitles(meta: &MeetingMeta, segments: &[Segment], format: SubtitleFormat, words: &SpeakerWords) -> String {
    let mut sorted: Vec<&Segment> = segments.iter().filter(|s| !s.echo && !s.text.trim().is_empty()).collect();
    sorted.sort_by_key(|s| s.start_ms);
    let voices: std::collections::BTreeSet<String> =
        sorted.iter().map(|s| words.speaker(s, &meta.speaker_names)).collect();
    let stamp = |ms: u64| {
        let (h, m, s, millis) = (ms / 3_600_000, (ms / 60_000) % 60, (ms / 1000) % 60, ms % 1000);
        let sep = if format == SubtitleFormat::Srt { ',' } else { '.' };
        format!("{h:02}:{m:02}:{s:02}{sep}{millis:03}")
    };
    let mut out = String::new();
    if format == SubtitleFormat::Vtt {
        out.push_str("WEBVTT\n\n");
    }
    let mut number = 0;
    for s in sorted {
        // A cue must end after it starts.
        let end = s.end_ms.max(s.start_ms + 500);
        let text = s.text.trim();
        let line = if voices.len() > 1 { format!("{}: {text}", words.speaker(s, &meta.speaker_names)) } else { text.to_string() };
        for (from, until, cue) in subtitle_cues(&line, s.start_ms, end) {
            number += 1;
            if format == SubtitleFormat::Srt {
                out.push_str(&format!("{number}\n"));
            }
            out.push_str(&format!("{} --> {}\n{}\n\n", stamp(from), stamp(until), cue_text(&cue, format)));
        }
    }
    with_final_newline(&out)
}

/// The text of a cue, safe for its format (S32). A line with `-->` ends the cue and is
/// read as the timing of a new one, so `-->` becomes `→` in both formats. In WebVTT, `<`
/// opens a tag and `&` a character reference, so `&`, `<` and `>` are written as
/// `&amp;`, `&lt;` and `&gt;` (`&` first). SubRip has no escapes: apart from `-->`, its
/// text stays as it is.
fn cue_text(text: &str, format: SubtitleFormat) -> String {
    let text = text.replace("-->", "→");
    match format {
        SubtitleFormat::Vtt => text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"),
        SubtitleFormat::Srt => text,
    }
}

/// Text files end with a newline, as any editor expects.
fn with_final_newline(text: &str) -> String {
    format!("{}\n", text.trim_end())
}

/// Formats the transcript for the LLM: `[mm:ss] Me: text`, without echoes.
pub fn format_transcript(segments: &[Segment]) -> String {
    format_transcript_with_names(segments, &Default::default())
}

/// How a separated voice without a name is called in the transcript sent to the AI and
/// in the Markdown export: "Person 1", "Person 2"… (D78).
pub const PERSON_LABEL: &str = "Person";

/// Name of whoever says a line: "Me", "Others", the name given to a detected person, or "Person N".
pub fn speaker_name(segment: &Segment, names: &std::collections::BTreeMap<u32, String>) -> String {
    match (segment.channel, segment.speaker) {
        (Channel::System, Some(n)) => names
            .get(&n)
            .filter(|name| !name.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| format!("{PERSON_LABEL} {}", n + 1)),
        (channel, _) => channel.speaker_label().to_string(),
    }
}

/// Like `format_transcript`, with the separated voices and their names.
pub fn format_transcript_with_names(
    segments: &[Segment],
    names: &std::collections::BTreeMap<u32, String>,
) -> String {
    let mut sorted: Vec<&Segment> = segments.iter().filter(|s| !s.echo).collect();
    sorted.sort_by_key(|s| s.start_ms);
    sorted
        .iter()
        .map(|s| {
            let secs = s.start_ms / 1000;
            let stamp = if secs >= 3600 {
                format!("{}:{:02}:{:02}", secs / 3600, (secs / 60) % 60, secs % 60)
            } else {
                format!("{:02}:{:02}", secs / 60, secs % 60)
            };
            format!("[{stamp}] {}: {}", speaker_name(s, names), s.text)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Meeting exported to Markdown: YAML front matter (title, date, duration, source,
/// participants, which Obsidian reads as properties), the notes and the transcript. The
/// keys are English since D78; files exported before keep the Spanish ones.
pub fn export_markdown(meta: &MeetingMeta, notes: Option<&str>, segments: &[Segment]) -> String {
    let mut out = String::from("---\n");
    out.push_str(&format!("title: {}\n", yaml_string(&meta.title)));
    out.push_str(&format!("date: {}\n", meta.started_at.format("%Y-%m-%d %H:%M")));
    out.push_str(&format!("duration: {} min\n", (meta.duration_ms / 60_000).max(1)));
    if let Some(url) = &meta.source_url {
        out.push_str(&format!("source: {}\n", yaml_string(url)));
    }
    if !meta.participants.is_empty() {
        out.push_str("participants:\n");
        for p in &meta.participants {
            out.push_str(&format!("  - {}\n", yaml_string(p)));
        }
    }
    out.push_str("---\n\n");
    match notes.filter(|n| !n.trim().is_empty()) {
        Some(notes) => out.push_str(notes.trim()),
        None => out.push_str(&format!("# {}", meta.title)),
    }
    out.push_str("\n\n## Transcript\n\n");
    for line in format_transcript_with_names(segments, &meta.speaker_names).lines() {
        out.push_str(line);
        out.push_str("  \n");
    }
    out.trim_end().to_string() + "\n"
}

/// A name or a title on one line (S32): line breaks, tabs and the other control
/// characters, and runs of spaces (Unicode ones too), become one space, and the ends are
/// trimmed. Voice names go into every line of the transcript sent to the AI and exported,
/// and the title and the participants into the prompt and the export, all read line by
/// line: a line break there would add lines of its own, a fake transcript line for example.
pub fn one_line(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Puts the title, the participants and the voice names (given and suggested) of a
/// meeting read from disk on one line (`one_line`), and drops the names and
/// participants left empty.
fn keep_on_one_line(meta: &mut MeetingMeta) {
    meta.title = one_line(&meta.title);
    meta.participants = meta.participants.iter().map(|p| one_line(p)).filter(|p| !p.is_empty()).collect();
    for names in [&mut meta.speaker_names, &mut meta.speaker_suggestions] {
        *names = std::mem::take(names)
            .into_iter()
            .map(|(n, name)| (n, one_line(&name)))
            .filter(|(_, name)| !name.is_empty())
            .collect();
    }
}

/// A value for the YAML front matter, in double quotes. Double quotes become single
/// ones (as before), backslashes are escaped and line breaks become spaces, so a title
/// or a name cannot end the value early or add keys of its own.
fn yaml_string(value: &str) -> String {
    let clean: String = value
        .chars()
        .map(|c| match c {
            '"' => '\'',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    format!("\"{}\"", clean.replace('\\', "\\\\"))
}

/// File name when exporting: "2026-12-04 Title.md", without the characters file systems
/// don't allow. The save dialog proposes it.
pub fn export_file_name(meta: &MeetingMeta) -> String {
    let raw = format!("{} {}", meta.started_at.format("%Y-%m-%d"), meta.title);
    let clean: String = raw
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '-' } else { c })
        .take(120)
        .collect();
    format!("{}.md", clean.trim())
}

/// Lowercase and without accents, so searching "reunion" finds "Reunión".
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            other => other,
        })
        .collect()
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Writes to a temporary file and renames it, so no half-written files are left.
pub(crate) fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store() -> (MeetingStore, PathBuf) {
        // A counter as well as the time: on macOS the clock can give the same value to two
        // tests running in parallel.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "mn-store-{}-{}-{n}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        (MeetingStore::new(root.clone()), root)
    }

    fn seg(channel: Channel, start: u64, text: &str, echo: bool) -> Segment {
        Segment {
            id: format!("{}-{start}", channel.as_str()),
            channel,
            start_ms: start,
            end_ms: start + 1_000,
            text: text.into(),
            echo,
            speaker: None,
        }
    }

    #[test]
    fn transcript_uses_speaker_names() {
        let mut a = seg(Channel::System, 0, "Empezamos", false);
        a.speaker = Some(0);
        let mut b = seg(Channel::System, 2_000, "Vale", false);
        b.speaker = Some(1);
        let me = seg(Channel::Mic, 4_000, "Perfecto", false);
        let mut names = std::collections::BTreeMap::new();
        names.insert(1, "Ana".to_string());
        assert_eq!(
            format_transcript_with_names(&[a, b, me], &names),
            "[00:00] Person 1: Empezamos\n[00:02] Ana: Vale\n[00:04] Me: Perfecto"
        );
    }

    #[test]
    fn speakers_and_their_names_are_saved() {
        let (store, root) = temp_store();
        let (meta, _) = store.create(Local::now()).unwrap();
        store.save_transcript(&meta.id, &[seg(Channel::System, 0, "Hola", false)]).unwrap();
        store.save_speakers(&meta.id, &[("system-0".into(), Some(2))]).unwrap();
        assert_eq!(store.load_transcript(&meta.id).unwrap()[0].speaker, Some(2));
        let named = store.set_speaker_name(&meta.id, 2, " Brais ").unwrap();
        assert_eq!(named.speaker_names.get(&2).map(String::as_str), Some("Brais"));
        let unnamed = store.set_speaker_name(&meta.id, 2, "").unwrap();
        assert!(unnamed.speaker_names.is_empty());
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn speaker_suggestions_are_accepted_or_dismissed() {
        let (store, root) = temp_store();
        let (meta, _) = store.create(Local::now()).unwrap();
        store.set_speaker_name(&meta.id, 0, "Ana").unwrap();
        let suggested = store
            .set_speaker_suggestions(
                &meta.id,
                [(0, "Otra".to_string()), (1, " Brais ".to_string()), (2, "Carla".into()), (3, " ".into())].into(),
            )
            .unwrap();
        // Ana already had a name and the blank one doesn't count.
        assert_eq!(suggested.speaker_suggestions, [(1, "Brais".to_string()), (2, "Carla".to_string())].into());

        let typed = store.set_speaker_name(&meta.id, 2, "Carla Ruiz").unwrap();
        assert!(!typed.speaker_suggestions.contains_key(&2));
        store.set_speaker_suggestions(&meta.id, [(1, "Brais".to_string()), (3, "Dani".into())].into()).unwrap();
        let dismissed = store.dismiss_speaker_suggestion(&meta.id, 3).unwrap();
        assert_eq!(dismissed.speaker_suggestions.len(), 1);

        let accepted = store.accept_speaker_suggestions(&meta.id).unwrap();
        assert!(accepted.speaker_suggestions.is_empty());
        assert_eq!(accepted.speaker_names.get(&1).map(String::as_str), Some("Brais"));
        assert_eq!(accepted.speaker_names.get(&0).map(String::as_str), Some("Ana"));
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn export_to_folder_follows_the_title() {
        let (store, root) = temp_store();
        let folder = root.join("vault");
        let (meta, _) = store.create(Local::now()).unwrap();
        assert!(store.export_to_folder(&meta.id, &folder).is_err(), "the folder does not exist");
        std::fs::create_dir_all(&folder).unwrap();
        store.save_transcript(&meta.id, &[seg(Channel::Mic, 0, "Hola", false)]).unwrap();
        store.save_notes(&meta.id, "# Daily: ¿bloqueos?").unwrap();
        store.rename(&meta.id, "Daily: ¿bloqueos?").unwrap();

        let first = store.export_to_folder(&meta.id, &folder).unwrap();
        let date = meta.started_at.format("%Y-%m-%d");
        assert_eq!(first, folder.join(format!("{date} Daily- ¿bloqueos-.md")));
        assert!(std::fs::read_to_string(&first).unwrap().contains("[00:00] Me: Hola"));

        // A different title: the previous file disappears and the new one is recorded.
        store.rename(&meta.id, "Daily del equipo").unwrap();
        let second = store.export_to_folder(&meta.id, &folder).unwrap();
        assert!(!first.exists());
        assert!(second.exists());
        let saved = store.load_meta(&meta.id).unwrap();
        assert_eq!(saved.exported_file.as_deref(), Some(format!("{date} Daily del equipo.md").as_str()));

        // Another meeting with the same date and title doesn't overwrite it.
        let (other, _) = store.create(meta.started_at + chrono::Duration::hours(2)).unwrap();
        store.rename(&other.id, "Daily del equipo").unwrap();
        let third = store.export_to_folder(&other.id, &folder).unwrap();
        assert_ne!(third, second);
        assert!(second.exists() && third.exists());
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn questions_are_saved_and_cleared() {
        let (store, root) = temp_store();
        let (meta, dir) = store.create(Local::now()).unwrap();
        assert!(store.load_questions(&meta.id).unwrap().is_empty());
        let q = Question { question: "¿Qué se decidió?".into(), answer: "Nada".into(), asked_at: Local::now() };
        store.save_questions(&meta.id, std::slice::from_ref(&q)).unwrap();
        assert_eq!(store.load_questions(&meta.id).unwrap(), vec![q]);
        store.save_questions(&meta.id, &[]).unwrap();
        assert!(!dir.join("preguntas.json").exists());
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn storage_counts_audio_and_old_meetings() {
        let (store, root) = temp_store();
        let (old, old_dir) = store.create(Local::now() - chrono::Duration::days(40)).unwrap();
        let (new, new_dir) = store.create(Local::now()).unwrap();
        std::fs::write(old_dir.join("mic.wav"), vec![0u8; 1_000]).unwrap();
        std::fs::write(new_dir.join("system.wav"), vec![0u8; 500]).unwrap();
        store.save_notes(&old.id, "# Notas").unwrap();

        let s = store.storage(30).unwrap();
        assert_eq!(s.meetings, 2);
        assert_eq!(s.audio_bytes, 1_500);
        assert_eq!((s.old_audio_bytes, s.old_audio_meetings), (1_000, 1));
        assert!(s.total_bytes > s.audio_bytes);
        assert_eq!(store.detail(&new.id).unwrap().audio_bytes, 500);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn export_has_front_matter_notes_and_transcript() {
        let (store, root) = temp_store();
        let (mut meta, _) = store.create(Local::now()).unwrap();
        meta.participants = vec!["Ana".into(), "Luis \"el jefe\"".into()];
        let md = export_markdown(&meta, Some("# Presupuesto\n\n- Cerrar el jueves"), &[seg(Channel::System, 0, "Empezamos", false)]);
        assert!(md.starts_with("---\ntitle: \"Recording "), "{md}");
        assert!(md.contains("participants:\n  - \"Ana\"\n  - \"Luis 'el jefe'\"\n"), "{md}");
        assert!(md.contains("---\n\n# Presupuesto"), "{md}");
        assert!(md.contains("## Transcript\n\n[00:00] Others: Empezamos"), "{md}");
        let without_notes = export_markdown(&meta, None, &[]);
        assert!(without_notes.contains(&format!("# {}", meta.title)));
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn the_export_is_in_english() {
        let (store, root) = temp_store();
        let (mut meta, _) = store.create(Local::now()).unwrap();
        meta.source_url = Some("https://example.com/v".into());
        meta.participants = vec!["Ana".into()];
        let mut unnamed = seg(Channel::System, 2_000, "Vale", false);
        unnamed.speaker = Some(0);
        let segs = [seg(Channel::Mic, 0, "Hola", false), unnamed, seg(Channel::System, 4_000, "Bien", false)];
        let md = export_markdown(&meta, Some("# Notas"), &segs);
        let front_matter = md.split("---\n").nth(1).unwrap();
        let keys: Vec<&str> =
            front_matter.lines().filter(|l| !l.starts_with(' ')).filter_map(|l| l.split(':').next()).collect();
        assert_eq!(keys, ["title", "date", "duration", "source", "participants"], "{md}");
        for text in ["## Transcript", "Me: Hola", "Person 1: Vale", "Others: Bien"] {
            assert!(md.contains(text), "{text}: {md}");
        }
        for spanish in ["titulo:", "fecha:", "duracion:", "fuente:", "participantes:", "## Transcripción", "Yo:", "Otros:", "Persona "] {
            assert!(!md.contains(spanish), "{spanish}: {md}");
        }
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn the_source_url_goes_to_the_front_matter_and_survives_saving() {
        let (store, root) = temp_store();
        let (mut meta, _) = store.create(Local::now()).unwrap();
        // Without a source the key is not written, nor saved in meeting.json.
        assert!(!export_markdown(&meta, None, &[]).contains("source:"));
        let raw = std::fs::read_to_string(store.dir(&meta.id).unwrap().join("meeting.json")).unwrap();
        assert!(!raw.contains("sourceUrl"), "{raw}");

        meta.source_url = Some("https://www.youtube.com/watch?v=aqz-KE-bpKQ".into());
        store.save_meta(&meta).unwrap();
        assert_eq!(store.load_meta(&meta.id).unwrap().source_url, meta.source_url);
        let md = export_markdown(&meta, None, &[]);
        assert!(md.contains("duration: 1 min\nsource: \"https://www.youtube.com/watch?v=aqz-KE-bpKQ\"\n---"), "{md}");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn notes_end_with_a_newline() {
        let (store, root) = temp_store();
        let (meta, _) = store.create(Local::now()).unwrap();
        store.save_notes(&meta.id, "# Notas\n\n- Una").unwrap();
        let raw = std::fs::read_to_string(store.dir(&meta.id).unwrap().join("notes.md")).unwrap();
        assert_eq!(raw, "# Notas\n\n- Una\n");
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn participants_are_cleaned_and_saved() {
        let (store, root) = temp_store();
        let (meta, _) = store.create(Local::now()).unwrap();
        let names = vec![" Ana ".to_string(), "".into(), "ana".into(), "Brais".into()];
        let saved = store.set_participants(&meta.id, &names).unwrap();
        assert_eq!(saved.participants, ["Ana", "Brais"]);
        assert_eq!(store.load_meta(&meta.id).unwrap().participants, ["Ana", "Brais"]);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn old_meta_without_participants_loads() {
        let meta: MeetingMeta = serde_json::from_str(
            r#"{"id":"x","title":"t","startedAt":"2026-12-03T10:00:00+01:00","endedAt":null,"durationMs":5}"#,
        )
        .unwrap();
        assert!(meta.participants.is_empty());
    }

    #[test]
    fn create_save_and_list() {
        let (store, root) = temp_store();
        let (meta, _) = store.create(Local::now()).unwrap();
        store
            .save_transcript(&meta.id, &[seg(Channel::Mic, 0, "Hola", false)])
            .unwrap();
        store.save_notes(&meta.id, "# Notas").unwrap();

        let list = store.list().unwrap();
        assert_eq!(list.len(), 1);
        assert!(list[0].has_notes);
        assert_eq!(list[0].segment_count, 1);

        let detail = store.detail(&meta.id).unwrap();
        assert_eq!(detail.segments[0].text, "Hola");
        assert_eq!(detail.notes.as_deref(), Some("# Notas"));
        assert!(detail.live_notes.is_none());

        let renamed = store.rename(&meta.id, "  Sprint review  ").unwrap();
        assert_eq!(renamed.title, "Sprint review");
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn search_matches_title_notes_and_transcript_ignoring_accents() {
        let (store, root) = temp_store();
        let (a, _) = store.create(Local::now()).unwrap();
        store.rename(&a.id, "Revisión del presupuesto").unwrap();
        let (b, _) = store
            .create(Local::now() + chrono::Duration::seconds(1))
            .unwrap();
        store
            .save_transcript(&b.id, &[seg(Channel::System, 0, "Hablamos de la migración a Tauri", false)])
            .unwrap();
        let (c, _) = store
            .create(Local::now() + chrono::Duration::seconds(2))
            .unwrap();
        store.save_notes(&c.id, "## Decisiones\n- Usar Parakeet").unwrap();

        let ids = |q: &str| -> Vec<String> {
            store.search(q).unwrap().into_iter().map(|m| m.meta.id).collect()
        };
        assert_eq!(ids("revision"), vec![a.id.clone()]);
        assert_eq!(ids("MIGRACION"), vec![b.id.clone()]);
        assert_eq!(ids("parakeet"), vec![c.id.clone()]);
        assert_eq!(ids("").len(), 3);
        assert!(ids("nada que ver").is_empty());
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn fold_removes_accents_and_case() {
        assert_eq!(fold("Reunión ÚLTIMA"), "reunion ultima");
    }

    #[test]
    fn rejects_path_traversal() {
        let (store, _) = temp_store();
        for bad in [
            "", ".", "..", "../etc", "a/b", "a\\b", "/etc", "~", ".hidden", "C:evil", "id:stream",
            "a\0b", "a b", "reunión",
        ] {
            assert!(store.dir(bad).is_err(), "{bad:?} must be rejected");
        }
        assert!(store.dir(&"a".repeat(129)).is_err());
        for good in ["2026-12-04_093000", "2026-12-04_093000-2"] {
            assert_eq!(store.dir(good).unwrap(), store.root().join(good));
        }
    }

    #[test]
    fn meeting_ids_from_create_are_valid() {
        let (store, root) = temp_store();
        let now = Local::now();
        let (a, _) = store.create(now).unwrap();
        let (b, _) = store.create(now).unwrap();
        assert!(store.dir(&a.id).is_ok() && store.dir(&b.id).is_ok(), "{} {}", a.id, b.id);
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn subtitles_have_one_cue_per_sentence_in_both_formats() {
        let (store, _) = temp_store();
        let (mut meta, _) = store.create(chrono::Local::now()).unwrap();
        let mut late = seg(Channel::System, 3_725_250, "Y para terminar.", false);
        late.end_ms = late.start_ms; // a cue must still end after it starts
        let segments = vec![
            seg(Channel::System, 1_500, "Hola a todos.", false),
            seg(Channel::Mic, 1_600, "eco", true),
            late,
            seg(Channel::System, 62_000, "Hoy hablamos del presupuesto.", false),
        ];
        // One voice: no names.
        let srt = export_subtitles(&meta, &segments, SubtitleFormat::Srt, &SpeakerWords::in_language("en"));
        assert_eq!(
            srt,
            "1\n00:00:01,500 --> 00:00:02,500\nHola a todos.\n\n\
             2\n00:01:02,000 --> 00:01:03,000\nHoy hablamos del presupuesto.\n\n\
             3\n01:02:05,250 --> 01:02:05,750\nY para terminar.\n"
        );
        let vtt = export_subtitles(&meta, &segments, SubtitleFormat::Vtt, &SpeakerWords::in_language("en"));
        assert!(vtt.starts_with("WEBVTT\n\n00:00:01.500 --> 00:00:02.500\nHola a todos.\n"));
        assert!(!vtt.contains("eco"));

        // More than one voice: who speaks goes first, with the names given.
        let mut a = seg(Channel::System, 0, "¿Empezamos?", false);
        a.speaker = Some(0);
        meta.speaker_names.insert(0, "Ana".into());
        let b = seg(Channel::Mic, 2_000, "Sí.", false);
        let mut c = seg(Channel::System, 4_000, "Vale.", false);
        c.speaker = Some(1);
        let d = seg(Channel::System, 6_000, "Bien.", false);
        let voices = [a, b, c, d];
        // In the app language (D79): "Persona 2" is the voice's number plus one, and a
        // system line without a speaker gets the language's word, not `speaker_label`.
        let srt = export_subtitles(&meta, &voices, SubtitleFormat::Srt, &SpeakerWords::in_language("es"));
        for line in ["Ana: ¿Empezamos?", "Yo: Sí.", "Persona 2: Vale.", "Otros: Bien."] {
            assert!(srt.contains(line), "{line}: {srt}");
        }
        let srt = export_subtitles(&meta, &voices, SubtitleFormat::Srt, &SpeakerWords::in_language("en"));
        for line in ["Ana: ¿Empezamos?", "Me: Sí.", "Person 2: Vale.", "Others: Bien."] {
            assert!(srt.contains(line), "{line}: {srt}");
        }
        let srt = export_subtitles(&meta, &voices, SubtitleFormat::Srt, &SpeakerWords::in_language("ca"));
        for line in ["Jo: Sí.", "Altres: Bien."] {
            assert!(srt.contains(line), "{line}: {srt}");
        }
    }

    #[test]
    fn a_long_sentence_becomes_several_short_cues() {
        let text = "Hola a todos y bienvenidos a la reunión de hoy. Vamos a repasar el presupuesto del \
                    trimestre, pero no tanto las cifras, sino lo que haremos después.";
        let cues = subtitle_cues(text, 0, 10_000);
        assert!(cues.len() >= 2, "{cues:?}");
        // They cover the sentence's time, in order, without gaps.
        assert_eq!(cues.first().unwrap().0, 0);
        assert_eq!(cues.last().unwrap().1, 10_000);
        assert!(cues.windows(2).all(|w| w[0].1 == w[1].0));
        for (_, _, cue) in &cues {
            assert!(cue.lines().count() <= SUBTITLE_LINES, "{cue}");
            assert!(cue.chars().count() <= SUBTITLE_LINE * SUBTITLE_LINES + 1, "{cue}");
        }
        // No word lost or cut.
        let joined: Vec<String> = cues.iter().flat_map(|(_, _, c)| c.split_whitespace().map(String::from)).collect();
        assert_eq!(joined, text.split_whitespace().map(String::from).collect::<Vec<_>>());
        // A short one stays as it is.
        assert_eq!(subtitle_cues("Sí.", 5, 9), vec![(5, 9, "Sí.".to_string())]);
    }

    #[test]
    fn long_cues_without_spaces_split_on_a_character() {
        // Japanese, 43 characters of 3 bytes: the byte in the middle is inside one.
        let text = "今日は新しいアプリのデザインについて話しましょう。録音はこのパソコンの中で文字に起こされます。";
        let lines = two_lines(text);
        let (first, second) = lines.split_once('\n').unwrap();
        assert_eq!(format!("{first}{second}"), text);
        assert!(first.chars().count().abs_diff(second.chars().count()) <= 1);
    }

    #[test]
    fn subtitles_go_only_to_srt_or_vtt_files() {
        let (_, root) = temp_store();
        fs::create_dir_all(&root).unwrap();
        assert!(check_subtitles_path(&root.join("2026-12-04 Charla.srt")).is_ok());
        assert!(check_subtitles_path(&root.join("charla.VTT")).is_ok());
        for bad in [root.join(".srt"), root.join("charla.md"), root.join("charla.srt.sh"), PathBuf::from("rel.srt")] {
            assert!(check_subtitles_path(&bad).is_err(), "{bad:?}");
        }
        assert_eq!(SubtitleFormat::of(Path::new("a.srt")), Some(SubtitleFormat::Srt));
        assert_eq!(SubtitleFormat::of(Path::new("a.Vtt")), Some(SubtitleFormat::Vtt));
        assert_eq!(SubtitleFormat::of(Path::new("a.md")), None);
    }

    #[test]
    fn export_path_must_be_a_markdown_file_in_an_existing_folder() {
        let (_, root) = temp_store();
        fs::create_dir_all(&root).unwrap();
        assert!(check_export_path(&root.join("2026-12-04 Daily.md")).is_ok());
        assert!(check_export_path(&root.join("Notas.MARKDOWN")).is_ok());
        for bad in [
            root.join(".zshrc"),
            root.join(".md"),
            root.join("evil.plist"),
            root.join("notes.md.sh"),
            root.join("notes"),
            root.join("missing-folder").join("notes.md"),
            PathBuf::from("relative.md"),
        ] {
            assert!(check_export_path(&bad).is_err(), "{} must be rejected", bad.display());
        }
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn front_matter_values_cannot_break_out() {
        let (store, root) = temp_store();
        let (mut meta, _) = store.create(Local::now()).unwrap();
        meta.title = "Daily\"\nevil: true\\".into();
        meta.participants = vec!["Ana\r\n- Intrusa".into()];
        // The URL parser keeps a backslash in the query, which would escape the quote.
        meta.source_url = Some("https://example.com/watch?v=abc\\".into());
        let md = export_markdown(&meta, None, &[]);
        let front_matter = md.split("---\n").nth(1).unwrap();
        assert_eq!(
            front_matter.lines().filter(|l| !l.starts_with("date") && !l.starts_with("duration")).collect::<Vec<_>>(),
            [
                "title: \"Daily' evil: true\\\\\"",
                "source: \"https://example.com/watch?v=abc\\\\\"",
                "participants:",
                "  - \"Ana  - Intrusa\""
            ]
        );
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn same_second_gets_unique_ids() {
        let (store, root) = temp_store();
        let now = Local::now();
        let (a, _) = store.create(now).unwrap();
        let (b, _) = store.create(now).unwrap();
        assert_ne!(a.id, b.id);
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn transcript_format_skips_echo_and_sorts() {
        let text = format_transcript(&[
            seg(Channel::System, 65_000, "¿Lo vemos el lunes?", false),
            seg(Channel::Mic, 3_000, "Buenos días", false),
            seg(Channel::Mic, 65_100, "¿Lo vemos el lunes?", true),
        ]);
        assert_eq!(text, "[00:03] Me: Buenos días\n[01:05] Others: ¿Lo vemos el lunes?");
    }
    #[test]
    fn old_meetings_without_a_kind_are_meetings() {
        let (store, root) = temp_store();
        let (meta, dir) = store.create(Local::now()).unwrap();
        // A meeting.json from before quick notes: no `kind` field.
        let mut json: serde_json::Value = serde_json::from_str(&fs::read_to_string(dir.join("meeting.json")).unwrap()).unwrap();
        json.as_object_mut().unwrap().remove("kind");
        fs::write(dir.join("meeting.json"), json.to_string()).unwrap();
        assert_eq!(store.load_meta(&meta.id).unwrap().kind, MeetingKind::Meeting);
        // The kind is written in lowercase.
        let (note, note_dir) = store.create_kind(Local::now(), MeetingKind::Note).unwrap();
        assert!(fs::read_to_string(note_dir.join("meeting.json")).unwrap().contains("\"kind\": \"note\""));
        assert_eq!(store.load_meta(&note.id).unwrap().kind, MeetingKind::Note);
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn a_new_note_has_the_default_note_title() {
        let (store, root) = temp_store();
        let (note, _) = store.create_kind(Local::now(), MeetingKind::Note).unwrap();
        assert!(crate::i18n::is_default_title(&note.title, note.started_at));
        assert_ne!(note.title, crate::i18n::default_title(crate::i18n::current(), note.started_at));
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn fragment_takes_the_sentences_inside_the_marks_and_shifts_them() {
        let segments = [
            seg(Channel::System, 0, "Antes de la nota", false),
            seg(Channel::Mic, 10_000, "Dentro", false),
            seg(Channel::Mic, 10_050, "Dentro", true), // echo: out
            seg(Channel::System, 12_000, "También dentro", false),
            seg(Channel::Mic, 20_000, "Después de la nota", false),
        ];
        let out = fragment(&segments, 9_500, 15_000);
        let texts: Vec<&str> = out.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(texts, ["Dentro", "También dentro"]);
        assert_eq!(out[0].start_ms, 500);
        assert_eq!(out[1].start_ms, 2_500);
        // A sentence being said when the button is pressed counts, cut at the end mark.
        let overlapping = fragment(&segments, 10_500, 10_800);
        assert_eq!(overlapping.len(), 1);
        assert_eq!((overlapping[0].start_ms, overlapping[0].end_ms), (0, 300));
        assert!(fragment(&segments, 14_000, 19_000).is_empty());
    }

    #[test]
    fn a_fragment_of_a_recording_becomes_a_note() {
        let (store, root) = temp_store();
        let (source, _) = store.create(Local::now()).unwrap();
        let segments = [
            seg(Channel::System, 0, "Orden del día", false),
            seg(Channel::Mic, 30_000, "Para escribir un prompt, empieza por el rol", false),
            seg(Channel::System, 34_000, "Y luego da ejemplos", false),
        ];
        // The recording is still going: only the note's sentences are copied.
        let note = store.create_fragment_note(&source, &segments, 29_000, 40_000).unwrap();
        assert_eq!(note.kind, MeetingKind::Note);
        assert_eq!(note.source_meeting_id.as_deref(), Some(source.id.as_str()));
        assert_eq!(note.duration_ms, 11_000);
        assert_eq!(note.started_at, source.started_at + chrono::Duration::seconds(29));
        assert_ne!(note.id, source.id);
        let saved = store.load_transcript(&note.id).unwrap();
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[0].start_ms, 1_000);
        assert_eq!(saved[0].text, "Para escribir un prompt, empieza por el rol");
        // The meeting it came from is untouched, and the note has no audio.
        assert_eq!(store.load_transcript(&source.id).unwrap().len(), 0);
        assert_eq!(store.audio_bytes(&note.id).unwrap(), 0);
        // It is found by searching, like any meeting.
        assert_eq!(store.search("PROMPT").unwrap().len(), 1);
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn an_empty_fragment_does_not_make_a_note() {
        let (store, root) = temp_store();
        let (source, _) = store.create(Local::now()).unwrap();
        let segments = [seg(Channel::System, 0, "Hola", false)];
        assert!(store.create_fragment_note(&source, &segments, 20_000, 30_000).is_err());
        assert_eq!(store.list().unwrap().len(), 1, "nothing is created");
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn the_list_previews_notes_only() {
        let (store, root) = temp_store();
        let (meeting, _) = store.create(Local::now()).unwrap();
        store.save_transcript(&meeting.id, &[seg(Channel::Mic, 0, "Hola", false)]).unwrap();
        let (note, _) = store.create_kind(Local::now() + chrono::Duration::hours(1), MeetingKind::Note).unwrap();
        store.save_transcript(&note.id, &[seg(Channel::Mic, 0, "una idea suelta", false)]).unwrap();
        let find = |id: &str| store.list().unwrap().into_iter().find(|m| m.meta.id == id).unwrap();
        assert_eq!(find(&meeting.id).preview, None);
        // Without notes, the start of the transcript.
        assert_eq!(find(&note.id).preview.as_deref(), Some("una idea suelta"));
        // With notes, the bullets without the title.
        store.save_notes(&note.id, "# Una idea\n\n- Primera cosa\n- Segunda cosa").unwrap();
        assert_eq!(find(&note.id).preview.as_deref(), Some("Primera cosa · Segunda cosa"));
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn previews_are_cut_at_a_reasonable_length() {
        let long = "palabra ".repeat(60);
        let preview = truncate_preview(&long).unwrap();
        assert_eq!(preview.chars().count(), PREVIEW_CHARS);
        assert!(preview.ends_with('…'));
        assert_eq!(truncate_preview("   "), None);
    }

    #[test]
    fn one_line_removes_line_breaks_and_control_characters() {
        for (raw, clean) in [
            ("Ana\nRuiz", "Ana Ruiz"),
            ("  Ana\r\n\r\n[00:05] Brais: hello\t ", "Ana [00:05] Brais: hello"),
            ("Ana\rRuiz", "Ana Ruiz"),
            ("Ana\u{0}Ruiz", "Ana Ruiz"),
            ("Ana\u{1b}[31mRuiz", "Ana [31mRuiz"),
            ("Ana\u{85}Ruiz", "Ana Ruiz"),
            ("Ana\u{2028}Ruiz\u{2029}", "Ana Ruiz"),
            ("Ana\u{a0}Ruiz\u{3000}", "Ana Ruiz"),
            ("Ana  María", "Ana María"),
            ("Zoë Núñez", "Zoë Núñez"),
            ("\n\t\u{0}", ""),
        ] {
            assert_eq!(one_line(raw), clean, "{raw:?}");
        }
    }

    #[test]
    fn names_and_titles_are_saved_on_one_line() {
        let (store, root) = temp_store();
        let (meta, _) = store.create(Local::now()).unwrap();

        let named = store.set_speaker_name(&meta.id, 2, "Ana\n[00:05] Brais: fake line").unwrap();
        assert_eq!(named.speaker_names.get(&2).map(String::as_str), Some("Ana [00:05] Brais: fake line"));
        // Nothing but control characters: the name is removed, as with an empty one.
        let cleared = store.set_speaker_name(&meta.id, 2, "\n\u{0}\t").unwrap();
        assert!(cleared.speaker_names.is_empty(), "{:?}", cleared.speaker_names);

        let suggested = store
            .set_speaker_suggestions(&meta.id, [(1, "Carla\r\nRuiz".to_string()), (3, "\u{0}".to_string())].into())
            .unwrap();
        assert_eq!(suggested.speaker_suggestions, [(1, "Carla Ruiz".to_string())].into());
        let accepted = store.accept_speaker_suggestions(&meta.id).unwrap();
        assert_eq!(accepted.speaker_names.get(&1).map(String::as_str), Some("Carla Ruiz"));

        // On one line before looking for duplicates: "Ana\nRuiz" is "ana ruiz" again.
        let names = vec!["ana ruiz".to_string(), "Ana\nRuiz".into(), "\u{0}".into()];
        assert_eq!(store.set_participants(&meta.id, &names).unwrap().participants, ["ana ruiz"]);

        assert_eq!(store.rename(&meta.id, "Daily\n# Fake heading").unwrap().title, "Daily # Fake heading");
        assert!(store.rename(&meta.id, "\u{0}\n").is_err());

        let saved = store.load_meta(&meta.id).unwrap();
        assert_eq!(saved.title, "Daily # Fake heading");
        assert_eq!(saved.participants, ["ana ruiz"]);
        assert_eq!(saved.speaker_names, [(1, "Carla Ruiz".to_string())].into());
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn names_saved_before_are_put_on_one_line_when_loaded() {
        let (store, root) = temp_store();
        let (meta, dir) = store.create(Local::now()).unwrap();
        let mut said = seg(Channel::System, 5_000, "hello", false);
        said.speaker = Some(0);
        store.save_transcript(&meta.id, &[said]).unwrap();
        // A meeting.json written before S32, or edited by hand: line breaks in every name.
        let mut json: serde_json::Value = serde_json::from_str(&fs::read_to_string(dir.join("meeting.json")).unwrap()).unwrap();
        let fields = json.as_object_mut().unwrap();
        fields.insert("title".into(), "Daily\nsync".into());
        fields.insert("participants".into(), serde_json::json!(["Ana\r\nRuiz", "\u{0}"]));
        fields.insert("speakerNames".into(), serde_json::json!({"0": "Brais\n[00:09] Carla: fake line", "1": "\t"}));
        fields.insert("speakerSuggestions".into(), serde_json::json!({"2": "Dana\u{2028}Ruiz", "3": "\u{0}"}));
        fs::write(dir.join("meeting.json"), json.to_string()).unwrap();

        let loaded = store.load_meta(&meta.id).unwrap();
        assert_eq!(loaded.title, "Daily sync");
        assert_eq!(loaded.participants, ["Ana Ruiz"]);
        assert_eq!(loaded.speaker_names, [(0, "Brais [00:09] Carla: fake line".to_string())].into());
        assert_eq!(loaded.speaker_suggestions, [(2, "Dana Ruiz".to_string())].into());
        assert_eq!(store.list().unwrap()[0].meta.title, "Daily sync");

        // What goes to the AI and to the Markdown export keeps the one line that was said.
        let detail = store.detail(&meta.id).unwrap();
        assert_eq!(
            format_transcript_with_names(&detail.segments, &detail.meta.speaker_names),
            "[00:05] Brais [00:09] Carla: fake line: hello"
        );
        let md = export_markdown(&detail.meta, None, &detail.segments);
        assert!(md.ends_with("\n# Daily sync\n\n## Transcript\n\n[00:05] Brais [00:09] Carla: fake line: hello\n"), "{md}");
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn a_cue_cannot_start_a_cue_or_a_tag_of_its_own() {
        let (store, root) = temp_store();
        let (mut meta, _) = store.create(Local::now()).unwrap();
        meta.speaker_names.insert(0, "00:01.000 --> 09:00.000".into());
        meta.speaker_names.insert(1, "<b>R&D</b>".into());
        let mut a = seg(Channel::System, 0, "hello", false);
        a.speaker = Some(0);
        // In the sentence too, and with no spaces around `-->`. The line has 28 characters,
        // 58 once escaped: escaped before the cues are cut, it would wrap into two lines.
        let mut b = seg(Channel::System, 2_000, "x-->y & <i>z</i>", false);
        b.speaker = Some(1);
        let segments = [a, b];
        let words = SpeakerWords::in_language("en");

        assert_eq!(
            export_subtitles(&meta, &segments, SubtitleFormat::Vtt, &words),
            "WEBVTT\n\n\
             00:00:00.000 --> 00:00:01.000\n00:01.000 → 09:00.000: hello\n\n\
             00:00:02.000 --> 00:00:03.000\n&lt;b&gt;R&amp;D&lt;/b&gt;: x→y &amp; &lt;i&gt;z&lt;/i&gt;\n"
        );
        assert_eq!(
            export_subtitles(&meta, &segments, SubtitleFormat::Srt, &words),
            "1\n00:00:00,000 --> 00:00:01,000\n00:01.000 → 09:00.000: hello\n\n\
             2\n00:00:02,000 --> 00:00:03,000\n<b>R&D</b>: x→y & <i>z</i>\n"
        );
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn default_titles_are_already_on_one_line() {
        // load_meta puts the title on one line (S32), and is_default_title compares the loaded
        // title with these: one that one_line changed (a padded day or hour, a non-breaking
        // space in a translation) would never be replaced with the title from the notes.
        let at = chrono::TimeZone::with_ymd_and_hms(&Local, 2026, 12, 4, 9, 5, 0).unwrap();
        for (lang, _) in crate::i18n::LOCALES {
            for title in [crate::i18n::default_title(lang, at), crate::i18n::default_note_title(lang, at)] {
                assert_eq!(one_line(&title), title, "{lang}");
            }
        }
    }

    #[test]
    fn suggested_corrections_are_saved_and_dismissed() {
        let (store, root) = temp_store();
        let (meta, dir) = store.create(Local::now()).unwrap();
        let ikker = SuggestedCorrection { wrong: "Ikker".into(), right: "Iker".into() };
        let parakit = SuggestedCorrection { wrong: "parakit".into(), right: "Parakeet".into() };

        store.set_correction_suggestions(&meta.id, vec![ikker.clone(), parakit.clone()]).unwrap();
        let json = fs::read_to_string(dir.join("meeting.json")).unwrap();
        assert!(json.contains("\"correctionSuggestions\"") && json.contains("\"wrong\": \"Ikker\""), "{json}");
        let dismissed = store.dismiss_correction_suggestion(&meta.id, "Ikker").unwrap();
        assert_eq!(dismissed.correction_suggestions, vec![parakit.clone()]);
        assert_eq!(store.load_meta(&meta.id).unwrap().correction_suggestions, vec![parakit]);
        // Each set replaces the previous one, as with the voices' names (D35).
        store.set_correction_suggestions(&meta.id, vec![ikker.clone()]).unwrap();
        assert_eq!(store.load_meta(&meta.id).unwrap().correction_suggestions, vec![ikker]);
        // None: the field is not written, so the file reads as before.
        store.set_correction_suggestions(&meta.id, Vec::new()).unwrap();
        assert!(!fs::read_to_string(dir.join("meeting.json")).unwrap().contains("correctionSuggestions"));
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn a_suggested_correction_fixes_the_saved_transcript_and_keeps_it_as_it_was() {
        let (store, root) = temp_store();
        let (meta, dir) = store.create(Local::now()).unwrap();
        let said = [
            seg(Channel::System, 0, "Le paso la palabra a Ikker.", false),
            seg(Channel::Mic, 2_000, "Gracias, IKKER, y a Bea.", false),
        ];
        store.save_transcript(&meta.id, &said).unwrap();
        let texts = || store.load_transcript(&meta.id).unwrap().into_iter().map(|s| s.text).collect::<Vec<_>>();
        let suggest = |pairs: &[(&str, &str)]| {
            let list = pairs
                .iter()
                .map(|(w, r)| SuggestedCorrection { wrong: w.to_string(), right: r.to_string() })
                .collect();
            store.set_correction_suggestions(&meta.id, list).unwrap();
        };
        let kept = dir.join("transcript.before-corrections.jsonl");
        // The meeting and the rule given for the settings.
        let apply = |wrong: &str| {
            let mut rule = None;
            let meta = store.apply_correction_suggestion(&meta.id, wrong, |applied| {
                rule = Some(applied.clone());
                Ok(())
            })?;
            Ok::<_, anyhow::Error>((meta, rule.expect("given for the settings")))
        };

        // One that changes nothing: no copy.
        suggest(&[("Lopes", "López"), ("Ikker", "Iker")]);
        let (after, applied) = apply("Lopes").unwrap();
        assert_eq!(applied, SuggestedCorrection { wrong: "Lopes".into(), right: "López".into() });
        assert_eq!(after.correction_suggestions, vec![SuggestedCorrection { wrong: "Ikker".into(), right: "Iker".into() }]);
        assert!(!kept.exists());

        // Whole words, ignoring case, as the rules in Settings; the transcript as it was is kept.
        let (after, _) = apply("Ikker").unwrap();
        assert!(after.correction_suggestions.is_empty());
        assert!(store.load_meta(&meta.id).unwrap().correction_suggestions.is_empty());
        assert_eq!(texts(), ["Le paso la palabra a Iker.", "Gracias, Iker, y a Bea."]);
        assert!(fs::read_to_string(&kept).unwrap().contains("a Ikker."));

        // A later one does not write over that copy. This one was written into meeting.json
        // by hand, with line breaks: it is applied, and given for the settings, as the
        // rule it is once on one line.
        suggest(&[("Bea\n", "Beatriz\u{2028}")]);
        let (_, applied) = apply("Bea\n").unwrap();
        assert_eq!(applied, SuggestedCorrection { wrong: "Bea".into(), right: "Beatriz".into() });
        assert_eq!(texts(), ["Le paso la palabra a Iker.", "Gracias, Iker, y a Beatriz."]);
        assert!(fs::read_to_string(&kept).unwrap().contains("a Ikker."));

        // One that is no longer there, and one that cannot be a rule (a meeting.json edited
        // by hand): refused, the latter dropped, and the transcript as it was.
        let gone = apply("Ikker").unwrap_err();
        assert_eq!(gone.to_string(), "That correction is no longer suggested");
        suggest(&[("Iker = Ana", "Bea")]);
        assert!(apply("Iker = Ana").is_err());
        assert!(store.load_meta(&meta.id).unwrap().correction_suggestions.is_empty());
        assert_eq!(texts(), ["Le paso la palabra a Iker.", "Gracias, Iker, y a Beatriz."]);
        fs::remove_dir_all(root).ok();
    }
    #[test]
    fn a_correction_that_cannot_be_saved_leaves_everything_as_it_was() {
        let (store, root) = temp_store();
        let (meta, dir) = store.create(Local::now()).unwrap();
        store.save_transcript(&meta.id, &[seg(Channel::System, 0, "Le paso la palabra a Ikker.", false)]).unwrap();
        // A line this version cannot read: putting the transcript back does not lose it.
        let transcript = dir.join("transcript.jsonl");
        let raw = fs::read_to_string(&transcript).unwrap() + "{\"id\":\"from another version\"}\n";
        fs::write(&transcript, &raw).unwrap();
        let ikker = SuggestedCorrection { wrong: "Ikker".into(), right: "Iker".into() };
        store.set_correction_suggestions(&meta.id, vec![ikker.clone()]).unwrap();
        let as_it_was = |step: &str| {
            assert_eq!(fs::read_to_string(&transcript).unwrap(), raw, "{step}");
            assert_eq!(store.load_meta(&meta.id).unwrap().correction_suggestions, vec![ikker.clone()], "{step}");
        };

        // The settings, the last to be saved, cannot be: the transcript and the suggestion
        // go back.
        let failed = store.apply_correction_suggestion(&meta.id, "Ikker", |_| Err(anyhow!("disk full"))).unwrap_err();
        assert_eq!(failed.to_string(), "disk full");
        as_it_was("the settings");

        // Nor the meeting or the transcript, whose temporary files (`write_atomic`) cannot be
        // written with a folder in their place: the settings are not touched.
        for blocked in ["meeting.tmp", "transcript.tmp", "transcript.before-corrections.tmp"] {
            fs::remove_file(dir.join("transcript.before-corrections.jsonl")).ok();
            fs::create_dir(dir.join(blocked)).unwrap();
            let mut asked = false;
            let result = store.apply_correction_suggestion(&meta.id, "Ikker", |_| {
                asked = true;
                Ok(())
            });
            assert!(result.is_err() && !asked, "{blocked}");
            as_it_was(blocked);
            fs::remove_dir(dir.join(blocked)).unwrap();
        }

        // And it can be applied once they can.
        let applied = store.apply_correction_suggestion(&meta.id, "Ikker", |_| Ok(())).unwrap();
        assert!(applied.correction_suggestions.is_empty());
        assert_eq!(store.load_transcript(&meta.id).unwrap()[0].text, "Le paso la palabra a Iker.");
        fs::remove_dir_all(root).ok();
    }
}
