import { describe, expect, it } from "vitest";
import { bugReportUrl, ideaUrl, MAX_ISSUE_URL_LENGTH, REPO_URL } from "./feedback";

describe("feedback URLs", () => {
  it("fills in the bug form's fields by their ids", () => {
    const url = new URL(
      bugReportUrl({
        version: "0.25.0",
        system: "Mac OS 15.2.0 (aarch64)",
        setup: "Transcription model: parakeet-v3\nAI notes: off",
        logs: "[INFO] Engine ready\n[WARN] Something happened",
      }),
    );
    expect(`${url.origin}${url.pathname}`).toBe(`${REPO_URL}/issues/new`);
    expect(url.searchParams.get("template")).toBe("bug_report.yml");
    expect(url.searchParams.get("version")).toBe("0.25.0");
    expect(url.searchParams.get("system")).toBe("Mac OS 15.2.0 (aarch64)");
    expect(url.searchParams.get("setup")).toBe("Transcription model: parakeet-v3\nAI notes: off");
    expect(url.searchParams.get("logs")).toBe("[INFO] Engine ready\n[WARN] Something happened");
  });

  it("leaves out empty fields", () => {
    const url = new URL(
      bugReportUrl({
        version: "0.25.0",
        system: "  ",
        setup: "",
        logs: "\n  \n",
      }),
    );
    expect(url.searchParams.get("template")).toBe("bug_report.yml");
    expect(url.searchParams.get("version")).toBe("0.25.0");
    expect(url.searchParams.has("system")).toBe(false);
    expect(url.searchParams.has("setup")).toBe(false);
    expect(url.searchParams.has("logs")).toBe(false);
  });

  it("a 500-line log keeps its newest lines and the URL stays under the limit", () => {
    const logs = Array.from({ length: 500 }, (_, i) => `[2026-12-06][10:00:00][nokoe][INFO] line ${i}`).join("\n");
    const raw = bugReportUrl({
      version: "0.25.0",
      system: "Mac OS 15.2.0 (aarch64)",
      setup: "Transcription model: parakeet-v3",
      logs,
    });
    expect(raw.length).toBeLessThanOrEqual(MAX_ISSUE_URL_LENGTH);
    const kept = new URL(raw).searchParams.get("logs") ?? "";
    expect(kept).toContain("line 499");
    expect(kept).not.toContain("line 0\n");
  });

  it("an overlong setup is shortened instead of failing", () => {
    const raw = bugReportUrl({
      version: "0.25.0",
      system: "Mac OS 15.2.0 (aarch64)",
      setup: "a".repeat(10_000),
      logs: "",
    });
    expect(raw.length).toBeLessThanOrEqual(MAX_ISSUE_URL_LENGTH);
    expect(new URL(raw).searchParams.get("setup")?.length).toBeGreaterThan(0);
  });

  it("ideaUrl points to the empty feature request form", () => {
    expect(ideaUrl()).toBe("https://github.com/SepiaTB/nokoe/issues/new?template=feature_request.yml");
  });
});
