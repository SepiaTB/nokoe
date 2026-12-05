#!/usr/bin/env node
// Builds meeting-notes on a Windows PC and leaves the installer (.exe) ready to
// test (D41). It first checks the requirements and explains how to install
// whatever is missing. See docs/building-windows.md.
//
//   node scripts/build-windows.mjs              check, install dependencies and build
//   node scripts/build-windows.mjs --with-tests  also run the tests first
//   node scripts/build-windows.mjs --check  only check the requirements

import { spawnSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const onlyCheck = args.includes("--check");
const withTests = args.includes("--with-tests");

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

// ── Requirements ──────────────────────────────────────────────────────────────

step("Requirements");
const problems = [];
const ok = (text) => console.log(`  ✓ ${text}`);

if (process.platform !== "win32") {
  problems.push("This script is for Windows. On a Mac, see docs/building-macos.md.");
}

const nodeMajor = Number(process.versions.node.split(".")[0]);
if (nodeMajor >= 22) ok(`Node.js ${process.versions.node}`);
else problems.push(`Node.js ${process.versions.node}: version 22 or later is required (https://nodejs.org).`);

const rustc = run("rustc", ["--version"], { capture: true });
if (rustc.ok) ok(rustc.out);
else problems.push("Rust is missing: install it with rustup (https://rustup.rs) and open a new terminal.");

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
  if (vc.ok && vc.out) ok(`Visual Studio C++ build tools (${vc.out})`);
  else
    problems.push(
      "The Visual Studio C++ build tools are missing: install \"Build Tools for Visual Studio\" with the \"Desktop development with C++\" workload (https://visualstudio.microsoft.com/visual-cpp-build-tools/).",
    );
}

if (problems.length > 0) {
  console.error("\nSomething is missing:");
  for (const p of problems) console.error(`  ✗ ${p}`);
  process.exit(1);
}
if (onlyCheck) {
  console.log("\n✓ Everything needed to build is in place.");
  process.exit(0);
}

// ── Build ─────────────────────────────────────────────────────────────────────

step("UI dependencies (npm ci)");
if (!run("npm", ["ci"]).ok) fail("npm ci failed");

if (withTests) {
  step("UI tests");
  if (!run("npx", ["tsc", "--noEmit"]).ok || !run("npm", ["test"]).ok) fail("the UI tests fail");
  step("Core tests");
  if (!run("cargo", ["test"], { cwd: join(root, "src-tauri") }).ok) fail("the core tests fail");
}

step("Build the installer (the first time takes quite a while)");
if (!run("npm", ["run", "tauri", "build", "--", "--bundles", "nsis"]).ok) fail("the build failed");

const dir = join(root, "src-tauri", "target", "release", "bundle", "nsis");
const installer = existsSync(dir) ? readdirSync(dir).find((f) => f.endsWith("-setup.exe")) : undefined;
if (!installer) fail(`cannot find the installer in ${dir}`);

console.log(`
✓ Installer ready:
  ${join(dir, installer)}

Double-click it to install. Since it is not signed, Windows SmartScreen warns the first
time: "More info" → "Run anyway". Then go through docs/manual-testing.md with the
differences listed in the "Test" section of docs/building-windows.md.`);
