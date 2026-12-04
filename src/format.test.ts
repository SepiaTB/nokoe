import { describe, expect, it } from "vitest";
import { formatBytes, formatDuration } from "./format";

describe("formatDuration", () => {
  it("usa mm:ss y añade las horas solo si hacen falta", () => {
    expect(formatDuration(0)).toBe("00:00");
    expect(formatDuration(65_400)).toBe("01:05");
    expect(formatDuration(3_725_000)).toBe("1:02:05");
  });

  it("no muestra tiempos negativos", () => {
    expect(formatDuration(-500)).toBe("00:00");
  });
});

describe("formatBytes", () => {
  it("elige la unidad", () => {
    expect(formatBytes(670_000_000)).toBe("670 MB");
    expect(formatBytes(1_500_000_000)).toBe("1.5 GB");
    expect(formatBytes(512)).toBe("512 B");
  });
});
