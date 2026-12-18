// Rules every workflow in .github/workflows/ follows (S15, D89): each action pinned by a
// commit; `permissions:` at the top, read-only or empty; every checkout without the
// token in .git/config (`persist-credentials: false`); and no expression in a `run:`
// script whose value someone else can choose (the event, a branch or actor name, inputs,
// outputs of steps or jobs) and no secret there: they go through `env:`, and the script
// reads them as "$NAME", never as `${{ env.NAME }}`, which puts the value back into it.
// node --test ".github/scripts/*.test.mjs"
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { entry, file, job, mapping, steps, text } from "./workflow-text.mjs";

const dir = new URL("../workflows/", import.meta.url);
const workflows = readdirSync(dir)
  .filter((name) => /\.ya?ml$/.test(name))
  .map((name) => ({ name, content: readFileSync(new URL(name, dir), "utf8") }));

// A whole `${{ }}` expression: a `}` inside it, as in `format('{0}', …)`, or a `}}` in
// a quoted string does not end it.
const EXPRESSION = /\$\{\{(?:'[^']*'|[^}]|\}(?!\}))*(?:\}\}|$)/g;
const UNTRUSTED = /\b(?:github\.(?:event|ref|head_ref|ref_name|actor|triggering_actor)\b|inputs\.|steps\.[\w-]+\.outputs|needs\.[\w-]+\.outputs|secrets\.|env\.)/;
// `${{ inputs.flag && '…' || '…' }}` can only be one of its two constants: allowed.
const CONSTANT_CHOICE = /\$\{\{\s*inputs\.[\w-]+\s*&&\s*'[^'$]*'\s*\|\|\s*'[^'$]*'\s*\}\}/g;
const untrusted = (line) => (line.replace(CONSTANT_CHOICE, "").match(EXPRESSION) ?? []).some((expression) => UNTRUSTED.test(expression));

// The lines of every `run:` script: the value on the `run:` line and, for a block
// (`run: |`), the lines after it indented deeper than the `run` key.
function runScripts(content) {
  const lines = content.split("\n");
  const found = [];
  lines.forEach((line, i) => {
    const match = line.match(/^(\s*(?:-\s+)?)run:(.*)$/);
    if (!match) return;
    const key = match[1].length;
    found.push({ line: i + 1, text: match[2] });
    for (let j = i + 1; j < lines.length; j++) {
      if (lines[j].trim() && lines[j].search(/\S/) <= key) break;
      found.push({ line: j + 1, text: lines[j] });
    }
  });
  return found;
}

function uses(content) {
  return [...content.matchAll(/^\s*(?:-\s+)?uses:\s*(\S+)/gm)].map((m) => m[1]);
}

/** Problems with the top-level permissions: missing, or anything but `{}` or read-only entries. */
function topPermissions(content) {
  const found = entry(file(content), "permissions");
  if (!found) return ["no permissions at the top"];
  if (found.value === "{}") return [];
  if (found.value) return [`permissions: ${found.value}`];
  const granted = mapping(found.lines);
  if (!Object.keys(granted).length) return ["empty permissions block"];
  return Object.entries(granted).filter(([, level]) => level !== "read" && level !== "none").map(([scope, level]) => `${scope}: ${level}`);
}

/** The checkouts that keep the token in .git/config. */
function checkoutsWithCredentials(content) {
  const jobs = entry(file(content), "jobs").lines;
  const names = jobs.filter((line) => /^ {2}[\w-]+:\s*$/.test(line)).map((line) => line.trim().slice(0, -1));
  const bad = [];
  for (const name of names) {
    const jobLines = job(content, name);
    if (!entry(jobLines, "steps")) continue;
    for (const lines of steps(jobLines)) {
      if (!(text(lines, "uses") ?? "").startsWith("actions/checkout@")) continue;
      if (mapping(lines, "with")?.["persist-credentials"] !== "false") bad.push(name);
    }
  }
  return bad;
}

test("the checks find what they look for", () => {
  const sample = [
    "permissions: write-all",
    "jobs:",
    "  a:",
    "    steps:",
    "      - run: echo \"${{ github.event.issue.title }}\"",
    "      - name: Block",
    "        env:",
    "          TITLE: ${{ github.event.issue.title }}",
    "          DRAFT: ${{ needs.draft.outputs.draft }}",
    "        run: |",
    "          echo \"$TITLE\"",
    "          echo \"${{ github.head_ref }}\"",
    "          echo \"${{ needs.draft.outputs.draft }}\"",
    "          echo \"${{ steps.claude.outputs.structured_output }}\"",
    "          echo \"${{ inputs.issue }} ${{ secrets.TOKEN }} ${{ github.ref_name }}\"",
    "          echo \"${{ env.TITLE }}\"",
    "          echo \"${{ format('{0}', github.event.issue.title) }}\"",
    "          echo \"${{ github.ref }}\"",
    "          echo \"${{ matrix.bundles }} ${{ github.repository }}\"",
    "          npm run tauri build -- ${{ inputs.updater && '--config x.json' || '' }}",
    "      - uses: actions/checkout@v7",
    "      - uses: ./.github/workflows/tests.yml",
    "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
    "        with:",
    "          persist-credentials: false",
  ].join("\n");
  const flagged = runScripts(sample).filter((s) => untrusted(s.text)).map((s) => s.line);
  assert.deepEqual(flagged, [5, 12, 13, 14, 15, 16, 17, 18]);
  assert.equal(untrusted("echo ${{ inputs.updater && '--config x' || '' }} ${{ inputs.issue }}"), true);
  assert.equal(untrusted("echo ${{ format('}}', github.event.issue.title) }}"), true);
  assert.equal(untrusted("echo ${{ github.event_name }} ${{ github.ref_type }} ${{ format('{0}', matrix.os) }}"), false);
  assert.deepEqual(uses(sample), ["actions/checkout@v7", "./.github/workflows/tests.yml", "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"]);
  assert.deepEqual(topPermissions(sample), ["permissions: write-all"]);
  assert.deepEqual(topPermissions("permissions:\n  contents: read\n  issues: write\njobs: {}\n"), ["issues: write"]);
  assert.deepEqual(topPermissions("permissions:\n  contents: read\n  pull-requests: read\n"), []);
  assert.deepEqual(topPermissions("permissions: {}\n"), []);
  assert.deepEqual(topPermissions("on: push\n"), ["no permissions at the top"]);
  assert.deepEqual(checkoutsWithCredentials(sample), ["a"]);
});

test("there are workflows to check", () => {
  assert.ok(workflows.some((w) => w.name === "tests.yml"));
  assert.ok(workflows.some((w) => w.name === "triage.yml"));
});

for (const { name, content } of workflows) {
  test(`${name}: every action is pinned by a commit`, () => {
    for (const action of uses(content)) {
      assert.match(action, /^(?:\.\/|[\w.-]+\/[\w./-]+@[0-9a-f]{40}$)/, `${action} is not pinned by a commit`);
    }
  });

  test(`${name}: permissions at the top are read-only or empty`, () => {
    assert.deepEqual(topPermissions(content), []);
  });

  test(`${name}: every checkout leaves the token out of .git/config`, () => {
    assert.deepEqual(checkoutsWithCredentials(content), []);
  });

  test(`${name}: no run script takes a value someone else chooses, or a secret, through \${{ }}`, () => {
    const bad = runScripts(content).filter((s) => untrusted(s.text));
    assert.deepEqual(bad, [], bad.map((s) => `line ${s.line}: ${s.text.trim()}`).join("\n"));
  });
}
