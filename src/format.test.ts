import { describe, expect, it } from "vitest";
import { formatBytes, formatDuration, languageNameIn } from "./format";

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
