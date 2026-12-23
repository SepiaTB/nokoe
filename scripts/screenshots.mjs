#!/usr/bin/env node
// UI screenshots for the READMEs and the landing page, in light and dark mode and in each README's
// language, with the mock core (src/dev/mockCore.ts). Drives headless Chrome through
// the DevTools protocol, with no dependencies.
//
//   npm run dev                                (in another terminal)
//   node scripts/screenshots.mjs               → English, Spanish and Catalan
//   node scripts/screenshots.mjs --lang en     → docs/images/<view>-<light|dark>.png (README.md)
//   node scripts/screenshots.mjs --lang es     → docs/images/es/<view>-<light|dark>.png (README.es.md)
//   node scripts/screenshots.mjs --lang ca     → docs/images/ca/<view>-<light|dark>.png (README.ca.md)
//
// The browser's language is set to the README's, so the app (whose language follows
// the system's) and the mock core's sample data come out in it.
//
// Another Chrome path: CHROME=/path/to/binary node scripts/screenshots.mjs
// Two runs at once: give one another port, DEVTOOLS_PORT=9444 node scripts/screenshots.mjs,
// or it takes its pictures in the other one's Chrome. APP_URL is the app's address.

import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const CHROME = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const APP_URL = process.env.APP_URL ?? "http://localhost:1420";
const PORT = Number(process.env.DEVTOOLS_PORT ?? 9333);
const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
/** Each README's language: its browser locale and where its screenshots go. */
const LANGUAGES = {
  en: { locale: "en-US", out: join(ROOT, "docs", "images") },
  es: { locale: "es-ES", out: join(ROOT, "docs", "images", "es") },
  ca: { locale: "ca-ES", out: join(ROOT, "docs", "images", "ca") },
};
// Default size of the app window (tauri.conf.json).
const VIEWPORT = { width: 820, height: 640, deviceScaleFactor: 2, mobile: false };

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** JavaScript that clicks the button with that text. */
const click = (text) =>
  `(() => {
    const el = [...document.querySelectorAll("button")].find((b) => b.textContent.trim().startsWith(${JSON.stringify(text)}));
    if (!el) throw new Error('No button "' + ${JSON.stringify(text)} + '"');
    el.click();
  })()`;

/** JavaScript that types `text` into the field `selector` finds, the way React sees typing. */
const type = (selector, text) =>
  `(() => {
    const el = document.querySelector(${JSON.stringify(selector)});
    if (!el) throw new Error('No field "' + ${JSON.stringify(selector)} + '"');
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(el, ${JSON.stringify(text)});
    el.dispatchEvent(new Event("input", { bubbles: true }));
  })()`;

/** JavaScript that waits until `condition` (a JavaScript expression) is true, or stops the
 * script after `ms` with "Timed out waiting for <what>", so a slow step never gives a
 * wrong picture. */
const until = (condition, what, ms = 10_000) =>
  `new Promise((resolve, reject) => {
    const started = Date.now();
    const check = () => {
      if (${condition}) resolve();
      else if (Date.now() - started > ${ms}) reject(new Error(${JSON.stringify(`Timed out waiting for ${what}`)}));
      else setTimeout(check, 100);
    };
    check();
  })`;

/** The video the import shot imports: Big Buck Bunny, the Blender Foundation's open
 * film, whose title the mock core gives to anything imported from a URL. */
const VIDEO_URL = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";

const QUERIES = { setup: "?setup" };

/** Each screenshot: steps (JavaScript or a wait in ms) from a freshly loaded app. The
 * buttons are found by their text, taken from the language's translation file. */
function shots(lang) {
  const t = JSON.parse(readFileSync(join(ROOT, "src", "i18n", "locales", `${lang}.json`), "utf8"));
  return {
    recording: [click(t.recording.start), 17_500],
    meeting: [click(t.nav.transcripts), 400, `document.querySelector(".meeting-item").click()`, 600],
    setup: [800],
    ai: [
      click(t.nav.settings),
      until(`document.querySelector(".connectors .status-chip.ok")`, "the AI list and its check"),
      `document.querySelector(".connectors").scrollIntoView({ block: "start" })`,
      until(
        `document.querySelector(".connector-group-head .block-title")?.textContent === ${JSON.stringify(t.connectors.groupCli)}`,
        "the command-line group at the top of the AI list",
      ),
      300,
    ],
    import: [
      click(t.nav.transcripts),
      until(`document.querySelectorAll(".meeting-item").length === 1`, "the sample transcript alone in the list"),
      click(t.transcripts.importUrl),
      type(".url-import input", VIDEO_URL),
      until(`!document.querySelector(".url-import button[type=submit]").disabled`, "the link in the field"),
      `document.querySelector(".url-import").requestSubmit()`,
      // The import ends by opening the new transcript, where there is no list.
      until(`!document.querySelector(".import-progress") && !document.querySelector(".meeting-list")`, "the import to finish", 20_000),
      click(t.nav.transcripts),
      until(`document.querySelectorAll(".meeting-item").length === 2`, "the imported video in the list"),
      click(t.transcripts.importUrl),
      type(".url-import input", VIDEO_URL),
      300,
    ],
    ask: [
      click(t.nav.transcripts),
      until(`document.querySelectorAll(".meeting-item").length === 1`, "the sample transcript alone in the list"),
      `document.querySelector(".meeting-item").click()`,
      until(`document.querySelector(".subtabs")`, "the transcript's tabs"),
      click(t.detail.tabAsk),
      until(`document.querySelector(".suggestions")`, "the suggested questions"),
      click(t.questions.suggestionPending),
      until(`document.querySelector(".qa") && !document.querySelector(".qa .placeholder")`, "the answer"),
      300,
    ],
  };
}

async function main() {
  const flag = process.argv.indexOf("--lang");
  const langs = flag >= 0 ? [process.argv[flag + 1]] : Object.keys(LANGUAGES);
  for (const lang of langs) {
    if (!LANGUAGES[lang]) throw new Error(`Unknown language "${lang}": ${Object.keys(LANGUAGES).join(", ")}`);
    await capture(lang);
  }
}

async function capture(lang) {
  const { locale, out } = LANGUAGES[lang];
  mkdirSync(out, { recursive: true });
  const profile = mkdtempSync(join(tmpdir(), "screenshots-"));
  // No pipes: Chrome's updater can inherit them and outlive it, and this script would then
  // never exit.
  const chrome = spawn(CHROME, [
    "--headless=new",
    `--remote-debugging-port=${PORT}`,
    `--user-data-dir=${profile}`,
    "--no-first-run",
    "--hide-scrollbars",
    `--lang=${locale}`,
    `--accept-lang=${locale}`,
    "about:blank",
  ], { stdio: "ignore" });
  try {
    const ws = await connect();
    let nextId = 0;
    const pending = new Map();
    const loaded = [];
    ws.onmessage = ({ data }) => {
      const msg = JSON.parse(data);
      if (msg.id && pending.has(msg.id)) {
        const { resolve, reject } = pending.get(msg.id);
        pending.delete(msg.id);
        msg.error ? reject(new Error(msg.error.message)) : resolve(msg.result);
      } else if (msg.method === "Page.loadEventFired") {
        loaded.splice(0).forEach((resolve) => resolve());
      }
    };
    const send = (method, params = {}) =>
      new Promise((resolve, reject) => {
        const id = ++nextId;
        pending.set(id, { resolve, reject });
        ws.send(JSON.stringify({ id, method, params }));
      });
    const run = async (expression) => {
      const { exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true });
      if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    };

    await send("Page.enable");
    await send("Emulation.setDeviceMetricsOverride", VIEWPORT);
    await send("Emulation.setLocaleOverride", { locale });
    for (const scheme of ["light", "dark"]) {
      await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      for (const [name, steps] of Object.entries(shots(lang))) {
        // Reloading resets the mock core.
        const ready = new Promise((resolve) => loaded.push(resolve));
        await send("Page.navigate", { url: APP_URL + (QUERIES[name] ?? "") });
        await ready;
        await sleep(800);
        for (const step of steps) {
          if (typeof step === "number") await sleep(step);
          else await run(step);
        }
        const { data } = await send("Page.captureScreenshot", { format: "png" });
        const file = join(out, `${name}-${scheme}.png`);
        writeFileSync(file, Buffer.from(data, "base64"));
        console.log(file);
      }
    }
    ws.close();
  } finally {
    chrome.kill();
    await sleep(300);
    rmSync(profile, { recursive: true, force: true });
  }
}

/** Waits for Chrome to open the port and connects to the tab. */
async function connect() {
  for (let i = 0; i < 50; i++) {
    try {
      const targets = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
      const page = targets.find((t) => t.type === "page");
      if (page) {
        const ws = new WebSocket(page.webSocketDebuggerUrl);
        await new Promise((resolve, reject) => {
          ws.onopen = resolve;
          ws.onerror = reject;
        });
        return ws;
      }
    } catch {
      // Chrome is not listening yet.
    }
    await sleep(200);
  }
  throw new Error(`Chrome did not open port ${PORT}. Is it at ${CHROME}?`);
}

main().catch((e) => {
  console.error(e.message);
  process.exit(1);
});
