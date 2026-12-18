import { renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { usePageVisible, useTauriEvent } from "./hooks";
import { core } from "./test/core";
import { fakeVisibility, setPageVisibility } from "./test/visibility";

describe("Hooks", () => {
  it("useTauriEvent listens while mounted when enabled is not given", async () => {
    const handler = vi.fn();
    const { unmount } = renderHook(() => useTauriEvent("test-event", handler));
    await waitFor(() => expect(core.listenerCount("test-event")).toBe(1));

    core.emit("test-event", 1);
    expect(handler).toHaveBeenCalledWith(1);

    unmount();
    expect(core.listenerCount("test-event")).toBe(0);
  });

  it("useTauriEvent listens only while enabled", async () => {
    const handler = vi.fn();
    const { rerender } = renderHook(({ enabled }) => useTauriEvent("test-event", handler, enabled), {
      initialProps: { enabled: false },
    });
    expect(core.listenerCount("test-event")).toBe(0);

    rerender({ enabled: true });
    await waitFor(() => expect(core.listenerCount("test-event")).toBe(1));
    core.emit("test-event", 1);

    rerender({ enabled: false });
    await waitFor(() => expect(core.listenerCount("test-event")).toBe(0));
    core.emit("test-event", 2);

    expect(handler.mock.calls).toEqual([[1]]);
  });

  it("usePageVisible starts from the page's visibility and follows it", () => {
    fakeVisibility("hidden");
    const { result } = renderHook(() => usePageVisible());
    expect(result.current).toBe(false);

    setPageVisibility("visible");
    expect(result.current).toBe(true);

    setPageVisibility("hidden");
    expect(result.current).toBe(false);
  });
});
