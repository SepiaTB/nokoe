#!/usr/bin/env node
// Mechanical checks of a branch, a pull request or a backlog plan against the
// rules for pull requests and plans (AGENTS.md, implement-task, plan-task, D81,
// D88). The implementer runs it before opening the pull request, the PR check
// workflow runs it on every pull request, and the reviewer runs it first
// (review-pr skill).
//
//   node scripts/pr-check.mjs               the current branch against origin/main
//   node scripts/pr-check.mjs --pr 19       a pull request: its diff and its description
//   node scripts/pr-check.mjs --issue 12 15 backlog plans: typographic quotes, sections and
//                                           decision numbers; and, as warnings, the files the
//                                           plan names that changed on main since it was
//                                           planned, and the other ready or in-progress tasks
//                                           that name the same files
//
// It prints every problem (✗), warning (⚠) and note (·), and exits with 1 if
// there is a problem. Warnings and notes are for a person to read. It only reads.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
const prIndex = args.indexOf("--pr");
const pr = prIndex >= 0 ? args[prIndex + 1] : null;
const issueIndex = args.indexOf("--issue");
const issues = [];
if (issueIndex >= 0) {
  for (const arg of args.slice(issueIndex + 1)) {
    if (arg.startsWith("--")) break;
    issues.push(arg.replace(/^#/, ""));
  }
}

function run(cmd, cmdArgs) {
  return execFileSync(cmd, cmdArgs, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
}

const problems = [];
const warnings = [];
const notes = [];

function finish(ok) {
  if (problems.length) console.log(problems.map((p) => `✗ ${p}`).join("\n"));
  if (warnings.length) console.log(warnings.map((w) => `⚠ ${w}`).join("\n"));
  if (notes.length) console.log(notes.map((n) => `· ${n}`).join("\n"));
  if (problems.length) process.exit(1);
  console.log(ok);
  process.exit(0);
}

// Backlog plans (plan-task): the texts the implementer copies, the sections,
// whether the code moved since the plan, and what other tasks share its files.
if (issues.length) {
  run("git", ["fetch", "-q", "origin", "main"]);
  const trackedList = run("git", ["ls-tree", "-r", "--name-only", "origin/main"]).split("\n").filter(Boolean);
  const tracked = new Set(trackedList);
  // Files a plan changes: its "Files it changes" section if it has one (plan-task),
  // otherwise every file it names (tracked paths, or a name only one tracked file
  // has), which includes files it only reads. The roadmap and the CHANGELOG are
  // edited on merge, never by a pull request.
  const planFiles = (body) => {
    const own = body.match(/\n## Files it changes\n([\s\S]*?)(?=\n## |$)/)?.[1];
    const text = own ?? body.replace(/^_Planned with[^\n]*\n/, "");
    const found = new Set();
    for (const m of text.matchAll(/[A-Za-z0-9_.\/-]+\.(?:rs|tsx?|jsx?|mjs|json|md|ya?ml|toml|plist|css|html|strings|sh)\b/g)) {
      const name = m[0].replace(/^\.?\//, "");
      if (tracked.has(name) || own) found.add(name);
      else {
        const matches = trackedList.filter((f) => f.endsWith(`/${name}`));
        if (matches.length === 1) found.add(matches[0]);
      }
    }
    found.delete("CHANGELOG.md");
    found.delete("docs/roadmap.md");
    return { files: found, exact: own !== undefined };
  };
  // What makes two tasks collide beyond a merge conflict (D88): both raise the
  // settings version, or both change a type shared by the window and the tests.
  // With a "Files it changes" section, only a plan that changes settings.rs can
  // raise the version, and only one that changes src/types.ts can change a shared
  // type: a plan that names `Settings` to say it does not change it is no hot spot.
  const sharedTypes = [...readFileSync("src/types.ts", "utf8").matchAll(/^export (?:type|interface) (\w+)/gm)].map((m) => m[1]);
  const hotSpots = (body) => {
    const spots = new Set();
    const { files, exact } = planFiles(body);
    const changes = (file) => !exact || files.has(file);
    if (changes("src-tauri/src/settings.rs") && /SETTINGS_VERSION|settings migration/i.test(body)) spots.add("the settings version (SETTINGS_VERSION)");
    if (changes("src/types.ts")) for (const type of sharedTypes) if (body.includes(`\`${type}\``)) spots.add(`the \`${type}\` type`);
    return spots;
  };
  const isCode = (f) => !(f.endsWith(".md") || f.startsWith("src/i18n/locales/") || f.startsWith("src-tauri/locales/") || f.startsWith("landing/"));
  const open = JSON.parse(run("gh", ["issue", "list", "--label", "task", "--state", "open", "--limit", "500", "--json", "number,labels,body"]));
  const active = open.filter((i) => i.labels.some((l) => l.name === "ready" || l.name === "in progress"));

  for (const issue of issues) {
    const { body, labels } = JSON.parse(run("gh", ["issue", "view", issue, "--json", "body,labels"]));
    const tag = `#${issue}`;
    body.split("\n").forEach((line, i) => {
      if (/[\u2019\u201C\u201D]/.test(line)) problems.push(`${tag} line ${i + 1}: typographic quote in "${line.trim().slice(0, 80)}"`);
    });
    for (const section of ["## Goal", "## Planned against", "## Steps", "## Tests and checks", "## Done when", "## Size"]) {
      if (!body.includes(section)) problems.push(`${tag}: missing "${section}"`);
    }
    if (/next free number/i.test(body)) problems.push(`${tag}: "next free number": reserve the decision number instead (D81)`);
    const names = labels.map((l) => l.name);
    const notReady = names.filter((n) => n === "needs plan" || n === "needs decision" || n === "in progress");
    if (notReady.length) warnings.push(`${tag} is labelled ${notReady.join(" and ")}: it is not free to implement`);

    const { files, exact } = planFiles(body);
    if (!exact) notes.push(`${tag} has no "Files it changes" section, so the files below come from the whole plan, including files it only reads`);

    // The code the plan was written on (D88): later commits on main that touch the
    // files the plan names, except version bumps. Read them against the plan, update
    // it if needed, and set "Planned against" to the commit you checked.
    const planned = body.split("## Planned against")[1]?.split("\n## ")[0] ?? "";
    const commit = planned.match(/commit ([0-9a-f]{7,40})\b/)?.[1] ?? planned.match(/\b([0-9a-f]{7,40})\b/)?.[1];
    if (!commit) warnings.push(`${tag}: "Planned against" names no commit, so the plan cannot be checked against main`);
    else if (files.size) {
      let log = "";
      try {
        log = run("git", ["log", "--no-merges", "--name-only", "--format=@@%h %s", `${commit}..origin/main`, "--", ...files]);
      } catch {
        warnings.push(`${tag}: commit ${commit} from "Planned against" is not on main`);
      }
      const byFile = new Map();
      for (const entry of log.split("@@").filter(Boolean)) {
        const [subject, ...paths] = entry.trim().split("\n").filter(Boolean);
        if (/^[0-9a-f]+ chore\(release\):/.test(subject)) continue;
        for (const path of paths) byFile.set(path, [...(byFile.get(path) ?? []), subject.split(" ")[0]]);
      }
      const code = [...byFile].filter(([f]) => isCode(f)).sort();
      const docs = [...byFile].filter(([f]) => !isCode(f)).map(([f]) => f).sort();
      if (byFile.size) {
        const lines = code.map(([f, c]) => `    ${f}: ${c.slice(0, 4).join(" ")}${c.length > 4 ? ` (+${c.length - 4})` : ""}`);
        if (docs.length) lines.push(`    docs and texts: ${docs.join(", ")}`);
        warnings.push(`${tag}: main changed ${byFile.size} file(s) the plan names since ${commit} ("Planned against"). Read those commits (\`git log ${commit}..origin/main -- <file>\`) against the plan, update it if needed, and set "Planned against" to the commit you checked:\n${lines.join("\n")}`);
      }
    }

    // Other tasks that may be worked on at the same time (D88).
    const spots = hotSpots(body);
    for (const other of active) {
      if (String(other.number) === String(issue)) continue;
      const state = other.labels.some((l) => l.name === "in progress") ? "in progress" : "ready";
      const both = [...hotSpots(other.body)].filter((s) => spots.has(s));
      if (both.length) warnings.push(`${tag} and #${other.number} (${state}) both name ${both.join(" and ")}: give them to one agent, in order, unless the plans keep them apart (D88)`);
      const shared = [...planFiles(other.body).files].filter((f) => files.has(f) && isCode(f)).sort();
      if (shared.length) notes.push(`${tag} and #${other.number} (${state}) name the same code files: ${shared.join(", ")}`);
    }
  }
  finish(`✓ ${issues.map((n) => `#${n}`).join(", ")}: the plan${issues.length > 1 ? "s pass" : " passes"} the mechanical checks.`);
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
    if (/[\u2019\u201C\u201D]/.test(text)) problems.push(`${file}: typographic quote in "${text.trim().slice(0, 80)}" (use ' and ")`);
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
  const { body, title, mergeable } = JSON.parse(run("gh", ["pr", "view", pr, "--json", "body,title,mergeable"]));
  // Something merged after it opened: the review has to read the code that will merge.
  if (mergeable === "CONFLICTING") warnings.push("it conflicts with its base branch: merge that branch into it before the review and the merge");
  // GitHub works it out in the background after each push.
  if (mergeable === "UNKNOWN") notes.push("GitHub does not know yet whether it conflicts with its base branch: run this again in a minute");
  // A backlog task needs "Closes #N" and the deviations; a small fix without an
  // issue (CONTRIBUTING.md) needs neither.
  const closes = [...body.matchAll(/\b(?:Closes|Fixes|Resolves) #(\d+)/gi)].map((m) => m[1]);
  const closesTask = closes.some((n) => {
    try {
      return JSON.parse(run("gh", ["issue", "view", n, "--json", "labels"])).labels.some((l) => l.name === "task");
    } catch {
      return false;
    }
  });
  if (!closes.length) warnings.push('description: no "Closes #N" (a backlog task needs it; a small fix without an issue does not)');
  const sections = ["## Summary", "## Overlaps with open pull requests", "## On merge", "## Proposed CHANGELOG entry", "## Test plan", "## Written by"];
  if (closesTask) sections.splice(1, 0, "## Deviations from the plan");
  for (const section of sections) {
    if (!body.includes(section)) problems.push(`description: missing "${section}"`);
  }
  if (!/### (Added|Changed|Fixed|Security|None)/.test(body) && !/Proposed CHANGELOG entry\s+None/.test(body)) {
    problems.push("description: the CHANGELOG entry has no heading (Added, Changed, Fixed or Security)");
  }
  if (/[\u2019\u201C\u201D]/.test(title + body)) problems.push("description: typographic quotes");
}

finish("✓ No problems found by the mechanical checks. The review still has to read the code (review-pr skill).");
