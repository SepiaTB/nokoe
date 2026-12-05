import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { core } from "../../test/core";
import { settings as defaults, templates } from "../../test/fixtures";
import type { ProviderCheck, Settings } from "../../types";
import { SettingsView } from "./SettingsView";

const CLAUDE_OK: ProviderCheck = { status: "ok", message: "Claude Code 2.1 instalado.", models: [] };

/** Monta la vista con un núcleo que guarda en memoria. Devuelve lo último guardado. */
function setup(
  overrides: Partial<Settings> = {},
  check: ProviderCheck | ((s: Settings) => ProviderCheck) = CLAUDE_OK,
) {
  let saved: Settings = { ...defaults, ...overrides };
  core
    .on("get_settings", () => saved)
    .on("get_secrets_status", { anthropicApiKey: false, openaiApiKey: false })
    .on("list_templates", templates)
    .on("plugin:autostart|is_enabled", false)
    .on("save_settings", ({ settings }) => (saved = settings as Settings))
    .on("check_notes_provider", ({ settings }) =>
      typeof check === "function" ? check(settings as Settings) : check,
    );
  const view = render(<SettingsView />);
  return { ...view, saved: () => saved, user: userEvent.setup() };
}

// La comprobación espera 600 ms desde el último cambio.
const AFTER_CHECK = { timeout: 2_000 };

describe("Ajustes de notas", () => {
  it("con las notas apagadas no enseña proveedores; al activarlas aparecen y se guardan solas", async () => {
    const { user, saved } = setup();
    const toggle = await screen.findByRole("switch", { name: "Generar notas con IA" });
    expect(screen.queryByRole("radiogroup")).not.toBeInTheDocument();

    await user.click(toggle);

    expect(screen.getByRole("radio", { name: /Claude Code/ })).toHaveAttribute("aria-checked", "true");
    await waitFor(() => expect(saved().notesEnabled).toBe(true));
    expect(await screen.findByText("Guardado")).toBeInTheDocument();
    expect(await screen.findByText("Claude Code 2.1 instalado.", {}, AFTER_CHECK)).toBeInTheDocument();
  });

  it("«Otro servicio» propone Gemini y avisa si falta la API key", async () => {
    const { user } = setup({ notesEnabled: true }, (s) =>
      s.notesProvider === "openai-compatible"
        ? { status: "error", message: "Falta la API key del servicio.", models: [] }
        : CLAUDE_OK,
    );

    await user.click(await screen.findByRole("radio", { name: /Otro servicio/ }));

    expect(screen.getByRole("textbox", { name: "URL del servidor" })).toHaveValue(
      "https://generativelanguage.googleapis.com/v1beta/openai",
    );
    expect(screen.getByRole("button", { name: "Gemini" })).toHaveAttribute("aria-pressed", "true");
    expect(await screen.findByText("Falta la API key del servicio.", {}, AFTER_CHECK)).toBeInTheDocument();
  });

  it("ofrece los modelos que devuelve la comprobación y guarda el elegido", async () => {
    const { user, saved } = setup(
      { notesEnabled: true, notesProvider: "local" },
      { status: "warning", message: "Conectado. Elige un modelo.", models: ["llama3.1:8b", "qwen3:14b"] },
    );

    const model = await screen.findByRole("combobox", { name: "Modelo" }, AFTER_CHECK);
    await user.selectOptions(model, "qwen3:14b");

    await waitFor(() => expect(saved().localModel).toBe("qwen3:14b"));
  });

  it("cambiar de servidor local vacía el modelo, que es de otro servidor", async () => {
    const { user, saved } = setup({ notesEnabled: true, notesProvider: "local", localModel: "llama3.1:8b" });

    await user.click(await screen.findByRole("button", { name: "LM Studio" }));

    await waitFor(() => expect(saved().localBaseUrl).toBe("http://localhost:1234/v1"));
    expect(saved().localModel).toBe("");
  });

  it("el vocabulario se edita como etiquetas", async () => {
    const { user, saved } = setup({ notesEnabled: true, vocabulary: "Parakeet" });
    const input = await screen.findByLabelText("Vocabulario");

    await user.type(input, "Tauri{Enter}Ana López,");
    await waitFor(() => expect(saved().vocabulary).toBe("Parakeet, Tauri, Ana López"));

    await user.click(screen.getByRole("button", { name: "Quitar «Parakeet»" }));
    await waitFor(() => expect(saved().vocabulary).toBe("Tauri, Ana López"));
  });

  it("guarda la plantilla por defecto", async () => {
    const { user, saved } = setup({ notesEnabled: true });

    await user.selectOptions(await screen.findByRole("combobox", { name: /Plantilla por defecto/ }), "daily");

    await waitFor(() => expect(saved().defaultTemplate).toBe("daily"));
  });

  it("crea una plantilla propia a partir de una de serie, la edita y la borra", async () => {
    const { user, saved } = setup({ notesEnabled: true });

    await user.selectOptions(await screen.findByRole("combobox", { name: "Plantilla de partida" }), "daily");
    await user.click(screen.getByRole("button", { name: "Crear" }));
    expect(screen.getByLabelText("Estructura de la plantilla")).toHaveValue("# <Daily>\n\n## Por persona");
    const name = screen.getByLabelText("Nombre de la plantilla");
    await user.clear(name);
    await user.type(name, "Retro");
    await user.click(screen.getByRole("button", { name: "Guardar plantilla" }));

    await waitFor(() => expect(saved().customTemplates).toHaveLength(1));
    const [retro] = saved().customTemplates;
    expect(retro).toMatchObject({ name: "Retro", description: "Por persona", structure: "# <Daily>\n\n## Por persona" });
    expect(retro.id).toMatch(/^propia-/);
    // Ya se puede elegir como plantilla por defecto.
    await user.selectOptions(screen.getByRole("combobox", { name: /Plantilla por defecto/ }), retro.id);
    await waitFor(() => expect(saved().defaultTemplate).toBe(retro.id));

    // Al borrarla, la plantilla por defecto vuelve a «Automática».
    await user.click(screen.getByRole("button", { name: "Borrar «Retro»" }));
    await waitFor(() => expect(saved().customTemplates).toEqual([]));
    expect(saved().defaultTemplate).toBe("automatica");
  });

  it("no deja guardar una plantilla propia sin nombre", async () => {
    const { user } = setup({ notesEnabled: true });

    await user.click(await screen.findByRole("button", { name: "Crear" }));
    await user.clear(screen.getByLabelText("Nombre de la plantilla"));

    expect(screen.getByRole("button", { name: "Guardar plantilla" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "Cancelar" }));
    expect(screen.queryByLabelText("Nombre de la plantilla")).not.toBeInTheDocument();
  });

  it("elige y quita la carpeta a la que se exportan las reuniones", async () => {
    const { user, saved } = setup({ notesEnabled: true });
    core.on("plugin:dialog|open", "/Users/ana/Obsidian/Reuniones");

    await user.click(await screen.findByRole("button", { name: "Elegir carpeta…" }));
    expect(core.callsTo("plugin:dialog|open")[0]).toMatchObject({ options: { directory: true } });
    await waitFor(() => expect(saved().exportFolder).toBe("/Users/ana/Obsidian/Reuniones"));
    expect(screen.getByText("/Users/ana/Obsidian/Reuniones")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Quitar" }));
    await waitFor(() => expect(saved().exportFolder).toBe(""));
    expect(screen.getByText("Sin carpeta: solo se exporta a mano")).toBeInTheDocument();
  });

  it("«Abrir al iniciar sesión» activa y desactiva el inicio automático", async () => {
    const { user } = setup();
    let enabled = false;
    core
      .on("plugin:autostart|is_enabled", () => enabled)
      .on("plugin:autostart|enable", () => {
        enabled = true;
      })
      .on("plugin:autostart|disable", () => {
        enabled = false;
      });

    const toggle = await screen.findByRole("switch", { name: "Abrir al iniciar sesión" });
    await user.click(toggle);
    await waitFor(() => expect(toggle).toHaveAttribute("aria-checked", "true"));
    expect(core.callsTo("plugin:autostart|enable")).toHaveLength(1);
    await user.click(toggle);
    await waitFor(() => expect(toggle).toHaveAttribute("aria-checked", "false"));
  });

  it("guarda tu nombre para las notas", async () => {
    const { user, saved } = setup({ notesEnabled: true });

    await user.type(await screen.findByRole("textbox", { name: /Tu nombre/ }), "Laura");

    await waitFor(() => expect(saved().userName).toBe("Laura"));
  });

  it("las sugerencias se añaden a las instrucciones y desaparecen de la lista", async () => {
    const { user, saved } = setup({ notesEnabled: true, notesInstructions: "Sé conciso." });

    await user.click(await screen.findByRole("button", { name: /Destaca los riesgos/ }));

    await waitFor(() =>
      expect(saved().notesInstructions).toBe("Sé conciso.\nDestaca los riesgos y los bloqueos."),
    );
    expect(screen.queryByRole("button", { name: /Destaca los riesgos/ })).not.toBeInTheDocument();
  });

  it("ofrece descargar los modelos de voces si faltan y guarda el interruptor", async () => {
    const { user, saved } = setup();
    core.on("get_model_status", { ready: true, diarizationReady: false, totalBytes: 1, missingBytes: 35_276_520, dir: "/m" });
    core.on("download_models", null);

    const download = await screen.findByRole("button", { name: "Descargar los modelos de voces" });
    expect(screen.getByText(/35 MB/)).toBeInTheDocument();
    await user.click(download);
    expect(core.callsTo("download_models")).toHaveLength(1);

    await user.click(screen.getByRole("switch", { name: "Separar las voces de «Otros»" }));
    await waitFor(() => expect(saved().diarizationEnabled).toBe(false));
  });

  it("muestra el espacio y libera el audio antiguo tras confirmar", async () => {
    core.on("get_storage", {
      meetings: 4,
      totalBytes: 160_000_000,
      audioBytes: 159_000_000,
      oldAudioBytes: 47_000_000,
      oldAudioMeetings: 1,
      modelsBytes: 707_000_000,
    });
    core
      .on("delete_old_audio", 47_000_000)
      .on("get_settings", defaults)
      .on("get_secrets_status", { anthropicApiKey: false, openaiApiKey: false });
    core.on("plugin:autostart|is_enabled", false);
    const view = render(<SettingsView />);
    const user = userEvent.setup();

    expect(await view.findByText(/4 reuniones: 160 MB/)).toBeInTheDocument();
    await user.click(view.getByRole("button", { name: "Borrar el audio de 1 reunión" }));
    expect(core.callsTo("delete_old_audio")).toHaveLength(0);
    await user.click(view.getByRole("button", { name: /Sí, borrar el audio/ }));
    expect(core.callsTo("delete_old_audio")).toEqual([{ days: 30 }]);
    expect(await view.findByText(/Liberados 47 MB/)).toBeInTheDocument();
  });

  it("guarda lo pendiente al salir de la pestaña", async () => {
    const { user, unmount } = setup();
    await user.click(await screen.findByRole("switch", { name: "Generar notas con IA" }));

    unmount();

    expect(core.callsTo("save_settings")).toEqual([{ settings: { ...defaults, notesEnabled: true } }]);
  });

  it("enseña el error si el núcleo rechaza los ajustes", async () => {
    const { user } = setup();
    core.on("save_settings", () => {
      throw "El intervalo de notas en vivo debe estar entre 1 y 60 minutos";
    });

    await user.click(await screen.findByRole("switch", { name: "Generar notas con IA" }));

    expect(await screen.findByText(/No se pudo guardar: El intervalo/)).toBeInTheDocument();
  });
});
