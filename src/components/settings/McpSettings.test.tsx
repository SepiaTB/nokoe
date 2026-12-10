import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { core } from "../../test/core";
import { mcpSetup } from "../../test/fixtures";
import type { McpSetup } from "../../types";
import { McpSettings } from "./McpSettings";

const TEMPORARY =
  "Nokoe is running from a temporary place, so this path will stop working. Move Nokoe to Applications, open it from there and come back here.";
const PRIVACY =
  "What your AI reads (titles, notes and transcripts) goes to its provider, with your account and under its terms. What people said in a meeting reaches your AI as plain text: an AI that can also use other tools could be misled by it.";
const CLAUDE_DESKTOP_INFO =
  'In Claude Desktop, open the developer settings (Settings → Developer → Edit Config), paste this into claude_desktop_config.json and restart Claude. If the file already has "mcpServers", add only the "nokoe" entry.';
const TERMINAL = "Run this in a terminal.";
const COMMAND_PROMPT = "Run this in Command Prompt (cmd).";
const APPS = ["Claude Desktop", "Claude Code", "Codex", "Gemini CLI"];

/** Renders the section with what the core says. */
function setup(value: McpSetup = mcpSetup) {
  core.on("get_mcp_setup", value);
  const { unmount } = render(<McpSettings />);
  return { unmount, user: userEvent.setup() };
}

describe("McpSettings (D85)", () => {
  it("shows the four apps, the program and the privacy note", async () => {
    setup();

    const section = await screen.findByRole("region", { name: "Connect your AI" });
    for (const label of [...APPS, "Other apps"]) {
      expect(within(section).getByText(label)).toBeInTheDocument();
    }
    expect(within(section).getByText(mcpSetup.command)).toBeInTheDocument();
    expect(within(section).getByText(PRIVACY)).toBeInTheDocument();
    expect(within(section).queryByText(TEMPORARY)).not.toBeInTheDocument();
  });

  it.each([
    ["Claude Desktop", "claudeDesktop"],
    ["Claude Code", "claudeCode"],
    ["Codex", "codex"],
    ["Gemini CLI", "gemini"],
  ] as const)("copies each app's setup and marks only that button: %s", async (name, key) => {
    const { user } = setup();

    await user.click(await screen.findByRole("button", { name: `Copy for ${name}` }));

    expect(await navigator.clipboard.readText()).toBe(mcpSetup[key]);
    expect(screen.getByRole("button", { name: `Copy for ${name}` })).toHaveTextContent(/^Copied$/);
    for (const other of APPS.filter((app) => app !== name)) {
      expect(screen.getByRole("button", { name: `Copy for ${other}` })).toHaveTextContent(/^Copy$/);
    }
  });

  it("gives the commands for the system's terminal", async () => {
    const { unmount } = setup();
    await screen.findByRole("region", { name: "Connect your AI" });
    expect(screen.getAllByText(TERMINAL)).toHaveLength(3);
    expect(screen.queryByText(COMMAND_PROMPT)).not.toBeInTheDocument();
    expect(screen.getAllByText(CLAUDE_DESKTOP_INFO)).toHaveLength(1);
    unmount();

    setup({ ...mcpSetup, windows: true });
    await screen.findByRole("region", { name: "Connect your AI" });
    expect(screen.getAllByText(COMMAND_PROMPT)).toHaveLength(3);
    expect(screen.queryByText(TERMINAL)).not.toBeInTheDocument();
    expect(screen.getAllByText(CLAUDE_DESKTOP_INFO)).toHaveLength(1);
  });

  it("warns when the app runs from a temporary place", async () => {
    setup({ ...mcpSetup, temporary: true });
    expect(await screen.findByText(TEMPORARY)).toBeInTheDocument();
  });

  it("shows nothing if the core cannot say", async () => {
    core.on("get_mcp_setup", () => {
      throw new Error("No program path");
    });
    render(<McpSettings />);

    await waitFor(() => expect(core.callsTo("get_mcp_setup")).toHaveLength(1));
    expect(screen.queryByRole("region", { name: "Connect your AI" })).not.toBeInTheDocument();
  });
});
