import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { EVENTS } from "../api";
import { core } from "../test/core";
import { MeetingsView } from "./MeetingsView";

function setup() {
  core.on("list_meetings", []).on("import_extensions", ["m4a", "mp3", "wav"]);
  const onOpen = vi.fn();
  render(<MeetingsView onOpen={onOpen} />);
  return { onOpen, user: userEvent.setup() };
}

describe("Importar audio", () => {
  it("elige un fichero, enseña el progreso y abre la reunión nueva", async () => {
    const { user, onOpen } = setup();
    let finish: (id: string) => void = () => undefined;
    core
      .on("plugin:dialog|open", "/Users/ana/Descargas/Nota de voz.m4a")
      .on("import_audio", () => new Promise<string>((resolve) => (finish = resolve)));

    await user.click(await screen.findByRole("button", { name: /Importar audio/ }));

    expect(core.callsTo("plugin:dialog|open")[0]).toMatchObject({
      options: { multiple: false, filters: [{ name: "Audio", extensions: ["m4a", "mp3", "wav"] }] },
    });
    expect(core.callsTo("import_audio")).toEqual([{ path: "/Users/ana/Descargas/Nota de voz.m4a" }]);
    expect(await screen.findByText(/Importando «Nota de voz\.m4a»… leyendo el audio/)).toBeInTheDocument();

    core.emit(EVENTS.importProgress, {
      file: "Nota de voz.m4a",
      stage: "transcribing",
      progress: 0.42,
      meetingId: "2026-12-04_120000",
      error: null,
    });
    expect(screen.getByText(/transcribiendo 42 %/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Importar audio/ })).toBeDisabled();

    finish("2026-12-04_120000");
    await waitFor(() => expect(onOpen).toHaveBeenCalledWith("2026-12-04_120000"));
  });

  it("si el fichero no se puede leer, lo dice", async () => {
    const { user, onOpen } = setup();
    core
      .on("plugin:dialog|open", "/tmp/roto.m4a")
      .on("import_audio", () => Promise.reject("Formato de audio no reconocido: …"));

    await user.click(await screen.findByRole("button", { name: /Importar audio/ }));

    expect(await screen.findByText(/Formato de audio no reconocido/)).toBeInTheDocument();
    expect(onOpen).not.toHaveBeenCalled();
    expect(screen.getByRole("button", { name: /Importar audio/ })).toBeEnabled();
  });

  it("si se cierra el diálogo sin elegir, no importa nada", async () => {
    const { user } = setup();
    core.on("plugin:dialog|open", null).on("import_audio", "x");

    await user.click(await screen.findByRole("button", { name: /Importar audio/ }));

    await waitFor(() => expect(core.callsTo("plugin:dialog|open")).toHaveLength(1));
    expect(core.callsTo("import_audio")).toHaveLength(0);
  });
});
