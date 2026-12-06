#!/usr/bin/env node
// Builds Nokoe on a Windows PC and leaves the installer (.exe) ready to
// test (D41). It first checks the requirements and explains how to install
// whatever is missing. See docs/building-windows.md.
//
//   node scripts/build-windows.mjs              check, install dependencies and build
//   node scripts/build-windows.mjs --with-tests  also run the tests first
//   node scripts/build-windows.mjs --check  only check the requirements

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const onlyCheck = args.includes("--check");
const withTests = args.includes("--with-tests");

function run(cmd, cmdArgs, { cwd = root, capture = false, env = process.env } = {}) {
  const result = spawnSync(cmd, cmdArgs, {
    cwd,
    env,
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

// Whisper (D40) is built from source: whisper.cpp needs CMake, and its Rust bindings need
// libclang, which comes with LLVM.
let libclangDir = "";
if (process.platform === "win32") {
  const cmake = run("cmake", ["--version"], { capture: true });
  if (cmake.ok) ok(cmake.out.split("\n")[0]);
  else problems.push('CMake is missing (it builds whisper.cpp): run "winget install Kitware.CMake" and open a new terminal.');

  libclangDir =
    [process.env.LIBCLANG_PATH, join(process.env.ProgramFiles ?? "C:\\Program Files", "LLVM", "bin")].find(
      (dir) => dir && existsSync(join(dir, "libclang.dll")),
    ) ?? "";
  if (libclangDir) ok(`LLVM (libclang in ${libclangDir})`);
  else
    problems.push(
      'LLVM is missing (the Whisper bindings need its libclang): run "winget install LLVM.LLVM" and open a new terminal. If it is installed elsewhere, set LIBCLANG_PATH to its bin folder.',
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

// ONNX Runtime's build script (ort-sys) copies DirectML.dll three folders above its
// OUT_DIR, and into examples/ and deps/ there. Without Windows Developer Mode it copies
// instead of linking, and the copy fails if a folder does not exist yet, as in a fresh
// clone. That folder is target/<profile>/build/ with cargo's newer build-dir layout
// (build/<crate>/<hash>/out) and target/<profile>/ with the older one: both are created.
for (const profile of ["debug", "release"]) {
  for (const base of [[profile], [profile, "build"]]) {
    for (const sub of ["examples", "deps"]) {
      mkdirSync(join(root, "src-tauri", "target", ...base, sub), { recursive: true });
    }
  }
}

step("UI dependencies (npm ci)");
if (!run("npm", ["ci"]).ok) fail("npm ci failed");

if (withTests) {
  step("UI tests");
  if (!run("npx", ["tsc", "--noEmit"]).ok || !run("npm", ["test"]).ok) fail("the UI tests fail");
  step("Core tests");
  // The core tests build the Whisper bindings too, so they need libclang as well.
  const testEnv = { ...process.env, ...(libclangDir ? { LIBCLANG_PATH: libclangDir } : {}) };
  if (!run("cargo", ["test"], { cwd: join(root, "src-tauri"), env: testEnv }).ok) fail("the core tests fail");
}

// whisper.cpp is built by CMake with the Visual Studio generator. There `cmake-rs` (which
// the whisper-rs-sys crate uses) replaces CMAKE_*_FLAGS_RELEASE and drops /O2, so
// whisper.cpp would be built with no optimization and run about ten times slower. Defining
// the variables here keeps the flag. They are written with "-" so no shell changes them.
const whisperEnv = {
  CMAKE_C_FLAGS_RELEASE: "-O2 -Ob2 -DNDEBUG -nologo -MD -Brepro -W0",
  CMAKE_CXX_FLAGS_RELEASE: "-O2 -Ob2 -DNDEBUG -utf-8 -nologo -MD -Brepro -W0",
};

// Cargo does not notice that those variables changed, so a whisper.cpp built without them
// would stay in `target/`. A stamp records the flags it was built with; when they differ,
// its cached build is removed.
const stamp = join(root, "src-tauri", "target", ".whisper-flags");
const flags = JSON.stringify(whisperEnv);
if (!existsSync(stamp) || readFileSync(stamp, "utf8") !== flags) {
  step("Whisper: removing the cached whisper.cpp build so it is built with the compiler flags");
  if (!run("cargo", ["clean", "--release", "-p", "whisper-rs-sys"], { cwd: join(root, "src-tauri") }).ok)
    fail("cargo clean failed");
}

step("Build the installer (the first time takes quite a while)");
const buildEnv = { ...process.env, ...whisperEnv, ...(libclangDir ? { LIBCLANG_PATH: libclangDir } : {}) };
if (!run("npm", ["run", "tauri", "build", "--", "--bundles", "nsis"], { env: buildEnv }).ok) fail("the build failed");
// Only now is it known that whisper.cpp was built with these flags.
mkdirSync(dirname(stamp), { recursive: true });
writeFileSync(stamp, flags);

const dir = join(root, "src-tauri", "target", "release", "bundle", "nsis");
// The folder keeps the installers of earlier versions, so look for the exact one this
// build produces: `<productName>_<version>_x64-setup.exe`, from tauri.conf.json.
const { productName, version } = JSON.parse(readFileSync(join(root, "src-tauri", "tauri.conf.json"), "utf8"));
const installer = `${productName}_${version}_x64-setup.exe`;
if (!existsSync(join(dir, installer))) fail(`cannot find ${installer} in ${dir}`);

console.log(`
✓ Installer ready:
  ${join(dir, installer)}

Double-click it to install. Since it is not signed, Windows SmartScreen warns the first
time: "More info" → "Run anyway". Then go through docs/manual-testing.md with the
differences listed in the "Test" section of docs/building-windows.md.`);
