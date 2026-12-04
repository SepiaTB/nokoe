#!/usr/bin/env node
// Versión de la app. Vive en cinco ficheros que tienen que coincidir:
// package.json, package-lock.json, src-tauri/Cargo.toml, src-tauri/Cargo.lock y
// src-tauri/tauri.conf.json. También se actualiza el badge de los dos README.
// Ver docs/compilar-y-publicar.md.
//
//   node scripts/version.mjs              muestra la versión de cada fichero
//   node scripts/version.mjs set 0.2.0    la cambia en todos
//   node scripts/version.mjs check 0.2.0  falla si algún fichero no la tiene o si falta
//                                         su sección en CHANGELOG.md (lo usa el release)
//   node scripts/version.mjs notes 0.2.0  imprime la sección de CHANGELOG.md

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const SEMVER = /^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/;

const read = (file) => readFileSync(join(root, file), "utf8");
const write = (file, text) => writeFileSync(join(root, file), text);

/** Cada fichero: cómo leer su versión y cómo cambiarla. */
const FILES = [
  {
    file: "package.json",
    get: (t) => JSON.parse(t).version,
    set: (t, v) => t.replace(/("version":\s*")[^"]+(")/, `$1${v}$2`),
  },
  {
    file: "package-lock.json",
    get: (t) => {
      const lock = JSON.parse(t);
      return lock.version === lock.packages[""].version ? lock.version : "(no coinciden)";
    },
    // Las dos primeras apariciones: la raíz y packages[""].
    set: (t, v) => {
      let n = 0;
      return t.replace(/("version":\s*")[^"]+(")/g, (m, a, b) => (n++ < 2 ? `${a}${v}${b}` : m));
    },
  },
  {
    file: "src-tauri/Cargo.toml",
    get: (t) => t.match(/^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m)?.[1],
    set: (t, v) => t.replace(/(^\[package\][^[]*?^version\s*=\s*")[^"]+(")/m, `$1${v}$2`),
  },
  {
    file: "src-tauri/Cargo.lock",
    get: (t) => t.match(/^name = "meeting-notes"\nversion = "([^"]+)"/m)?.[1],
    set: (t, v) => t.replace(/(^name = "meeting-notes"\nversion = ")[^"]+(")/m, `$1${v}$2`),
  },
  {
    file: "src-tauri/tauri.conf.json",
    get: (t) => JSON.parse(t).version,
    set: (t, v) => t.replace(/("version":\s*")[^"]+(")/, `$1${v}$2`),
  },
  {
    file: "README.md",
    get: (t) => t.match(/badge\/versi%C3%B3n-([^%]+)%20/)?.[1],
    set: (t, v) =>
      t
        .replace(/(badge\/versi%C3%B3n-)[^%]+(%20)/, `$1${v}$2`)
        .replace(/(alt="Versión )[^,]+(,)/, `$1${v}$2`),
  },
  {
    file: "README.en.md",
    get: (t) => t.match(/badge\/version-([^%]+)%20/)?.[1],
    set: (t, v) =>
      t.replace(/(badge\/version-)[^%]+(%20)/, `$1${v}$2`).replace(/(alt="Version )[^,]+(,)/, `$1${v}$2`),
  },
];

/** Sección `## [X.Y.Z]` de CHANGELOG.md, sin el encabezado. */
function changelogNotes(version) {
  const text = read("CHANGELOG.md");
  const start = text.search(new RegExp(`^## \\[${version.replace(/\./g, "\\.")}\\]`, "m"));
  if (start < 0) return null;
  const body = text.slice(start).split("\n").slice(1).join("\n");
  const end = body.search(/^## \[/m);
  return (end < 0 ? body : body.slice(0, end)).trim();
}

function fail(message) {
  console.error(`Error: ${message}`);
  process.exit(1);
}

function requireVersion(version) {
  if (!version) fail("falta la versión, por ejemplo: 0.2.0");
  if (!SEMVER.test(version)) fail(`«${version}» no es una versión X.Y.Z`);
  return version;
}

const [command, arg] = process.argv.slice(2);

switch (command) {
  case undefined:
    for (const f of FILES) console.log(`${f.get(read(f.file)) ?? "(no encontrada)"}\t${f.file}`);
    break;

  case "set": {
    const version = requireVersion(arg);
    for (const f of FILES) {
      const updated = f.set(read(f.file), version);
      if (f.get(updated) !== version) fail(`no se pudo cambiar la versión en ${f.file}`);
      write(f.file, updated);
      console.log(`${version}\t${f.file}`);
    }
    if (!changelogNotes(version)) {
      console.log(`\nAñade la sección «## [${version}] - AAAA-MM-DD» a CHANGELOG.md antes del release.`);
    }
    break;
  }

  case "check": {
    const version = requireVersion(arg);
    const wrong = FILES.filter((f) => f.get(read(f.file)) !== version);
    for (const f of wrong) console.error(`${f.file}: ${f.get(read(f.file))} (se esperaba ${version})`);
    if (wrong.length) fail(`la versión no coincide. Usa: node scripts/version.mjs set ${version}`);
    if (!changelogNotes(version)) fail(`falta la sección «## [${version}]» en CHANGELOG.md`);
    console.log(`Versión ${version} correcta en ${FILES.length} ficheros y en CHANGELOG.md`);
    break;
  }

  case "notes": {
    const notes = changelogNotes(requireVersion(arg));
    if (!notes) fail(`falta la sección «## [${arg}]» en CHANGELOG.md`);
    console.log(notes);
    break;
  }

  default:
    fail(`orden desconocida «${command}». Usa: set, check o notes`);
}
