import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import i18n from "../../i18n";
import { FeaturesStep } from "./FeaturesStep";

describe("FeaturesStep (D92)", () => {
  it("lists the six features with where to find each one", () => {
    // Not the app's default shortcut, so a hard-coded one fails.
    render(<FeaturesStep platform="macos" quickNoteShortcut="Ctrl+⌥+J" detection />);
    const items = screen.getAllByRole("listitem");
    expect(items.map((item) => item.querySelector("strong")?.textContent)).toEqual([
      "Videos and podcasts",
      "Quick notes",
      "Ask a transcript",
      "Export",
      "AI notes",
      "Meeting detection",
    ]);
    expect(within(items[0]).getByText("Transcripts → Import from URL")).toBeInTheDocument();
    expect(within(items[1]).getByText(/press Ctrl\+⌥\+J from any app/)).toBeInTheDocument();
    expect(within(items[1]).getByText("Notes → Quick note")).toBeInTheDocument();
    expect(within(items[2]).getByText("A transcript → Ask")).toBeInTheDocument();
    expect(
      within(items[3]).getByText("A transcript → Export, Export subtitles · Settings → AI notes → Export to a folder"),
    ).toBeInTheDocument();
    expect(within(items[4]).getByText("A transcript → Generate notes · Settings → AI notes")).toBeInTheDocument();
    expect(within(items[5]).getByText("Settings → Meeting detection")).toBeInTheDocument();
  });

  it("leaves meeting detection out where the system has none", () => {
    render(<FeaturesStep platform="macos" quickNoteShortcut="Ctrl+⌥+K" detection={false} />);
    expect(screen.getAllByRole("listitem")).toHaveLength(5);
    expect(screen.queryByText("Meeting detection")).not.toBeInTheDocument();
  });

  it("leaves videos and podcasts out on Linux, where importing from a URL fails", () => {
    render(<FeaturesStep platform="linux" quickNoteShortcut="Ctrl+⌥+K" detection={false} />);
    const items = screen.getAllByRole("listitem");
    expect(items.map((item) => item.querySelector("strong")?.textContent)).toEqual([
      "Quick notes",
      "Ask a transcript",
      "Export",
      "AI notes",
    ]);
    expect(screen.queryByText(/Import from URL/)).not.toBeInTheDocument();
  });

  // Off until it is turned on in Settings (`meeting_detection` in settings.rs).
  it.each([
    ["en", /Nokoe can offer to record\.$/],
    ["es", /Nokoe puede ofrecerte grabar\.$/],
    ["ca", /Nokoe et pot oferir gravar\.$/],
  ])("says that meeting detection can offer to record, not that it does (%s)", async (language, text) => {
    await i18n.changeLanguage(language);
    render(<FeaturesStep platform="macos" quickNoteShortcut="Ctrl+⌥+K" detection />);
    expect(screen.getByText(text)).toBeInTheDocument();
  });

  it("names the places in the app language", async () => {
    // src/test/setup.ts puts English back before the next test.
    await i18n.changeLanguage("es");
    render(<FeaturesStep platform="macos" quickNoteShortcut="Ctrl+⌥+K" detection />);
    expect(screen.getByText("Transcripciones → Importar desde URL")).toBeInTheDocument();
    expect(screen.getByText("Una transcripción → Preguntar")).toBeInTheDocument();
    expect(screen.getByText("Ajustes → Detección de reuniones")).toBeInTheDocument();
  });
});
