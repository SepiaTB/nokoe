import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach, beforeEach, vi } from "vitest";
import i18n from "../i18n";
import { core } from "./core";

// Component tests run in English, whatever the machine's language (D57). The tests
// that switch language go back to English afterwards.
beforeEach(async () => {
  localStorage.clear();
  await i18n.changeLanguage("en");
});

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

vi.mock("@tauri-apps/plugin-opener", async () => {
  const { core } = await import("./core");
  return { openUrl: (url: string) => core.invoke("plugin:opener|open_url", { url }) };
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
