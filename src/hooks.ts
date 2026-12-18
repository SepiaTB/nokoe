import { useEffect, useRef, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, EVENTS } from "./api";
import type { RecordingStatus } from "./types";

/** Subscribes to a core event while the component is mounted and `enabled` is true. */
export function useTauriEvent<T>(name: string, handler: (payload: T) => void, enabled = true) {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    if (!enabled) return;
    let unlisten: UnlistenFn | undefined;
    let cancelled = false;
    listen<T>(name, (event) => handlerRef.current(event.payload)).then((fn) => {
      if (cancelled) fn();
      else unlisten = fn;
    });
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [name, enabled]);
}

/** The recording state, kept up to date from the core's events. */
export function useRecordingStatus(): RecordingStatus {
  const [status, setStatus] = useState<RecordingStatus>({ state: "idle", session: null });
  useEffect(() => {
    api.getRecordingStatus().then(setStatus).catch(() => undefined);
  }, []);
  useTauriEvent<RecordingStatus>(EVENTS.recordingState, setStatus);
  return status;
}

/** Returns `Date.now()`, updated every `intervalMs` while `active` is true. */
export function useNow(active: boolean, intervalMs = 1000) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!active) return;
    setNow(Date.now());
    const id = window.setInterval(() => setNow(Date.now()), intervalMs);
    return () => window.clearInterval(id);
  }, [active, intervalMs]);
  return now;
}

/** Whether the page is visible (`document.visibilityState` is not "hidden"), updated on `visibilitychange`. */
export function usePageVisible(): boolean {
  const [visible, setVisible] = useState(() => document.visibilityState !== "hidden");
  useEffect(() => {
    const update = () => setVisible(document.visibilityState !== "hidden");
    document.addEventListener("visibilitychange", update);
    return () => document.removeEventListener("visibilitychange", update);
  }, []);
  return visible;
}
