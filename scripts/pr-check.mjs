#!/usr/bin/env node
// Mechanical checks of a branch or a pull request against the rules for pull
// requests (AGENTS.md, implement-task, D81). The implementer runs it before
// opening the pull request; the reviewer runs it first (review-pr skill).
//
//   node scripts/pr-check.mjs            the current branch against origin/main
//   node scripts/pr-check.mjs --pr 19    a pull request: its diff and its description
//   node scripts/pr-check.mjs --issue 12 a backlog plan: typographic quotes, sections, decision numbers
//
// It prints every problem and exits with 1 if there is any. It only reads.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const prIndex = args.indexOf("--pr");
const pr = prIndex >= 0 ? args[prIndex + 1] : null;
const issueIndex = args.indexOf("--issue");
const issue = issueIndex >= 0 ? args[issueIndex + 1] : null;

function run(cmd, cmdArgs) {
  return execFileSync(cmd, cmdArgs, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
}

const problems = [];

// A backlog plan (plan-task): the texts the implementer copies, and the sections.
if (issue) {
  const { body } = JSON.parse(run("gh", ["issue", "view", issue, "--json", "body"]));
  body.split("\n").forEach((line, i) => {
    if (/[’“”]/.test(line)) problems.push(`issue line ${i + 1}: typographic quote in "${line.trim().slice(0, 80)}"`);
  });
  for (const section of ["## Goal", "## Planned against", "## Steps", "## Tests and checks", "## Done when", "## Size"]) {
    if (!body.includes(section)) problems.push(`issue: missing "${section}"`);
  }
  if (/next free number/i.test(body)) problems.push('issue: "next free number": reserve the decision number instead (D81)');
  if (problems.length) {
    console.log(problems.map((p) => `✗ ${p}`).join("\n"));
    process.exit(1);
  }
  console.log("✓ The plan passes the mechanical checks.");
  process.exit(0);
}

const diff = pr ? run("gh", ["pr", "diff", pr]) : run("git", ["diff", "origin/main...HEAD"]);

// Files and added lines, from the unified diff.
const files = new Map();
let current = null;
for (const line of diff.split("\n")) {
  const header = line.match(/^\+\+\+ b\/(.+)$/);
  if (header) {
    current = header[1];
    files.set(current, []);
  } else if (current && line.startsWith("+") && !line.startsWith("+++")) {
    files.get(current).push(line.slice(1));
  }
}

// Typographic quotes in added lines.
for (const [file, added] of files) {
  added.forEach((text) => {
    if (/[’“”]/.test(text)) problems.push(`${file}: typographic quote in "${text.trim().slice(0, 80)}" (use ' and ")`);
  });
}

// YAML (issue forms, workflows): a plain value with ": " in it breaks the file.
for (const [file, added] of files) {
  if (!/\.ya?ml$/.test(file)) continue;
  for (const text of added) {
    if (/^\s*-?\s*[\w-]+:\s+(?!["'|>])[^#]*:\s/.test(text)) {
      problems.push(`${file}: unquoted value with ": " in "${text.trim().slice(0, 80)}" (quote it)`);
    }
  }
}

// Every text the core reads with tr!("a.b") exists in en.json (the window's tests only
// compare the locale files with each other).
const coreKeys = [];
for (const [file, added] of files) {
  if (!file.startsWith("src-tauri/src/") || !file.endsWith(".rs")) continue;
  for (const text of added) for (const m of text.matchAll(/(?<![A-Za-z_])tr!\(\s*"([A-Za-z0-9_.]+)"/g)) coreKeys.push([file, m[1]]);
}
if (coreKeys.length) {
  let english;
  if (pr) {
    run("git", ["fetch", "-q", "origin", `pull/${pr}/head`]);
    english = JSON.parse(run("git", ["show", "FETCH_HEAD:src/i18n/locales/en.json"]));
  } else {
    english = JSON.parse(readFileSync("src/i18n/locales/en.json", "utf8"));
  }
  const has = (key) => {
    const parts = key.split(".");
    const last = parts.pop();
    let node = english;
    for (const part of parts) node = node?.[part];
    return node && (last in node || `${last}_one` in node || `${last}_other` in node);
  };
  for (const [file, key] of coreKeys) if (!has(key)) problems.push(`${file}: tr!("${key}") is not in src/i18n/locales/en.json`);
}

// What the maintainer sets when merging (D27, D56, D81).
if (files.has("CHANGELOG.md")) problems.push("CHANGELOG.md changed: propose the entry in the pull request instead");
for (const file of ["package.json", "src-tauri/Cargo.toml", "src-tauri/tauri.conf.json"]) {
  if ((files.get(file) ?? []).some((l) => /^\s*"?version"?\s*[:=]/.test(l))) problems.push(`${file}: version changed`);
}
if (files.has("docs/roadmap.md")) problems.push("docs/roadmap.md changed: its status lines are updated on merge (put it under \"On merge\")");

// A new decision must fill a reserved stub, never take a new number (D81).
const decisions = files.get("docs/decisions.md") ?? [];
const removed = diff
  .split("\n")
  .filter((l) => l.startsWith("-## D"))
  .map((l) => l.match(/^-## (D\d+)/)?.[1]);
for (const added of decisions.filter((l) => /^## D\d+/.test(l))) {
  const number = added.match(/^## (D\d+)/)[1];
  if (!removed.includes(number)) problems.push(`docs/decisions.md: new ${number} without a reserved stub (D81)`);
}

// The description (only for a pull request).
if (pr) {
  const { body, title } = JSON.parse(run("gh", ["pr", "view", pr, "--json", "body,title"]));
  if (!/\b(Closes|Fixes|Resolves) #\d+/i.test(body)) problems.push('description: no "Closes #N"');
  for (const section of [
    "## Summary",
    "## Deviations from the plan",
    "## Overlaps with open pull requests",
    "## On merge",
    "## Proposed CHANGELOG entry",
    "## Test plan",
    "## Written by",
  ]) {
    if (!body.includes(section)) problems.push(`description: missing "${section}"`);
  }
  if (!/### (Added|Changed|Fixed|Security|None)/.test(body) && !/Proposed CHANGELOG entry\s+None/.test(body)) {
    problems.push("description: the CHANGELOG entry has no heading (Added, Changed, Fixed or Security)");
  }
  if (/[’“”]/.test(title + body)) problems.push("description: typographic quotes");
}

if (problems.length) {
  console.log(problems.map((p) => `✗ ${p}`).join("\n"));
  process.exit(1);
}
console.log("✓ No problems found by the mechanical checks. The review still has to read the code (review-pr skill).");
