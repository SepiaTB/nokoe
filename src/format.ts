/** Utilidades de formato para la interfaz (en español). */

export function formatDuration(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const mm = String(m).padStart(2, "0");
  const ss = String(s).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

export function formatDateTime(iso: string): string {
  return new Date(iso).toLocaleString("es-ES", {
    weekday: "short",
    day: "numeric",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function formatBytes(bytes: number): string {
  if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(1)} GB`;
  if (bytes >= 1e6) return `${Math.round(bytes / 1e6)} MB`;
  if (bytes >= 1e3) return `${Math.round(bytes / 1e3)} KB`;
  return `${bytes} B`;
}

/** Nombre de quien dice una frase: «Yo», «Otros», el nombre asignado a una persona
 * detectada o «Persona N». Igual que `speaker_name` en el núcleo. */
export function speakerName(
  segment: { channel: "mic" | "system"; speaker?: number | null },
  names: Record<string, string> = {},
): string {
  if (segment.channel === "system" && segment.speaker != null) {
    return names[String(segment.speaker)]?.trim() || `Persona ${segment.speaker + 1}`;
  }
  return SPEAKER_LABEL[segment.channel];
}

export const SPEAKER_LABEL: Record<"mic" | "system", string> = {
  mic: "Yo",
  system: "Otros",
};

/** Idiomas que se ofrecen como preferidos (los mismos que `models::LANGUAGES`). */
export const LANGUAGES: { code: string; name: string }[] = [
  { code: "es", name: "Español" },
  { code: "en", name: "English" },
  { code: "ca", name: "Català" },
  { code: "eu", name: "Euskara" },
  { code: "gl", name: "Galego" },
  { code: "fr", name: "Français" },
  { code: "de", name: "Deutsch" },
  { code: "it", name: "Italiano" },
  { code: "pt", name: "Português" },
];

export function languageName(code: string): string {
  return LANGUAGES.find((l) => l.code === code)?.name ?? code;
}
