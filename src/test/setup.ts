import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach, vi } from "vitest";
import { core } from "./core";

vi.mock("@tauri-apps/api/core", async () => ({ invoke: (await import("./core")).core.invoke }));
vi.mock("@tauri-apps/api/event", async () => ({ listen: (await import("./core")).core.listen }));
// Plugins call their own `invoke` from node_modules, so they are mocked separately.
vi.mock("@tauri-apps/plugin-dialog", async () => {
  const { core } = await import("./core");
  return {
    save: (options: unknown) => core.invoke("plugin:dialog|save", { options }),
    open: (options: unknown) => core.invoke("plugin:dialog|open", { options }),
  };
});

vi.mock("@tauri-apps/plugin-autostart", async () => {
  const { core } = await import("./core");
  return {
    isEnabled: () => core.invoke("plugin:autostart|is_enabled"),
    enable: () => core.invoke("plugin:autostart|enable"),
    disable: () => core.invoke("plugin:autostart|disable"),
  };
});

afterEach(() => {
  cleanup();
  core.reset();
});
