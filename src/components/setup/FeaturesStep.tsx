import { BellRing, FileDown, Link as LinkIcon, MessageSquare, NotebookPen, Sparkles } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

/** A place in the app, as the labels the person clicks: "Transcripts → Import from URL". */
function path(...labels: string[]) {
  return labels.join(" → ");
}

/**
 * The setup's last page (D92): what else Nokoe does, one line each and where to find it.
 * The places are built from the labels the window shows, so they follow the app language
 * and any renamed button. Meeting detection only where the core lists meeting apps, and
 * videos and podcasts not on Linux, where the core cannot import from a URL (`asset_name`
 * in ytdlp.rs).
 */
export function FeaturesStep({
  platform,
  quickNoteShortcut,
  detection,
}: {
  platform: string;
  quickNoteShortcut: string;
  detection: boolean;
}) {
  const { t } = useTranslation();
  const transcript = t("setup.features.aTranscript");
  const settings = t("nav.settings");
  const items: { icon: ReactNode; title: string; body: string; where: string }[] = [];
  if (platform !== "linux") {
    items.push({
      icon: <LinkIcon size={18} aria-hidden />,
      title: t("setup.features.link.title"),
      body: t("setup.features.link.body"),
      where: path(t("nav.transcripts"), t("transcripts.importUrl")),
    });
  }
  items.push(
    {
      icon: <NotebookPen size={18} aria-hidden />,
      title: t("setup.features.quickNotes.title"),
      body: t("setup.features.quickNotes.body", { shortcut: quickNoteShortcut }),
      where: path(t("nav.notes"), t("recording.quickNote")),
    },
    {
      icon: <MessageSquare size={18} aria-hidden />,
      title: t("setup.features.ask.title"),
      body: t("setup.features.ask.body"),
      where: path(transcript, t("detail.tabAsk")),
    },
    {
      icon: <FileDown size={18} aria-hidden />,
      title: t("setup.features.export.title"),
      body: t("setup.features.export.body"),
      where: `${path(transcript, `${t("detail.export")}, ${t("detail.exportSubtitles")}`)} · ${path(settings, t("settings.notes.title"), t("settings.exportFolder.label"))}`,
    },
    {
      icon: <Sparkles size={18} aria-hidden />,
      title: t("setup.features.notes.title"),
      body: t("setup.features.notes.body"),
      where: `${path(transcript, t("detail.generate"))} · ${path(settings, t("settings.notes.title"))}`,
    },
  );
  if (detection) {
    items.push({
      icon: <BellRing size={18} aria-hidden />,
      title: t("setup.features.detection.title"),
      body: t("setup.features.detection.body"),
      where: path(settings, t("settings.detection.title")),
    });
  }
  return (
    <>
      <p className="help">{t("setup.features.body")}</p>
      <ul className="setup-features">
        {items.map((item) => (
          <li key={item.title} className="setup-feature">
            <span className="setup-feature-icon">{item.icon}</span>
            <div>
              <strong>{item.title}</strong>
              <p>{item.body}</p>
              <p className="help">{item.where}</p>
            </div>
          </li>
        ))}
      </ul>
    </>
  );
}
