import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import App from "./App";
import { EVENTS } from "./api";
import { core } from "./test/core";
import { meeting, settings } from "./test/fixtures";

function setup() {
  core
    .on("get_app_info", {
      name: "meeting-notes",
      version: "0.3.0",
      toggleShortcut: "Ctrl+⌥+N",
      recordShortcut: "Ctrl+⌥+R",
      meetingsDir: "/tmp/reuniones",
      logsDir: "/tmp/logs",
    })
    .on("get_model_status", { ready: true, totalBytes: 1, missingBytes: 0, dir: "/m" })
    .on("get_engine_status", { state: "ready", engineName: "Parakeet", error: null })
    .on("get_recording_status", { state: "idle", session: null })
    .on("get_settings", settings)
    .on("get_secrets_status", { anthropicApiKey: false, openaiApiKey: false })
    .on("list_meetings", [])
    .on("get_meeting", meeting());
  render(<App />);
}

describe("Menú del icono", () => {
  it("«Ajustes…» abre la pestaña de ajustes", async () => {
    setup();
    await screen.findByRole("button", { name: "Empezar a grabar" });

    core.emit(EVENTS.navigate, { view: "settings", meetingId: null });

    expect(await screen.findByRole("switch", { name: "Generar notas con IA" })).toBeInTheDocument();
  });

  it("una reunión reciente abre su detalle", async () => {
    setup();
    await screen.findByRole("button", { name: "Empezar a grabar" });

    core.emit(EVENTS.navigate, { view: "meeting", meetingId: "2026-12-03_100000" });

    expect(await screen.findByRole("heading", { name: "Reunión del 03/12/2026 10:00" })).toBeInTheDocument();
  });

  it("la barra inferior muestra el modelo y la versión", async () => {
    setup();
    expect(await screen.findByText("v0.3.0")).toBeInTheDocument();
    expect(await screen.findByRole("button", { name: /Parakeet v3/ })).toBeInTheDocument();
  });

  it("la barra lateral lleva a cada sección, también a «Acerca de»", async () => {
    setup();
    core.on("plugin:autostart|is_enabled", false);
    const { default: userEvent } = await import("@testing-library/user-event");
    const user = userEvent.setup();
    const nav = await screen.findByRole("navigation", { name: "Secciones" });

    await user.click(within(nav).getByRole("button", { name: "Acerca de" }));
    expect(await screen.findByText("/tmp/logs")).toBeInTheDocument();
    expect(within(nav).getByRole("button", { name: "Acerca de" })).toHaveAttribute("aria-current", "page");

    await user.click(within(nav).getByRole("button", { name: "Reuniones" }));
    expect(await screen.findByText(/Todavía no hay reuniones/)).toBeInTheDocument();
  });
});
