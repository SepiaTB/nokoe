import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach, vi } from "vitest";
import { core } from "./core";

vi.mock("@tauri-apps/api/core", async () => ({ invoke: (await import("./core")).core.invoke }));
vi.mock("@tauri-apps/api/event", async () => ({ listen: (await import("./core")).core.listen }));

// jsdom no implementa el desplazamiento.
Element.prototype.scrollIntoView = () => undefined;

afterEach(() => {
  cleanup();
  core.reset();
});
