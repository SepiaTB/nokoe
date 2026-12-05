#!/usr/bin/env node
// Capturas de la interfaz para el README, en modo claro y oscuro, con el núcleo
// simulado (src/dev/mockCore.ts). Usa Chrome sin ventana por el protocolo de
// DevTools, sin dependencias.
//
//   npm run dev                  (en otra terminal)
//   node scripts/screenshots.mjs    → docs/images/<vista>-<claro|oscuro>.png
//
// Otra ruta de Chrome: CHROME=/ruta/al/binario node scripts/screenshots.mjs

import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const CHROME = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const APP_URL = process.env.APP_URL ?? "http://localhost:1420";
const PORT = 9333;
const OUT = join(dirname(fileURLToPath(import.meta.url)), "..", "docs", "imagenes");
// Tamaño por defecto de la ventana de la app (tauri.conf.json).
const VIEWPORT = { width: 820, height: 640, deviceScaleFactor: 2, mobile: false };

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** JavaScript que pulsa el botón con ese texto. */
const click = (text) =>
  `(() => {
    const el = [...document.querySelectorAll("button")].find((b) => b.textContent.trim().startsWith(${JSON.stringify(text)}));
    if (!el) throw new Error("No hay ningún botón «" + ${JSON.stringify(text)} + "»");
    el.click();
  })()`;

/** Cada captura: pasos (JavaScript o una espera en ms) desde la app recién cargada. */
const SHOTS = {
  grabacion: [click("Empezar a grabar"), 17_500],
  reunion: [click("Reuniones"), 400, `document.querySelector(".meeting-item").click()`, 600],
  ajustes: [click("Ajustes"), 1_800],
};

async function main() {
  mkdirSync(OUT, { recursive: true });
  const profile = mkdtempSync(join(tmpdir(), "capturas-"));
  const chrome = spawn(CHROME, [
    "--headless=new",
    `--remote-debugging-port=${PORT}`,
    `--user-data-dir=${profile}`,
    "--no-first-run",
    "--hide-scrollbars",
    "--lang=es-ES",
    "about:blank",
  ]);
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
    for (const [scheme, suffix] of [
      ["light", "claro"],
      ["dark", "oscuro"],
    ]) {
      await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      for (const [name, steps] of Object.entries(SHOTS)) {
        // Cargar de nuevo reinicia el núcleo simulado.
        const ready = new Promise((resolve) => loaded.push(resolve));
        await send("Page.navigate", { url: APP_URL });
        await ready;
        await sleep(800);
        for (const step of steps) {
          if (typeof step === "number") await sleep(step);
          else await run(step);
        }
        const { data } = await send("Page.captureScreenshot", { format: "png" });
        const file = join(OUT, `${name}-${suffix}.png`);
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

/** Espera a que Chrome abra el puerto y se conecta a la pestaña. */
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
      // Chrome todavía no escucha.
    }
    await sleep(200);
  }
  throw new Error(`Chrome no abrió el puerto ${PORT}. ¿Está en ${CHROME}?`);
}

main().catch((e) => {
  console.error(e.message);
  process.exit(1);
});
