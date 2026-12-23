import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { languageLabel, languageName } from "../format";
import i18n from "../i18n";
import { searchLanguages } from "./LanguagePicker";

/** Chromium's language data, which WebView2 uses on Windows: some languages have no name of
 * their own (`own` missing), and Tibetan and Bashkir have no name at all. Written here, so
 * that the tests do not depend on the data of the machine that runs them. */
const DATA: Record<string, { own?: string; en?: string; es?: string; ca?: string }> = {
  es: { en: "Spanish", es: "español", ca: "espanyol" },
  en: { en: "English", es: "inglés", ca: "anglès" },
  ca: { en: "Catalan", es: "catalán", ca: "català" },
  eu: { en: "Basque", es: "euskera", ca: "basc" },
  gl: { en: "Galician", es: "gallego", ca: "gallec" },
  fr: { own: "français", en: "French", es: "francés", ca: "francès" },
  de: { own: "Deutsch", en: "German", es: "alemán", ca: "alemany" },
  it: { own: "italiano", en: "Italian", es: "italiano", ca: "italià" },
  pt: { own: "português", en: "Portuguese", es: "portugués", ca: "portuguès" },
  nl: { own: "Nederlands", en: "Dutch", es: "neerlandés", ca: "neerlandès" },
  fi: { own: "suomi", en: "Finnish", es: "finés", ca: "finès" },
  sl: { own: "slovenščina", en: "Slovenian", es: "esloveno", ca: "eslovè" },
  th: { own: "ไทย", en: "Thai", es: "tailandés", ca: "tai" },
  az: { own: "azərbaycan", en: "Azerbaijani", es: "azerbaiyano", ca: "azerbaidjanès" },
  is: { en: "Icelandic", es: "islandés", ca: "islandès" },
  be: { en: "Belarusian", es: "bielorruso", ca: "belarús" },
  lo: { en: "Lao", es: "lao", ca: "laosià" },
  bo: {},
  ba: {},
};
const CODES = Object.keys(DATA);

class ChromiumDisplayNames {
  static supportedLocalesOf(codes: string[]) {
    return codes.filter((code) => ["en", "es", "ca"].includes(code) || DATA[code]?.own);
  }
  #locale: string;
  constructor([locale]: string[]) {
    this.#locale = locale;
  }
  of(code: string) {
    const names = DATA[code];
    return this.#locale === "en" || this.#locale === "es" || this.#locale === "ca" ? names?.[this.#locale] : names?.own;
  }
}

describe("languages with Chromium's data (D91)", () => {
  // Before any name is asked for: `format.ts` remembers them.
  beforeAll(() => {
    vi.stubGlobal("Intl", Object.create(Intl, { DisplayNames: { value: ChromiumDisplayNames } }));
  });
  afterAll(() => {
    vi.unstubAllGlobals();
  });

  it("shows the languages the app always offered by their own names, Euskara and Galego too", async () => {
    const nine = ["es", "en", "ca", "eu", "gl", "fr", "de", "it", "pt"];
    expect(nine.map(languageName)).toEqual([
      "Español",
      "English",
      "Català",
      "Euskara",
      "Galego",
      "Français",
      "Deutsch",
      "Italiano",
      "Português",
    ]);
    expect(languageLabel("eu")).toBe("Euskara (Basque)");
    await i18n.changeLanguage("es");
    expect(languageLabel("gl")).toBe("Galego (Gallego)");
    // Any other without its own name shows the one in the app language.
    expect(languageLabel("is")).toBe("Islandés");
  });

  it.each([
    ["castellano", "es"],
    ["castellà", "es"],
    ["valenciano", "ca"],
    ["valencià", "ca"],
    ["Valencian", "ca"],
    ["holandés", "nl"],
    ["holandès", "nl"],
    ["euskara", "eu"],
    ["euskera", "eu"],
    ["vasco", "eu"],
    ["galego", "gl"],
    ["finlandés", "fi"],
    ["finlandès", "fi"],
    ["tailandès", "th"],
    ["azerí", "az"],
    ["bielorús", "be"],
    ["laosiano", "lo"],
    ["slovene", "sl"],
    ["tibetan", "bo"],
    ["tibetano", "bo"],
    ["tibetà", "bo"],
    ["bashkir", "ba"],
  ])("typing %s finds %s in any app language", (query, code) => {
    for (const uiLanguage of ["en", "es", "ca"]) {
      expect(searchLanguages(query, CODES, uiLanguage)).toEqual([code]);
    }
  });
});
