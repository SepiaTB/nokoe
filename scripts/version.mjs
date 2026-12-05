#!/usr/bin/env node
// App version. It lives in five files that must match:
// package.json, package-lock.json, src-tauri/Cargo.toml, src-tauri/Cargo.lock and
// src-tauri/tauri.conf.json. The badge in the three READMEs is updated too.
// See docs/releasing.md.
//
//   node scripts/version.mjs              shows the version in each file
//   node scripts/version.mjs set 0.2.0    changes it in all of them, or in none if any fails
//   node scripts/version.mjs check 0.2.0  fails if any file has a different one or if
//                                         its CHANGELOG.md section is missing (used by the release)
//   node scripts/version.mjs notes 0.2.0  prints its CHANGELOG.md section

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const SEMVER = /^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/;

const read = (file) => readFileSync(join(root, file), "utf8");
const write = (file, text) => writeFileSync(join(root, file), text);

/** Each file: how to read its version and how to change it. */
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
      return lock.version === lock.packages[""].version ? lock.version : "(mismatch)";
    },
    // The first two occurrences: the root and packages[""].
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
    // `\r?\n`: on Windows, git can check the file out with CRLF line endings.
    get: (t) => t.match(/^name = "meeting-notes"\r?\nversion = "([^"]+)"/m)?.[1],
    set: (t, v) => t.replace(/(^name = "meeting-notes"\r?\nversion = ")[^"]+(")/m, `$1${v}$2`),
  },
  {
    file: "src-tauri/tauri.conf.json",
    get: (t) => JSON.parse(t).version,
    set: (t, v) => t.replace(/("version":\s*")[^"]+(")/, `$1${v}$2`),
  },
  {
    file: "README.es.md",
    get: (t) => t.match(/badge\/versi%C3%B3n-([^%]+)%20/)?.[1],
    set: (t, v) =>
      t
        .replace(/(badge\/versi%C3%B3n-)[^%]+(%20)/, `$1${v}$2`)
        .replace(/(alt="Versión )[^,]+(,)/, `$1${v}$2`),
  },
  {
    file: "README.ca.md",
    get: (t) => t.match(/badge\/versi%C3%B3-([^%]+)%20/)?.[1],
    set: (t, v) =>
      t
        .replace(/(badge\/versi%C3%B3-)[^%]+(%20)/, `$1${v}$2`)
        .replace(/(alt="Versió )[^,]+(,)/, `$1${v}$2`),
  },
  {
    file: "README.md",
    get: (t) => t.match(/badge\/version-([^%]+)%20/)?.[1],
    set: (t, v) =>
      t.replace(/(badge\/version-)[^%]+(%20)/, `$1${v}$2`).replace(/(alt="Version )[^,]+(,)/, `$1${v}$2`),
  },
];

/** The `## [X.Y.Z]` section of CHANGELOG.md, without the heading. */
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
  if (!version) fail("missing version, for example: 0.2.0");
  if (!SEMVER.test(version)) fail(`"${version}" is not an X.Y.Z version`);
  return version;
}

const [command, arg] = process.argv.slice(2);

switch (command) {
  case undefined:
    for (const f of FILES) console.log(`${f.get(read(f.file)) ?? "(not found)"}\t${f.file}`);
    break;

  case "set": {
    const version = requireVersion(arg);
    // Transform and validate every file in memory first: if one cannot be changed,
    // nothing is written and the files stay in sync.
    const updates = FILES.map((f) => {
      const updated = f.set(read(f.file), version);
      if (f.get(updated) !== version) fail(`could not change the version in ${f.file}`);
      return { file: f.file, updated };
    });
    for (const { file, updated } of updates) {
      write(file, updated);
      console.log(`${version}\t${file}`);
    }
    if (!changelogNotes(version)) {
      console.log(`\nAdd the "## [${version}] - YYYY-MM-DD" section to CHANGELOG.md before the release.`);
    }
    break;
  }

  case "check": {
    const version = requireVersion(arg);
    const wrong = FILES.filter((f) => f.get(read(f.file)) !== version);
    for (const f of wrong) console.error(`${f.file}: ${f.get(read(f.file))} (expected ${version})`);
    if (wrong.length) fail(`the version does not match. Use: node scripts/version.mjs set ${version}`);
    if (!changelogNotes(version)) fail(`missing "## [${version}]" section in CHANGELOG.md`);
    console.log(`Version ${version} is correct in ${FILES.length} files and in CHANGELOG.md`);
    break;
  }

  case "notes": {
    const notes = changelogNotes(requireVersion(arg));
    if (!notes) fail(`missing "## [${arg}]" section in CHANGELOG.md`);
    console.log(notes);
    break;
  }

  default:
    fail(`unknown command "${command}". Use: set, check or notes`);
}
