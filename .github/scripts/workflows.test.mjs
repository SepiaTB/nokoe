// Rules every workflow in .github/workflows/ follows (S15, D89): written so that these
// checks can read it (`unreadable` in workflow-text.mjs); only the triggers named in
// TRIGGERS below; each action pinned by a commit, and none from a folder of the
// repository, which these checks do not read; `permissions:` at the top, read-only or
// empty; every checkout without the token in .git/config
// (`persist-credentials: false`); and no expression in a script
// (`run:`, or the `script:` input of actions/github-script) whose value someone else can
// choose (the event, a branch or actor name, inputs, outputs of steps or jobs, a matrix
// built from any of them) and no secret there: they go through `env:`, and the script
// reads them as "$NAME", never as `${{ env.NAME }}`, which puts the value back into it.
// node --test ".github/scripts/*.test.mjs"
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { entry, file, job, mapping, steps, text, unreadable } from "./workflow-text.mjs";

const dir = new URL("../workflows/", import.meta.url);
const workflows = readdirSync(dir)
  .filter((name) => /\.ya?ml$/i.test(name))
  .map((name) => ({ name, content: readFileSync(new URL(name, dir), "utf8") }));

// A whole `${{ }}` expression: a `}` inside it, as in `format('{0}', …)`, or a `}}` in
// a quoted string does not end it. One that ends on a later line goes to the end of this.
const EXPRESSION = /\$\{\{(?:'[^']*'|[^}]|\}(?!\}))*(?:\}\}|$)/g;
// The contexts that hold what someone else chooses, or a secret, however they are read
// (`toJSON(github)`, `needs.*.outputs`). GitHub takes their names in any case.
const UNTRUSTED = /(?<![\w.-])(?:github|inputs|steps|needs|secrets|env)\b/i;
// The parts of them that nobody else chooses.
const TRUSTED = /(?<![\w.-])(?:github\.(?:event_name|ref_type|repository|repository_owner|sha|run_id|run_number|run_attempt|server_url|workflow|job)|steps\.[\w-]+\.(?:outcome|conclusion)|needs\.[\w-]+\.result)(?![\w.-])/gi;
// `${{ inputs.flag && '…' || '…' }}` can only be one of its two constants: allowed.
const CONSTANT_CHOICE = /\$\{\{\s*inputs\.[\w-]+\s*&&\s*'[^'$]*'\s*\|\|\s*'[^'$]*'\s*\}\}/g;
// `github['event']` is `github.event`; any other quoted string is a constant.
const names = (expression) => expression.replace(/\[\s*'([\w-]+)'\s*\]/g, ".$1").replace(/'[^']*'/g, "''");
const expressions = (line) => (line.replace(CONSTANT_CHOICE, "").match(EXPRESSION) ?? []).map(names);
// The rest of an expression that goes on in the next line is not read, so it is not allowed.
const untrusted = (line) => expressions(line).some((expression) => !expression.endsWith("}}") || UNTRUSTED.test(expression.replace(TRUSTED, "")));
const usesMatrix = (line) => expressions(line).some((expression) => /\bmatrix\b/i.test(expression));

// The lines of every script: the value on the `run:` or `script:` line and, for a block
// (`run: |`), the lines after it indented deeper than the key.
function scripts(content) {
  const lines = content.split("\n");
  const found = [];
  lines.forEach((line, i) => {
    const match = line.match(/^(\s*(?:-\s+)?)(["']?)(?:run|script)\2:(.*)$/);
    if (!match) return;
    const key = match[1].length;
    found.push({ line: i + 1, text: match[3] });
    for (let j = i + 1; j < lines.length; j++) {
      if (lines[j].trim() && lines[j].search(/\S/) <= key) break;
      found.push({ line: j + 1, text: lines[j] });
    }
  });
  return found;
}

function jobNames(content) {
  const keys = entry(file(content), "jobs").lines.filter((line) => /^ {2}[^\s#]/.test(line));
  assert.ok(keys.length, "no jobs, or indented by more than two spaces");
  return keys.map((line) => {
    const name = line.match(/^ {2}([\w-]+):\s*(?:#.*)?$/)?.[1];
    // A job that is not read would not be checked.
    assert.ok(name, `cannot read the job "${line.trim()}"`);
    return name;
  });
}

/** The script lines that take a value someone else chooses, or a secret, through `${{ }}`. */
function injections(content) {
  const bad = scripts(content).filter((s) => untrusted(s.text)).map((s) => `line ${s.line}: ${s.text.trim()}`);
  // A matrix built from such a value carries it into every `${{ matrix.… }}` of its job.
  for (const name of jobNames(content)) {
    const lines = job(content, name);
    const strategy = entry(lines, "strategy");
    if (!strategy || ![strategy.value, ...strategy.lines].some(untrusted)) continue;
    bad.push(...scripts(lines.join("\n")).filter((s) => usesMatrix(s.text)).map((s) => `job ${name}: ${s.text.trim()}`));
  }
  return bad;
}

function uses(content) {
  return [...content.matchAll(/^\s*(?:-\s+)?uses:\s*(\S+)/gm)].map((m) => m[1]);
}

/**
 * The actions not pinned by a commit. A reusable workflow of the repository is checked
 * like any other; an action in one of its folders is not, so it is refused.
 */
const unpinned = (content) => uses(content).filter((action) => !/^(?:\.\/\.github\/workflows\/[\w-]+\.yml|[\w.-]+\/[\w./-]+@[0-9a-f]{40})$/.test(action));

// What may start a workflow. Not here, so refused: `pull_request_target` and
// `workflow_run`, which give a stranger's pull request a run with the repository's
// secrets and a token that can write; and any other event nobody has thought about yet.
const TRIGGERS = ["issues", "pull_request", "push", "workflow_call", "workflow_dispatch"];

/**
 * The events that start a workflow, from its `on:`: a name, a list (in brackets or one
 * per line) or a map. Throws on anything it cannot read, so nothing goes unchecked.
 */
function triggers(content) {
  const unquoted = (text) => text.trim().match(/^(["']?)([a-z_]+)\1$/)?.[2];
  const read = (text, shown = text) => unquoted(text) ?? assert.fail(`cannot read the trigger "${shown.trim()}"`);
  const lines = file(content).map((line) => line.replace(/(^|\s)#.*$/, "").trimEnd()).filter(Boolean);
  const found = [];
  lines.forEach((line, i) => {
    // A list may start at the same indent as its key.
    if (/^(?:\s|-(?:\s|$))/.test(line)) return;
    const key = line.match(/^(["']?)([\w-]+)\1\s*:(?:\s+(.*))?$/);
    assert.ok(key, `cannot read the line "${line}"`);
    if (key[2] !== "on") return;
    const end = lines.findIndex((next, j) => j > i && /^[^\s-]/.test(next));
    found.push({ value: key[3] ?? "", under: lines.slice(i + 1, end < 0 ? undefined : end) });
  });
  assert.equal(found.length, 1, `${found.length} "on:" in the workflow`);
  const [{ value, under }] = found;
  if (value) {
    assert.equal(under.length, 0, `cannot read "on: ${value}" and the lines under it`);
    const list = value.match(/^\[(.*)\]$/);
    return list ? list[1].split(",").map((name) => read(name)) : [read(value)];
  }
  assert.ok(under.length, "nothing under on:");
  const top = Math.min(...under.map((line) => line.search(/\S/)));
  const own = under.filter((line) => line.search(/\S/) === top);
  const isList = own[0].trimStart().startsWith("-");
  return own.map((line) => read(line.trimStart().match(isList ? /^-\s+(.*)$/ : /^([^:]+?)\s*:(?:\s.*)?$/)?.[1] ?? "", line));
}

/** The triggers of a workflow that are not allowed. */
const refusedTriggers = (content) => triggers(content).filter((name) => !TRIGGERS.includes(name));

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
  const bad = [];
  for (const name of jobNames(content)) {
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
  assert.deepEqual(injections(sample).map((problem) => Number(problem.match(/^line (\d+):/)[1])), [5, 12, 13, 14, 15, 16, 17, 18]);
  assert.equal(untrusted("echo ${{ inputs.updater && '--config x' || '' }} ${{ inputs.issue }}"), true);
  assert.equal(untrusted("echo ${{ format('}}', github.event.issue.title) }}"), true);
  assert.equal(untrusted("echo ${{ github.event_name }} ${{ github.ref_type }} ${{ format('{0}', matrix.os) }}"), false);
  assert.equal(untrusted("echo ${{ github['event'].issue['title'] }}"), true);
  assert.deepEqual(uses(sample), ["actions/checkout@v7", "./.github/workflows/tests.yml", "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"]);
  assert.deepEqual(unpinned(sample), ["actions/checkout@v7"]);
  for (const action of ["./.github/actions/notify", "./", "./.github/workflows/../actions/notify", "docker://alpine:3", "'actions/checkout@v7'"]) assert.deepEqual(unpinned(`      - uses: ${action}`), [action]);
  assert.deepEqual(topPermissions(sample), ["permissions: write-all"]);
  assert.deepEqual(topPermissions("permissions:\n  contents: read\n  issues: write\njobs: {}\n"), ["issues: write"]);
  assert.deepEqual(topPermissions("permissions:\n  contents: read\n  pull-requests: read\n"), []);
  assert.deepEqual(topPermissions("permissions: {}\n"), []);
  assert.deepEqual(topPermissions("on: push\n"), ["no permissions at the top"]);
  assert.deepEqual(checkoutsWithCredentials(sample), ["a"]);
});

// Each of these forms means something to GitHub that the other checks do not see: that is
// why a workflow with one is refused, whatever it says.
test("the checks refuse a line written in a way they do not read", () => {
  const title = "${{ github.event.issue.title }}";
  const steps = (...lines) => ["on: push", "permissions: {}", "jobs:", "  a:", "    steps:", ...lines.map((line) => `      ${line}`)].join("\n");
  const refused = [
    [`- { run: 'echo ${title}' }`],
    ["- { uses: some/action@main }"],
    [`- run : echo ${title}`],
    [`- "run": echo ${title}`],
    [`- "r\\x75n": echo ${title}`],
    ['- "uses": actions/checkout@v7'],
    ["- 'uses': some/action@main"],
    ['- run: "echo \\x24{{ github.event.issue.title }}"'],
    ["- &step"],
    ["- *step"],
    ["- run: *script"],
    ["- run: !!str ls"],
    ["- <<: *step"],
    ["- ? run"],
    [`- with: { script: 'return "${title}"' }`],
    ["- run: |2"],
    ["- - run: ls"],
  ];
  for (const [line] of refused) assert.deepEqual(unreadable(steps(line)), [`line 6: ${line}`], line);
  // An anchor on an ordinary value, then its use as the script.
  assert.deepEqual(unreadable(steps("- env:", `    A: &x echo ${title}`, "  run: *x")), [`line 7: A: &x echo ${title}`, "line 8: run: *x"]);
  // A value that goes on in the next line, and one that starts there.
  assert.deepEqual(unreadable(steps("- run: echo", `    ${title}`)), [`line 7: ${title}`]);
  assert.deepEqual(unreadable(steps("- run: echo", "    - a")), ["line 7: - a"]);
  assert.deepEqual(unreadable(steps("- uses:", "    some/action@main")), ["line 7: some/action@main"]);
  // A block ends at the first line that is not deeper than its key.
  assert.deepEqual(unreadable(steps("- run: |", "    ls", '  "env": x', '- "run": ls')), ['line 8: "env": x', 'line 9: - "run": ls']);
  // `steps` takes the lines indented deeper than its key, so it would find no step here.
  assert.deepEqual(unreadable("steps:\n- uses: actions/checkout@v7\n- run: ls"), ["line 2: - uses: actions/checkout@v7", "line 3: - run: ls"]);
  assert.deepEqual(unreadable('permissions:\n  contents: read\n  "issues": write'), ['line 3: "issues": write']);
  assert.deepEqual(unreadable("on: push\n---\non: push"), ["line 2: ---"]);
  assert.deepEqual(unreadable("{ on: push }"), ["line 1: { on: push }"]);

  const read = steps(
    "# A comment: { of: any } &kind.",
    '- name: "Quoted: yes" # and a comment',
    "  if: runner.os == 'Linux'",
    "  env: # the values",
    "    FLAGS: -D warnings",
    "    EMPTY:",
    "    LIST: [\"docs/**\", 'it''s', main] # a list",
    "  run: |",
    `    "run" : *x { a: &b }`,
    "",
    "      deeper: 'text",
    "- run: >-",
    "    folded: | text",
    "- run: npm ci && npm run build -- --flag \"$A\"",
  );
  assert.deepEqual(unreadable(read), []);
});

test("the checks refuse a character that would make GitHub read other lines", () => {
  // Each one hides `pull_request_target` from a reader that only knows "\n".
  const jobs = "\npermissions: {}\njobs: {}\n";
  for (const character of ["\r", "\u0085", "\u2028", "\u2029"]) {
    assert.throws(() => triggers(`on:\n  push: # main${character}  pull_request_target:${jobs}`), /has the character U\+/, JSON.stringify(character));
  }
  assert.throws(() => triggers(`\uFEFFon: pull_request_target\nenv:\n  A: "\non: push # "${jobs}`), /has the character U\+FEFF/);
  assert.throws(() => triggers(`on: push\t${jobs}`), /has the character U\+0009/);
});

test("the checks read any way of writing on:, and refuse what they cannot read", () => {
  const jobs = "\npermissions: {}\njobs: {}\n";
  const refused = [
    "on: pull_request_target",
    "on: 'pull_request_target' # as a name",
    '"on": "pull_request_target"',
    "on : pull_request_target",
    "on: [push, pull_request_target]",
    'on: [ "push", "pull_request_target" ]',
    "on:\n  - push\n  - pull_request_target",
    "on:\n- push\n- pull_request_target",
    "on:\n  push:\n    branches: [main]\n  # A comment.\n  pull_request_target:\n    types: [opened]",
    "on:\n  'pull_request_target' :\n    types: [opened]",
    "on: # what starts it\n  pull_request_target: {}",
  ];
  for (const on of refused) assert.deepEqual(refusedTriggers(`name: A\n${on}${jobs}`), ["pull_request_target"], on);
  for (const name of ["workflow_run", "issue_comment", "schedule", "repository_dispatch"]) assert.deepEqual(refusedTriggers(`on: ${name}${jobs}`), [name]);

  const allowed = [
    "on: push",
    "on: [push, pull_request]",
    "on:\n  - issues\n  - workflow_dispatch",
    "on:\n  workflow_call:\n  push:\n    branches: [pull_request_target]\n    tags:\n      - v*",
  ];
  for (const on of allowed) assert.deepEqual(refusedTriggers(`# pull_request_target would be refused.\n${on}${jobs}`), [], on);

  const unreadable = [
    "on: { pull_request_target: { types: [opened] } }",
    "on: [push,\n  pull_request_target]",
    'on: "pull_request\\x5ftarget"',
    "on: &events pull_request_target",
    "on:\n  <<: *events",
    "on:\n  ? pull_request_target\n  : {}",
    "? on\n: pull_request_target",
    "on:",
    "on: push\non: pull_request_target",
    "name: No trigger",
  ];
  for (const on of unreadable) assert.throws(() => triggers(`${on}${jobs}`), assert.AssertionError, on);
  assert.throws(() => triggers("{ on: pull_request_target, jobs: {} }"), /cannot read/);
});

test("the checks read any way of writing an expression", () => {
  const found = [
    "GitHub.Event.issue.title",
    "toJSON(github)",
    "toJSON( inputs )",
    "toJSON(secrets)",
    "toJSON(env)",
    "join(needs.*.outputs.title)",
    "github[format('{0}', 'event')].issue.title",
    "github.token",
    "github.workflow_ref",
    "github.event_name && github.actor",
    "steps.read.outputs.title",
  ];
  for (const expression of found) assert.equal(untrusted(`echo "\${{ ${expression} }}"`), true, expression);
  // The part of an expression after a line break is on a line of its own.
  assert.equal(untrusted("echo ${{"), true);
  assert.equal(untrusted("echo ${{ format('}}',"), true);

  const allowed = [
    "github['event_name']",
    "github.repository",
    "github.sha",
    "steps.read.outcome == 'success'",
    "needs.list.result",
    "matrix.env",
    "runner.os",
    "format('{0} env github', matrix.os)",
  ];
  for (const expression of allowed) assert.equal(untrusted(`echo "\${{ ${expression} }}"`), false, expression);
  assert.equal(usesMatrix("echo ${{ toJSON(Matrix) }}"), true);
});

test("the checks read a job with a comment after its name, and refuse one they cannot read", () => {
  const jobs = (name) => ["jobs:", "  # The first job.", `  ${name}`, "    strategy:", "      matrix: ${{ fromJSON(inputs.items) }}", "    steps:", "      - uses: actions/checkout@v7", "      - run: echo ${{ matrix.item }}"].join("\n");
  assert.deepEqual(checkoutsWithCredentials(jobs("a: # from the inputs")), ["a"]);
  assert.deepEqual(injections(jobs("a: # from the inputs")), ["job a: echo ${{ matrix.item }}"]);
  assert.throws(() => checkoutsWithCredentials(jobs("a: &anchor")), /cannot read the job/);
  assert.throws(() => checkoutsWithCredentials(jobs("a:").replace(/^ +/gm, "$&$&")), /no jobs/);
});

test("the checks find a github-script input, and a matrix built from what someone else chooses", () => {
  const script = [
    "jobs:",
    "  a:",
    "    steps:",
    "      - uses: actions/github-script@3d3c42e5aac5ba805825da76410c181273ba90b1",
    "        env:",
    "          TITLE: ${{ github.event.issue.title }}",
    "        with:",
    "          script: |",
    "            console.log(process.env.TITLE, context.repo.owner);",
    "            console.log(`${{ github.event.issue.title }}`);",
    "          result-encoding: string",
    "      - uses: actions/github-script@3d3c42e5aac5ba805825da76410c181273ba90b1",
    "        with:",
    "          \"script\": return \"${{ steps.read.outputs.title }}\"",
  ].join("\n");
  assert.deepEqual(injections(script), [
    "line 10: console.log(`${{ github.event.issue.title }}`);",
    'line 14: return "${{ steps.read.outputs.title }}"',
  ]);

  const matrix = (strategy) =>
    ["jobs:", "  list:", "    steps:", "      - run: echo \"${{ matrix.other }}\"", "  each:", "    needs: list", ...strategy.map((line) => `    ${line}`), "    steps:", "      - run: echo \"${{ matrix.item }}\"", "      - run: echo \"$ITEM\"", "        env:", "          ITEM: ${{ matrix.item }}"].join("\n");
  const found = ['job each: echo "${{ matrix.item }}"'];
  assert.deepEqual(injections(matrix(["strategy:", "  matrix:", "    item: ${{ fromJSON(needs.list.outputs.items) }}"])), found);
  assert.deepEqual(injections(matrix(["strategy:", "  matrix: ${{ fromJSON(needs.list.outputs.matrix) }}"])), found);
  assert.deepEqual(injections(matrix(["strategy:", "  matrix:", "    include:", "      - item: ${{ github.event.issue.title }}"])), found);
  assert.deepEqual(injections(matrix(["strategy:", "  matrix:", "    item: [macos-15, windows-2025]"])), []);
});

test("there are workflows to check", () => {
  assert.ok(workflows.some((w) => w.name === "tests.yml"));
  assert.ok(workflows.some((w) => w.name === "triage.yml"));
});

for (const { name, content } of workflows) {
  test(`${name}: every line is written in a way these checks read`, () => {
    assert.deepEqual(unreadable(content), []);
  });

  test(`${name}: only the triggers allowed start it`, () => {
    assert.deepEqual(refusedTriggers(content), []);
  });

  test(`${name}: every action is pinned by a commit`, () => {
    assert.deepEqual(unpinned(content), []);
  });

  test(`${name}: permissions at the top are read-only or empty`, () => {
    assert.deepEqual(topPermissions(content), []);
  });

  test(`${name}: every checkout leaves the token out of .git/config`, () => {
    assert.deepEqual(checkoutsWithCredentials(content), []);
  });

  test(`${name}: no script takes a value someone else chooses, or a secret, through \${{ }}`, () => {
    assert.deepEqual(injections(content), []);
  });
}
