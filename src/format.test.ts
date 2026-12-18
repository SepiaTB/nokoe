import { describe, expect, it, vi } from "vitest";
import { formatBytes, formatDuration, languageLabel, languageName, languageNameIn, modelLanguages } from "./format";
import i18n from "./i18n";

describe("formatDuration", () => {
  it("uses mm:ss and adds the hours only when needed", () => {
    expect(formatDuration(0)).toBe("00:00");
    expect(formatDuration(65_400)).toBe("01:05");
    expect(formatDuration(3_725_000)).toBe("1:02:05");
  });

  it("does not show negative times", () => {
    expect(formatDuration(-500)).toBe("00:00");
  });
});

describe("formatBytes", () => {
  it("picks the unit", () => {
    expect(formatBytes(670_000_000)).toBe("670 MB");
    expect(formatBytes(1_500_000_000)).toBe("1.5 GB");
    expect(formatBytes(512)).toBe("512 B");
  });
});

describe("languageNameIn", () => {
  it("names a language in the given language, with a capital, or gives back the code", () => {
    expect(languageNameIn("ca", "en")).toBe("Catalan");
    expect(languageNameIn("de", "es")).toBe("Alemán");
    expect(languageNameIn("en", "ca")).toBe("Anglès");
    expect(languageNameIn("xx", "en")).toBe("xx");
    expect(languageNameIn("e s", "en")).toBe("e s");
  });
});

describe("language names (D91)", () => {
  it("gives a language its own name, with a capital, or the code", () => {
    expect(languageName("ca")).toBe("Català");
    expect(languageName("de")).toBe("Deutsch");
    expect(languageName("zh")).toBe("中文");
    expect(languageName("xx")).toBe("xx");
  });

  it("uses the name in the app language when the system has no data in the language itself", () => {
    const supported = vi.spyOn(Intl.DisplayNames, "supportedLocalesOf").mockReturnValue([]);
    expect(languageName("sv")).toBe("Swedish");
    supported.mockRestore();
    // Not "Swedish (Swedish)".
    expect(languageLabel("sv")).toBe("Swedish");
  });

  it("adds the name in the app language when it differs from the language's own", async () => {
    expect(languageLabel("de")).toBe("Deutsch (German)");
    expect(languageLabel("en")).toBe("English");
    await i18n.changeLanguage("es");
    expect(languageLabel("en")).toBe("English (Inglés)");
    expect(languageLabel("es")).toBe("Español");
  });

  it("lists every language of the models once, in the order of their own names", () => {
    expect(modelLanguages([{ languages: ["fi", "hu", "de"] }, { languages: ["el", "de"] }])).toEqual(["de", "hu", "fi", "el"]);
  });
});
