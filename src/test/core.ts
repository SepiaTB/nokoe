/**
 * Núcleo falso para los tests de componentes: sustituye a `invoke` y `listen` de
 * `@tauri-apps/api` (ver `setup.ts`). Cada test declara los commands que necesita con
 * `core.on(...)` y lanza eventos con `core.emit(...)`.
 */
import { act } from "@testing-library/react";

type Handler = (args: Record<string, unknown>) => unknown;
type Listener = (event: { event: string; id: number; payload: unknown }) => void;

class FakeCore {
  private handlers = new Map<string, Handler>();
  private listeners = new Map<string, Set<Listener>>();
  /** Commands llamados, en orden, con sus argumentos. */
  calls: { cmd: string; args: Record<string, unknown> }[] = [];

  invoke = async (cmd: string, args: Record<string, unknown> = {}) => {
    this.calls.push({ cmd, args });
    const handler = this.handlers.get(cmd);
    if (!handler) throw new Error(`Command sin simular en el test: ${cmd}`);
    return handler(args);
  };

  listen = async (event: string, listener: Listener) => {
    const set = this.listeners.get(event) ?? new Set();
    set.add(listener);
    this.listeners.set(event, set);
    return () => set.delete(listener);
  };

  /** Respuesta de un command: una función de sus argumentos o un valor fijo. */
  on(cmd: string, handler: Handler): this;
  on(cmd: string, value: unknown): this;
  on(cmd: string, response: unknown) {
    this.handlers.set(cmd, typeof response === "function" ? (response as Handler) : () => response);
    return this;
  }

  emit(event: string, payload: unknown) {
    act(() => {
      this.listeners.get(event)?.forEach((l) => l({ event, id: 0, payload }));
    });
  }

  callsTo(cmd: string) {
    return this.calls.filter((c) => c.cmd === cmd).map((c) => c.args);
  }

  reset() {
    this.handlers.clear();
    this.listeners.clear();
    this.calls = [];
  }
}

export const core = new FakeCore();
