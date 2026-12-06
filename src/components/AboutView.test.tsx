import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { core } from "../test/core";
import type { AppInfo, FeedbackInfo } from "../types";
import { AboutView } from "./AboutView";

const APP_INFO: AppInfo = {
  name: "Nokoe",
  version: "0.25.0",
  toggleShortcut: "Ctrl+⌥+N",
  recordShortcut: "Ctrl+⌥+R",
  quickNoteShortcut: "Ctrl+⌥+K",
  meetingsDir: "/Users/someone/Library/Application Support/app.nokoe/meetings",
  logsDir: "/Users/someone/Library/Logs/app.nokoe",
  systemLanguage: "en",
  platform: "macos",
};

const FEEDBACK: FeedbackInfo = {
  system: "Mac OS 15.2.0 (aarch64)",
  setup: "Transcription model: parakeet-v3\nAI notes: off",
  log: "[2026-12-06][10:00:00][nokoe][INFO] Engine ready",
};

function setup(feedback: FeedbackInfo = FEEDBACK) {
  core.on("get_feedback_info", feedback).on("plugin:opener|open_url", null);
  render(<AboutView info={APP_INFO} />);
  return { user: userEvent.setup() };
}

describe("About view feedback", () => {
  it("Suggest an idea opens the idea form", async () => {
    const { user } = setup();
    await user.click(screen.getByRole("button", { name: "Suggest an idea" }));

    expect(core.callsTo("plugin:opener|open_url")).toEqual([
      { url: "https://github.com/SepiaTB/nokoe/issues/new?template=feature_request.yml" },
    ]);
    expect(core.callsTo("get_feedback_info")).toEqual([]);
  });

  it("Report a problem shows what will be filled in before opening anything", async () => {
    const { user } = setup();
    expect(core.callsTo("get_feedback_info")).toEqual([]);
    expect(core.callsTo("plugin:opener|open_url")).toEqual([]);

    await user.click(screen.getByRole("button", { name: "Report a problem…" }));

    expect(core.callsTo("get_feedback_info")).toHaveLength(1);
    expect(await screen.findByLabelText("System")).toHaveValue(FEEDBACK.system);
    expect(screen.getByLabelText("App version")).toHaveValue("0.25.0");
    expect(screen.getByLabelText("Setup")).toHaveValue(FEEDBACK.setup);
    expect(screen.getByLabelText("Last lines of the log")).toHaveValue(FEEDBACK.log);
    expect(core.callsTo("plugin:opener|open_url")).toEqual([]);

    await user.click(screen.getByRole("button", { name: "Open on GitHub" }));

    const opened = core.callsTo("plugin:opener|open_url") as { url: string }[];
    expect(opened).toHaveLength(1);
    const params = new URL(opened[0].url).searchParams;
    expect(params.get("template")).toBe("bug_report.yml");
    expect(params.get("version")).toBe("0.25.0");
    expect(params.get("system")).toBe(FEEDBACK.system);
    expect(params.get("setup")).toBe(FEEDBACK.setup);
    expect(params.get("logs")).toBe(FEEDBACK.log);
    await waitFor(() => expect(screen.queryByRole("group", { name: "Report a problem" })).not.toBeInTheDocument());
  });

  it("the user can edit the fields and leave the log out", async () => {
    const { user } = setup();
    await user.click(screen.getByRole("button", { name: "Report a problem…" }));

    const system = await screen.findByLabelText("System");
    await user.clear(system);
    await user.type(system, "Windows 11");
    await user.click(screen.getByRole("checkbox", { name: "Include the log" }));
    expect(screen.getByLabelText("Last lines of the log")).toBeDisabled();

    await user.click(screen.getByRole("button", { name: "Open on GitHub" }));

    const [{ url }] = core.callsTo("plugin:opener|open_url") as { url: string }[];
    const params = new URL(url).searchParams;
    expect(params.get("system")).toBe("Windows 11");
    expect(params.has("logs")).toBe(false);
  });

  it("Cancel closes the panel without opening anything", async () => {
    const { user } = setup();
    await user.click(screen.getByRole("button", { name: "Report a problem…" }));
    await screen.findByLabelText("System");

    await user.click(screen.getByRole("button", { name: "Cancel" }));

    expect(screen.queryByRole("group", { name: "Report a problem" })).not.toBeInTheDocument();
    expect(core.callsTo("plugin:opener|open_url")).toEqual([]);
  });

  it("takes the version when the app info arrives after the panel opened", async () => {
    core.on("get_feedback_info", FEEDBACK);
    const { rerender } = render(<AboutView info={null} />);
    const user = userEvent.setup();
    await user.click(screen.getByRole("button", { name: "Report a problem…" }));
    expect(await screen.findByLabelText("System")).toHaveValue(FEEDBACK.system);
    expect(screen.getByLabelText("App version")).toHaveValue("");

    rerender(<AboutView info={APP_INFO} />);
    await waitFor(() => expect(screen.getByLabelText("App version")).toHaveValue("0.25.0"));
  });

  it("with an empty log there is no log field", async () => {
    const { user } = setup({ ...FEEDBACK, log: "" });
    await user.click(screen.getByRole("button", { name: "Report a problem…" }));
    await screen.findByLabelText("System");

    expect(screen.queryByLabelText("Last lines of the log")).not.toBeInTheDocument();
    expect(screen.queryByRole("checkbox", { name: "Include the log" })).not.toBeInTheDocument();
  });
});
