/** Formatting helpers for the UI, in the app language. */
import i18n from "./i18n";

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
  return new Date(iso).toLocaleString(i18n.language, {
    weekday: "short",
    day: "numeric",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function formatBytes(bytes: number): string {
  if (bytes >= 1e9) {
    const gb = (bytes / 1e9).toLocaleString(i18n.language, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
    return `${gb} GB`;
  }
  if (bytes >= 1e6) return `${Math.round(bytes / 1e6)} MB`;
  if (bytes >= 1e3) return `${Math.round(bytes / 1e3)} KB`;
  return `${bytes} B`;
}

/** A 0..1 fraction as a percentage, written the way the language does ("42%", "42 %"). */
export function formatPercent(fraction: number): string {
  return i18n.t("common.percent", { value: Math.round(fraction * 100) });
}

/** Name of whoever says a line: "Me", "Others", the name given to a detected person,
 * or "Person N", in the app language. The core writes the English labels in what it
 * sends to the AI and in the Markdown export (`speaker_name`, D78). */
export function speakerName(
  segment: { channel: "mic" | "system"; speaker?: number | null },
  names: Record<string, string> = {},
): string {
  if (segment.channel === "system" && segment.speaker != null) {
    return names[String(segment.speaker)]?.trim() || i18n.t("common.person", { number: segment.speaker + 1 });
  }
  return speakerLabel(segment.channel);
}

export function speakerLabel(channel: "mic" | "system"): string {
  return i18n.t(channel === "mic" ? "common.me" : "common.others");
}

const ownNames = new Map<string, string | null>();

/** Own names for when the system has none: Chromium (WebView2, on Windows) has no data in
 * Basque or Galician. Only these two, which the app already showed by their own names before
 * it took them from the system (D91). */
const OWN_NAMES = new Map([
  ["eu", "Euskara"],
  ["gl", "Galego"],
]);

/** A language's own name ("Català", "Deutsch", "中文") from the system's language data
 * (`Intl.DisplayNames`, D91), or from `OWN_NAMES`; its name in the app language when neither
 * has one ("Latin"); or the code. */
export function languageName(code: string): string {
  let own = ownNames.get(code);
  if (own === undefined) {
    try {
      own = Intl.DisplayNames.supportedLocalesOf([code]).length
        ? (new Intl.DisplayNames([code], { type: "language", fallback: "none" }).of(code) ?? null)
        : null;
    } catch {
      // No `Intl.DisplayNames` here, or not a language code.
      own = null;
    }
    own ??= OWN_NAMES.get(code) ?? null;
    ownNames.set(code, own);
  }
  return own ? capitalized(own) : languageNameIn(code, i18n.language);
}

const namesIn = new Map<string, Intl.DisplayNames | null>();

/** A language's name in `uiLanguage` ("Catalan", "Alemán"), from the system's language data,
 * with a capital first letter; the code itself when there is none. */
export function languageNameIn(code: string, uiLanguage: string): string {
  let names = namesIn.get(uiLanguage);
  if (names === undefined) {
    try {
      names = new Intl.DisplayNames([uiLanguage], { type: "language", fallback: "none" });
    } catch {
      // No `Intl.DisplayNames` here: the code is all there is.
      names = null;
    }
    namesIn.set(uiLanguage, names);
  }
  let name: string | undefined;
  try {
    name = names?.of(code);
  } catch {
    // `of` throws a RangeError for what is not a language code ("e s").
  }
  return name ? capitalized(name) : code;
}

/** The first letter in upper case, in the scripts that have one ("català" → "Català"; "中文"
 * stays as it is). */
function capitalized(name: string): string {
  return /^[\p{Script=Latin}\p{Script=Cyrillic}\p{Script=Greek}\p{Script=Armenian}]/u.test(name)
    ? name.charAt(0).toUpperCase() + name.slice(1)
    : name;
}

/** A language as a list shows it: its own name and, when it differs, its name in the app
 * language ("Deutsch (German)"). They are the same string for the app language itself (both
 * read from its data) and when the system has no own name (`languageName` falls back). */
export function languageLabel(code: string): string {
  const own = languageName(code);
  const inApp = languageNameIn(code, i18n.language);
  return own === inApp ? own : `${own} (${inApp})`;
}

/** Languages in the alphabetical order of their own names, as the app language sorts them. */
export function sortLanguages(codes: string[]): string[] {
  return [...codes].sort((a, b) => languageName(a).localeCompare(languageName(b), i18n.language));
}

/** Every language the transcription models know, once each, in alphabetical order (D91). */
export function modelLanguages(models: { languages: string[] }[]): string[] {
  return sortLanguages([...new Set(models.flatMap((m) => m.languages))]);
}
