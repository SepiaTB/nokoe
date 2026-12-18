/**
 * The page's visibility in the component tests: jsdom always says "visible". The global
 * `afterEach` in `setup.ts` puts jsdom's own value back after each test.
 */
import { act } from "@testing-library/react";

/** What `document.visibilityState` returns from now on, without telling the page. */
export function fakeVisibility(state: "visible" | "hidden") {
  Object.defineProperty(document, "visibilityState", { configurable: true, get: () => state });
}

/** The window is hidden or shown: the new state, and the `visibilitychange` event the webview sends. */
export function setPageVisibility(state: "visible" | "hidden") {
  fakeVisibility(state);
  act(() => {
    document.dispatchEvent(new Event("visibilitychange"));
  });
}
