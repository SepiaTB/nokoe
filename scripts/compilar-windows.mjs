#!/usr/bin/env node
// Compila meeting-notes en un PC con Windows y deja el instalador (.exe) listo para
// probar (D41). Comprueba antes lo que hace falta y explica cómo instalar lo que
// falte. Ver docs/compilar-en-windows.md.
//
//   node scripts/compilar-windows.mjs              comprobar, instalar dependencias y compilar
//   node scripts/compilar-windows.mjs --con-tests  además, pasar los tests antes
//   node scripts/compilar-windows.mjs --comprobar  solo comprobar los requisitos

import { spawnSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const onlyCheck = args.includes("--comprobar");
const withTests = args.includes("--con-tests");

function run(cmd, cmdArgs, { cwd = root, capture = false } = {}) {
  const result = spawnSync(cmd, cmdArgs, {
    cwd,
    encoding: "utf8",
    shell: process.platform === "win32",
    stdio: capture ? ["ignore", "pipe", "pipe"] : "inherit",
  });
  return { ok: result.status === 0, out: (result.stdout ?? "").trim() };
}

function step(title) {
  console.log(`\n▸ ${title}`);
}

function fail(message) {
  console.error(`\n✗ ${message}`);
  process.exit(1);
}

// ── Requisitos ────────────────────────────────────────────────────────────────

step("Requisitos");
const problems = [];
const ok = (text) => console.log(`  ✓ ${text}`);

if (process.platform !== "win32") {
  problems.push("Este script es para Windows. En el Mac, ver docs/compilar-y-publicar.md.");
}

const nodeMajor = Number(process.versions.node.split(".")[0]);
if (nodeMajor >= 22) ok(`Node.js ${process.versions.node}`);
else problems.push(`Node.js ${process.versions.node}: hace falta la 22 o posterior (https://nodejs.org).`);

const rustc = run("rustc", ["--version"], { capture: true });
if (rustc.ok) ok(rustc.out);
else problems.push("Falta Rust: instálalo con rustup (https://rustup.rs) y abre una terminal nueva.");

if (process.platform === "win32") {
  const vswhere = join(
    process.env["ProgramFiles(x86)"] ?? "C:\\Program Files (x86)",
    "Microsoft Visual Studio\\Installer\\vswhere.exe",
  );
  const vc = existsSync(vswhere)
    ? run(
        `"${vswhere}"`,
        ["-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"],
        { capture: true },
      )
    : { ok: false, out: "" };
  if (vc.ok && vc.out) ok(`Herramientas de C++ de Visual Studio (${vc.out})`);
  else
    problems.push(
      "Faltan las herramientas de C++ de Visual Studio: instala «Build Tools for Visual Studio» con la carga de trabajo «Desarrollo para el escritorio con C++» (https://visualstudio.microsoft.com/es/visual-cpp-build-tools/).",
    );
}

if (problems.length > 0) {
  console.error("\nFalta algo:");
  for (const p of problems) console.error(`  ✗ ${p}`);
  process.exit(1);
}
if (onlyCheck) {
  console.log("\n✓ Está todo lo necesario para compilar.");
  process.exit(0);
}

// ── Compilar ──────────────────────────────────────────────────────────────────

step("Dependencias de la interfaz (npm ci)");
if (!run("npm", ["ci"]).ok) fail("npm ci ha fallado");

if (withTests) {
  step("Tests de la interfaz");
  if (!run("npx", ["tsc", "--noEmit"]).ok || !run("npm", ["test"]).ok) fail("fallan los tests de la interfaz");
  step("Tests del núcleo");
  if (!run("cargo", ["test"], { cwd: join(root, "src-tauri") }).ok) fail("fallan los tests del núcleo");
}

step("Compilar el instalador (la primera vez tarda bastante)");
if (!run("npm", ["run", "tauri", "build", "--", "--bundles", "nsis"]).ok) fail("la compilación ha fallado");

const dir = join(root, "src-tauri", "target", "release", "bundle", "nsis");
const installer = existsSync(dir) ? readdirSync(dir).find((f) => f.endsWith("-setup.exe")) : undefined;
if (!installer) fail(`no encuentro el instalador en ${dir}`);

console.log(`
✓ Instalador listo:
  ${join(dir, installer)}

Instálalo con doble clic. Como no está firmado, Windows SmartScreen avisa la primera
vez: «Más información» → «Ejecutar de todos modos». Después, repasa
docs/pruebas.md y la sección de Windows de docs/compilar-en-windows.md.`);
