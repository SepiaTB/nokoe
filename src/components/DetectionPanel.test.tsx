import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { EVENTS } from "../api";
import { core } from "../test/core";
import { settings } from "../test/fixtures";
import type { DetectionPanel as Panel } from "../types";
import { DetectionPanel } from "./DetectionPanel";

function setup(panel: Panel) {
  core
    .on("get_detection_panel", panel)
    .on("get_app_info", { systemLanguage: "en" })
    .on("get_settings", { ...settings, appLanguage: "en" })
    .on("detection_action", () => undefined);
  render(<DetectionPanel />);
  return userEvent.setup();
}

const actions = () => core.calls.filter((c) => c.cmd === "detection_action").map((c) => c.args.action);

describe("Meeting detection panel", () => {
  it("offers to record a detected meeting", async () => {
    const user = setup({ kind: "offer", app: "Teams" });
    expect(await screen.findByText("Looks like you're in a Teams meeting")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Record" }));
    expect(actions()).toEqual(["record"]);
  });

  it("Not now dismisses the offer", async () => {
    const user = setup({ kind: "offer", app: "Teams" });
    await user.click(await screen.findByRole("button", { name: "Not now" }));
    expect(actions()).toEqual(["dismiss"]);
  });

  it("counts down when the call ends, and Keep recording cancels the stop", async () => {
    const user = setup({ kind: "ending", app: "Teams", stopAt: Date.now() + 18_200 });
    expect(await screen.findByText("The Teams call has ended")).toBeInTheDocument();
    expect(screen.getByText("The recording stops in 19 seconds")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Keep recording" }));
    expect(actions()).toEqual(["keep"]);
  });

  it("follows the core's events and shows nothing when hidden", async () => {
    setup({ kind: "hidden" });
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();

    core.emit(EVENTS.detectionPanel, { kind: "offer", app: "Zoom" });
    expect(await screen.findByText("Looks like you're in a Zoom meeting")).toBeInTheDocument();

    core.emit(EVENTS.detectionPanel, { kind: "hidden" });
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });
});
