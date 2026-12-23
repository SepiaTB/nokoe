import { AudioLines, Captions, Copy, FileDown, FolderOpen, Trash2 } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect, useRef, useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import { api, EVENTS } from "../api";
import { formatBytes, formatDateTime, formatDuration, formatPercent } from "../format";
import { useTauriEvent } from "../hooks";
import { templateName } from "../i18n";
import type { ImportProgressEvent, MeetingDetail, NotesStatusEvent, Settings, SpeechModelInfo, TemplateInfo } from "../types";
import { ChipsInput } from "./ChipsInput";
import { CorrectionsPanel } from "./CorrectionsPanel";
import { LanguageSelectOptions } from "./LanguagePicker";
import { Markdown } from "./Markdown";
import { QuestionsPanel } from "./QuestionsPanel";
import { TranscriptList } from "./TranscriptList";
import { VoicesPanel } from "./VoicesPanel";

type Props = {
  id: string;
  onBack: () => void;
  onOpenSettings: () => void;
};

type Tab = "notes" | "transcript" | "live" | "ask";

/**
 * A transcript or a quick note: notes, transcript, live notes and questions (a meeting
 * in the code, D49). A quick note (kind `note`, D59) is the same screen without what only
 * makes sense for a meeting: participants, voices and templates.
 */
export function MeetingDetailView({ id, onBack, onOpenSettings }: Props) {
  const { t } = useTranslation();
  const [detail, setDetail] = useState<MeetingDetail | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [tab, setTab] = useState<Tab>("notes");
  const [generating, setGenerating] = useState(false);
  // The voices are being separated after the recording or import; the notes follow.
  const [separating, setSeparating] = useState(false);
  const [editingTitle, setEditingTitle] = useState(false);
  const [title, setTitle] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [templates, setTemplates] = useState<TemplateInfo[]>([]);
  const [retranscribe, setRetranscribe] = useState(false);
  const [retranscribing, setRetranscribing] = useState<{ progress: number; model: string } | null>(null);
  const [peopleOpen, setPeopleOpen] = useState(false);
  const [confirmAudio, setConfirmAudio] = useState(false);
  const [exported, setExported] = useState(false);
  const [subtitlesExported, setSubtitlesExported] = useState(false);
  const firstLoad = useRef(true);

  function load() {
    api
      .getMeeting(id)
      .then((d) => {
        setDetail(d);
        setTitle(d.meta.title);
        // Steps that started before the view opened (after an import, for example).
        setSeparating(d.processing === "voices");
        if (d.processing === "notes") setGenerating(true);
        // A quick note without AI notes opens on what was said.
        if (firstLoad.current && d.meta.kind === "note" && !d.notes) setTab("transcript");
        firstLoad.current = false;
      })
      .catch((e) => setError(String(e)));
  }

  useEffect(() => {
    firstLoad.current = true;
    load();
    api.getSettings().then(setSettings);
    api.listTemplates().then(setTemplates).catch(() => undefined);
  }, [id]);

  async function chooseTemplate(template: string) {
    if (!detail || !settings) return;
    const value = template === settings.defaultTemplate ? null : template;
    try {
      const meta = await api.setMeetingTemplate(id, value);
      setDetail((d) => (d ? { ...d, meta } : d));
    } catch (e) {
      setError(String(e));
    }
  }

  useTauriEvent<NotesStatusEvent>(EVENTS.notesStatus, (e) => {
    if (e.meetingId !== id) return;
    setGenerating(e.status === "generating");
    if (e.status === "error") setError(e.error);
    if (e.status === "ready") {
      setError(null);
      load();
    }
  });
  useTauriEvent<ImportProgressEvent>(EVENTS.retranscribeProgress, (e) => {
    if (e.meetingId !== id) return;
    if (e.stage === "transcribing") setRetranscribing({ progress: e.progress, model: e.file });
    // Also when it was started from this view before leaving it and coming back.
    if (e.stage === "done" || e.stage === "error") setRetranscribing(null);
  });
  useTauriEvent(EVENTS.meetingsChanged, () => {
    if (!editingTitle) load();
  });

  async function generate() {
    setError(null);
    setGenerating(true);
    setTab("notes");
    try {
      await api.generateNotes(id);
      load();
    } catch (e) {
      setError(String(e));
    } finally {
      setGenerating(false);
    }
  }

  async function saveTitle() {
    setEditingTitle(false);
    if (!detail || title.trim() === detail.meta.title) return;
    try {
      await api.renameMeeting(id, title);
      load();
    } catch (e) {
      setError(String(e));
      setTitle(detail.meta.title);
    }
  }

  async function saveParticipants(participants: string[]) {
    if (!detail) return;
    setDetail({ ...detail, meta: { ...detail.meta, participants } });
    try {
      const meta = await api.setParticipants(id, participants);
      setDetail((d) => (d ? { ...d, meta } : d));
    } catch (e) {
      setError(String(e));
    }
  }

  async function exportMarkdown() {
    if (!detail) return;
    try {
      // The core opens the save dialog and writes the file; null means cancelled.
      const path = await api.exportMeeting(id);
      if (!path) return;
      setExported(true);
      window.setTimeout(() => setExported(false), 2000);
    } catch (e) {
      setError(String(e));
    }
  }

  async function exportSubtitles() {
    try {
      const path = await api.exportSubtitles(id);
      if (!path) return;
      setSubtitlesExported(true);
      window.setTimeout(() => setSubtitlesExported(false), 2000);
    } catch (e) {
      setError(String(e));
    }
  }

  async function removeAudio() {
    if (!confirmAudio) {
      setConfirmAudio(true);
      window.setTimeout(() => setConfirmAudio(false), 4000);
      return;
    }
    setConfirmAudio(false);
    try {
      await api.deleteMeetingAudio(id);
      load();
    } catch (e) {
      setError(String(e));
    }
  }

  async function remove() {
    if (!confirmDelete) {
      setConfirmDelete(true);
      window.setTimeout(() => setConfirmDelete(false), 4000);
      return;
    }
    try {
      await api.deleteMeeting(id);
      onBack();
    } catch (e) {
      setError(String(e));
      setConfirmDelete(false);
    }
  }

  async function copyNotes() {
    if (!detail) return;
    // A note without AI notes copies what was said.
    const text = detail.notes ?? detail.segments.filter((s) => !s.echo).map((s) => s.text).join("\n");
    if (!text) return;
    await navigator.clipboard.writeText(text);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1500);
  }

  if (!detail) {
    return (
      <section className="panel">
        <button className="link" onClick={onBack}>{t("detail.back")}</button>
        {error ? <p className="error">{error}</p> : <p className="placeholder">{t("common.loading")}</p>}
      </section>
    );
  }

  const noProvider = settings !== null && !settings.notesEnabled;
  // The notes follow the voices only with automatic notes on (D82).
  const notesFollow = settings !== null && settings.notesEnabled && settings.autoNotes;
  const separatingText = notesFollow ? t("detail.separatingVoices") : t("detail.separatingVoicesOnly");
  // With "Automatic", the template the AI picked for the current notes (D36).
  const currentTemplate = settings ? (detail.meta.template ?? settings.defaultTemplate) : null;
  const chosenTemplate =
    currentTemplate === "automatica" && detail.notes && detail.meta.templateUsed
      ? templates.filter((x) => x.id === detail.meta.templateUsed).map(templateName)[0]
      : undefined;
  const voices = new Set(detail.segments.filter((s) => s.speaker != null).map((s) => s.speaker)).size;
  const unnamed = [...new Set(detail.segments.map((s) => s.speaker).filter((s) => s != null))].filter(
    (s) => !detail.meta.speakerNames[String(s)],
  ).length;
  const suggested = Object.keys(detail.meta.speakerSuggestions ?? {}).filter(
    (n) => !detail.meta.speakerNames[n],
  ).length;
  const peopleSummary =
    [
      detail.meta.participants.length
        ? t("detail.participants", { count: detail.meta.participants.length })
        : t("detail.noParticipants"),
      voices
        ? `${t("detail.voices", { count: voices })}${unnamed ? ` (${t("detail.unnamed", { count: unnamed })})` : ""}`
        : null,
      suggested ? t("detail.suggestedNames", { count: suggested }) : null,
    ]
      .filter(Boolean)
      .join(" · ");
  const visibleSegments = detail.segments.filter((s) => !s.echo).length;
  const isNote = detail.meta.kind === "note";
  const canCopy = !!detail.notes || (isNote && visibleSegments > 0);
  // Corrections the AI suggests for the transcript (#4), shown in its tab.
  const corrections = detail.meta.correctionSuggestions ?? [];
  const transcriptTabLabel = corrections.length
    ? t("detail.tabTranscriptCorrections", { count: corrections.length })
    : undefined;

  return (
    <section className="panel">
      <div className="detail-top">
        <button className="link" onClick={onBack}>{isNote ? t("detail.backNotes") : t("detail.back")}</button>
        <div className="icon-actions">
          {canCopy && (
            <button
              className="icon-button"
              onClick={copyNotes}
              aria-label={copied ? t("detail.copied") : detail.notes ? t("detail.copyNotes") : t("detail.copyTranscript")}
              title={detail.notes ? t("detail.copyNotes") : t("detail.copyTranscript")}
            >
              <Copy size={16} aria-hidden />
            </button>
          )}
          <button
            className="icon-button"
            onClick={exportMarkdown}
            aria-label={exported ? t("detail.exported") : t("detail.export")}
            title={t("detail.exportTitle")}
          >
            <FileDown size={16} aria-hidden />
          </button>
          {visibleSegments > 0 && (
            <button
              className="icon-button"
              onClick={exportSubtitles}
              aria-label={subtitlesExported ? t("detail.exported") : t("detail.exportSubtitles")}
              title={t("detail.exportSubtitlesTitle")}
            >
              <Captions size={16} aria-hidden />
            </button>
          )}
          <button
            className="icon-button"
            onClick={() => api.openMeetingFolder(id)}
            aria-label={t("detail.openFolder")}
            title={t("detail.openFolderTitle")}
          >
            <FolderOpen size={16} aria-hidden />
          </button>
          <button
            className={confirmDelete ? "icon-button danger-outline with-text" : "icon-button"}
            onClick={remove}
            aria-label={confirmDelete ? t("common.confirmDelete") : t("common.delete")}
            title={t("detail.deleteTitle")}
          >
            <Trash2 size={16} aria-hidden />
            {confirmDelete && <span>{t("common.confirmDelete")}</span>}
          </button>
        </div>
      </div>

      <div className="detail-header">
        {editingTitle ? (
          <input
            className="title-input"
            aria-label={t("detail.titleLabel")}
            value={title}
            autoFocus
            onChange={(e) => setTitle(e.target.value)}
            onBlur={saveTitle}
            onKeyDown={(e) => {
              if (e.key === "Enter") saveTitle();
              if (e.key === "Escape") {
                setTitle(detail.meta.title);
                setEditingTitle(false);
              }
            }}
          />
        ) : (
          <h2 className="editable" title={t("detail.titleHint")} onClick={() => setEditingTitle(true)}>
            {detail.meta.title}
          </h2>
        )}
        <span className="meeting-meta">
          {formatDateTime(detail.meta.startedAt)} ·{" "}
          {detail.meta.endedAt ? formatDuration(detail.meta.durationMs) : t("common.inProgress")} ·{" "}
          {t("common.sentences", { count: visibleSegments })} ·{" "}
          {detail.meta.sourceMeetingId && <>{t("detail.fromRecording")} · </>}
          {detail.audioBytes > 0 ? (
            <>
              {t("detail.audio", { size: formatBytes(detail.audioBytes) })}{" "}
              <button className="link inline" onClick={removeAudio} title={t("detail.deleteAudioTitle")}>
                {confirmAudio ? t("detail.confirmDeleteAudio") : t("detail.deleteAudio")}
              </button>
            </>
          ) : (
            t("detail.noAudio")
          )}
        </span>
        {detail.meta.sourceUrl && (
          <span className="meeting-meta source-url">
            {t("detail.source")}:{" "}
            {/^https?:\/\//.test(detail.meta.sourceUrl) ? (
              <button className="link inline" onClick={() => openUrl(detail.meta.sourceUrl!).catch((e) => setError(String(e)))}>
                {detail.meta.sourceUrl}
              </button>
            ) : (
              detail.meta.sourceUrl
            )}
          </span>
        )}
      </div>

      {retranscribing && (
        <div className="import-progress" role="status">
          <span>
            {retranscribing.model
              ? t("detail.retranscribingWith", {
                  model: retranscribing.model,
                  percent: formatPercent(retranscribing.progress),
                })
              : t("detail.retranscribing", { percent: formatPercent(retranscribing.progress) })}
          </span>
          <progress value={retranscribing.progress} max={1} />
        </div>
      )}

      {!isNote && (
        <details className="people" open={peopleOpen} onToggle={(e) => setPeopleOpen(e.currentTarget.open)}>
          <summary>{peopleSummary}</summary>
          <ChipsInput
            id="participantes"
            label={t("detail.participantsLabel")}
            values={detail.meta.participants}
            onChange={saveParticipants}
            placeholder={t("detail.participantsPlaceholder")}
            help={detail.notes ? t("detail.participantsHelpRegenerate") : t("detail.participantsHelp")}
          />

          <VoicesPanel
            meetingId={id}
            segments={detail.segments}
            meta={detail.meta}
            onMetaChange={(meta) => setDetail((d) => (d ? { ...d, meta } : d))}
            onDiarized={load}
          />
        </details>
      )}

      {error && <p className="error">{error}</p>}

      <nav className="subtabs">
        <button className={tab === "notes" ? "tab active" : "tab"} onClick={() => setTab("notes")}>
          {isNote ? t("detail.tabNote") : t("detail.tabNotes")}
        </button>
        <button
          className={tab === "transcript" ? "tab active" : "tab"}
          onClick={() => setTab("transcript")}
          aria-label={transcriptTabLabel}
          title={transcriptTabLabel}
        >
          {t("detail.tabTranscript")}
          {corrections.length > 0 && (
            <span className="tab-count" aria-hidden>
              {corrections.length}
            </span>
          )}
        </button>
        {detail.liveNotes && (
          <button className={tab === "live" ? "tab active" : "tab"} onClick={() => setTab("live")}>
            {t("detail.tabLive")}
          </button>
        )}
        <button className={tab === "ask" ? "tab active" : "tab"} onClick={() => setTab("ask")}>
          {t("detail.tabAsk")}
        </button>
      </nav>
      {/* Each action next to what it changes: the notes here, the transcript in its tab. */}
      {tab === "notes" && (
        <>
          <div className="actions tab-toolbar">
            {!isNote && templates.length > 0 && settings && (
              <select
                aria-label={t("detail.template")}
                value={detail.meta.template ?? settings.defaultTemplate}
                onChange={(e) => chooseTemplate(e.target.value)}
                disabled={noProvider}
              >
                {templates.map((x) => (
                  <option key={x.id} value={x.id}>
                    {x.id === "automatica" && chosenTemplate ? `${templateName(x)} (${chosenTemplate})` : templateName(x)}
                  </option>
                ))}
              </select>
            )}
            <button
              className="primary"
              onClick={generate}
              disabled={generating || separating || noProvider || visibleSegments === 0}
              title={noProvider ? t("detail.enableNotesTitle") : undefined}
            >
              {generating
                ? t("detail.generating")
                : separating
                  ? separatingText
                  : isNote
                  ? detail.notes
                    ? t("detail.regenerateNote")
                    : t("detail.generateNote")
                  : detail.notes
                    ? t("detail.regenerate")
                    : t("detail.generate")}
            </button>
          </div>
          {noProvider && (
            <p className="placeholder">
              <Trans
                i18nKey="detail.enableNotes"
                components={{ settings: <button className="link inline" onClick={onOpenSettings} /> }}
              />
            </p>
          )}
        </>
      )}
      {tab === "transcript" && (
        <div className="actions tab-toolbar">
          <button
            className={retranscribe ? "with-icon active" : "with-icon"}
            onClick={() => setRetranscribe((r) => !r)}
            disabled={detail.audioBytes === 0 || retranscribing !== null}
            aria-expanded={retranscribe}
            title={detail.audioBytes === 0 ? t("detail.retranscribeNoAudio") : t("detail.retranscribeTitle")}
          >
            <AudioLines size={16} aria-hidden />
            {t("detail.retranscribe")}
          </button>
        </div>
      )}
      {tab === "transcript" && retranscribe && (
        <RetranscribePanel
          onCancel={() => setRetranscribe(false)}
          onStart={async (model, language) => {
            setRetranscribe(false);
            setError(null);
            setRetranscribing({ progress: 0, model: "" });
            try {
              await api.retranscribeMeeting(id, model, language || null);
              setTab("transcript");
              load();
            } catch (e) {
              setError(String(e));
            } finally {
              setRetranscribing(null);
            }
          }}
        />
      )}
      {tab === "transcript" && (
        <CorrectionsPanel
          meetingId={id}
          suggestions={corrections}
          disabled={generating || separating || retranscribing !== null}
          onReload={load}
          onMetaChange={(meta) => setDetail((d) => (d ? { ...d, meta } : d))}
        />
      )}

      <div className="transcript">
        {tab === "notes" &&
          (detail.notes ? (
            <Markdown text={detail.notes} />
          ) : (
            <p className="placeholder">
              {generating
                ? t("detail.generating")
                : separating
                  ? separatingText
                  : !isNote && settings !== null && !noProvider
                    ? t("detail.noNotesYet")
                    : t("detail.noNotes")}
            </p>
          ))}
        {tab === "transcript" && (
          <TranscriptList
            segments={detail.segments}
            speakerNames={detail.meta.speakerNames}
            emptyText={t("detail.noSentences")}
          />
        )}
        {tab === "live" && detail.liveNotes && <Markdown text={detail.liveNotes} />}
        {tab === "ask" && (
          <QuestionsPanel meetingId={id} disabled={noProvider} onOpenSettings={onOpenSettings} />
        )}
      </div>
    </section>
  );
}

/** Picks the model and language to re-transcribe the meeting with (D40). */
function RetranscribePanel({
  onStart,
  onCancel,
}: {
  onStart: (model: string, language: string) => void;
  onCancel: () => void;
}) {
  const { t } = useTranslation();
  const [models, setModels] = useState<SpeechModelInfo[]>([]);
  const [model, setModel] = useState("");
  const [language, setLanguage] = useState("");
  const [mine, setMine] = useState<string[]>([]);

  useEffect(() => {
    Promise.all([api.listSpeechModels(), api.getSettings()])
      .then(([list, settings]) => {
        const usable = list.filter((m) => m.downloaded && m.available);
        setModels(usable);
        setModel(usable.find((m) => m.id === settings.speechModel)?.id ?? usable[0]?.id ?? "");
        setLanguage(settings.transcriptionLanguage);
        setMine(settings.languages);
      })
      .catch(() => undefined);
  }, []);

  const chosen = models.find((m) => m.id === model);
  // A language the chosen model does not know is not offered or sent: Whisper detects it (D91).
  const known = chosen?.engine === "whisper" && chosen.languages.includes(language) ? language : "";
  return (
    <div className="retranscribe-panel">
      <div className="retranscribe-controls">
        <span>{t("retranscribe.with")}</span>
        <select aria-label={t("retranscribe.model")} value={model} onChange={(e) => setModel(e.target.value)}>
          {models.map((m) => (
            <option key={m.id} value={m.id}>
              {m.name}
            </option>
          ))}
        </select>
        {chosen?.engine === "whisper" && (
          <select aria-label={t("retranscribe.language")} value={known} onChange={(e) => setLanguage(e.target.value)}>
            <option value="">{t("retranscribe.autoLanguage")}</option>
            <LanguageSelectOptions codes={chosen.languages} mine={mine} />
          </select>
        )}
        <button className="primary" disabled={!model} onClick={() => onStart(model, known)}>
          {t("retranscribe.start")}
        </button>
        <button onClick={onCancel}>{t("common.cancel")}</button>
      </div>
      {chosen?.cpuOnly && <span className="help">{t("retranscribe.cpuOnly")}</span>}
      <span className="help">{t("retranscribe.help")}</span>
    </div>
  );
}
