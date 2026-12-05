/**
 * UI languages (D48, D57): i18next with one JSON file per language in `locales/`.
 * Adding a language means adding `locales/<code>.json` with the same keys as
 * `en.json` (`locales.test.ts` checks it). The core reads the same files for the
 * menu bar menu and its messages (`src-tauri/src/i18n.rs`).
 *
 * The app setting `appLanguage` is a language code, or empty to follow the system,
 * which the core resolves (`AppInfo.systemLanguage`). English is the fallback.
 */
import i18next from "i18next";
import { initReactI18next } from "react-i18next";
import type en from "./locales/en.json";

type Locale = typeof en;

const files = import.meta.glob<{ default: Locale }>("./locales/*.json", { eager: true });

const resources: Record<string, { translation: Locale }> = Object.fromEntries(
  Object.entries(files).map(([path, file]) => [path.replace(/^.*\/([\w-]+)\.json$/, "$1"), { translation: file.default }]),
);

export const DEFAULT_LANGUAGE = "en";

/** Languages the app is translated into, with their own names (English first). */
export const APP_LANGUAGES: { code: string; name: string }[] = Object.entries(resources)
  .map(([code, r]) => ({ code, name: r.translation.language.name }))
  .sort((a, b) => (a.code === DEFAULT_LANGUAGE ? -1 : b.code === DEFAULT_LANGUAGE ? 1 : a.name.localeCompare(b.name)));

export function isAppLanguage(code: string): boolean {
  return Object.prototype.hasOwnProperty.call(resources, code);
}

/** The first supported language in a list of preferences ("es-ES", "ca"…), or English.
 * The same rule as `i18n::resolve` in the core. */
export function resolveLanguage(preferred: readonly string[]): string {
  for (const tag of preferred) {
    const base = tag.toLowerCase().split(/[-_]/)[0];
    if (isAppLanguage(base)) return base;
  }
  return DEFAULT_LANGUAGE;
}

/** Language to use: the one chosen in Settings or, if empty, the system's. */
export function effectiveLanguage(setting: string, systemLanguage: string): string {
  return resolveLanguage([setting, systemLanguage].filter(Boolean));
}

/** The last language used, so the window opens in it before the settings load. */
const HINT_KEY = "appLanguage";

function initialLanguage(): string {
  try {
    const hint = localStorage.getItem(HINT_KEY);
    if (hint && isAppLanguage(hint)) return hint;
  } catch {
    // Storage not available: use the browser's language.
  }
  return resolveLanguage(typeof navigator === "undefined" ? [] : (navigator.languages ?? [navigator.language]));
}

void i18next.use(initReactI18next).init({
  resources,
  lng: initialLanguage(),
  fallbackLng: DEFAULT_LANGUAGE,
  initAsync: false,
  interpolation: { escapeValue: false },
  react: { transKeepBasicHtmlNodesFor: ["br", "strong", "i", "p", "code"] },
});
document.documentElement.lang = i18next.language;

/** Switches the UI to that language (an unknown code falls back to English). */
export function applyLanguage(code: string) {
  const lang = isAppLanguage(code) ? code : DEFAULT_LANGUAGE;
  if (i18next.language !== lang) void i18next.changeLanguage(lang);
  document.documentElement.lang = lang;
  try {
    localStorage.setItem(HINT_KEY, lang);
  } catch {
    // Only a hint for the next start.
  }
}

/** Text for a key built at runtime (a model or template id), or `fallback` if the
 * translations don't have it. */
export function catalogText(key: string, fallback: string): string {
  return i18next.exists(key) ? (i18next.t as (key: string) => string)(key) : fallback;
}

/** Name of a notes template: translated if it is a built-in one. */
export function templateName(template: { id: string; name: string; custom?: boolean }): string {
  return template.custom ? template.name : catalogText(`templates.${template.id}.name`, template.name);
}

export function templateDescription(template: { id: string; description: string; custom?: boolean }): string {
  return template.custom ? template.description : catalogText(`templates.${template.id}.description`, template.description);
}

export default i18next;
