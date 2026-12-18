/**
 * Fake core for the component tests: replaces `invoke` and `listen` from
 * `@tauri-apps/api` (see `setup.ts`). Each test declares the commands it needs with
 * `core.on(...)` and fires events with `core.emit(...)`.
 */
import { act } from "@testing-library/react";

type Handler = (args: Record<string, unknown>) => unknown;
type Listener = (event: { event: string; id: number; payload: unknown }) => void;

class FakeCore {
  private handlers = new Map<string, Handler>();
  private listeners = new Map<string, Set<Listener>>();
  /** Commands called, in order, with their arguments. */
  calls: { cmd: string; args: Record<string, unknown> }[] = [];

  invoke = async (cmd: string, args: Record<string, unknown> = {}) => {
    this.calls.push({ cmd, args });
    const handler = this.handlers.get(cmd);
    if (!handler) throw new Error(`Command not mocked in the test: ${cmd}`);
    return handler(args);
  };

  listen = async (event: string, listener: Listener) => {
    const set = this.listeners.get(event) ?? new Set();
    set.add(listener);
    this.listeners.set(event, set);
    return () => set.delete(listener);
  };

  /** A command's response: a function of its arguments or a fixed value. */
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

  /** How many listeners an event has now: one that stopped listening is gone. */
  listenerCount(event: string) {
    return this.listeners.get(event)?.size ?? 0;
  }

  reset() {
    this.handlers.clear();
    this.listeners.clear();
    this.calls = [];
  }
}

export const core = new FakeCore();
