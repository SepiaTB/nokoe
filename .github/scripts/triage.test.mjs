// Tests of the triage script and workflow (D89): node --test ".github/scripts/*.test.mjs"
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import {
  EXCERPT_LENGTH,
  NOTICE_FIELDS,
  TEAM,
  buildNotice,
  declineComment,
  decide,
  excerpt,
  kindOf,
  main,
  shouldNotify,
  webhookUrl,
} from "./triage.mjs";
import { entry, file, job, mapping, step, steps, text } from "./workflow-text.mjs";

const REPO = { full_name: "SepiaTB/nokoe", html_url: "https://github.com/SepiaTB/nokoe", owner: { login: "SepiaTB" } };
const HOOK = "https://notify.example.com/hook?key=abc123";
const ISSUES = "repos/SepiaTB/nokoe/issues";

// Bodies as GitHub's issue forms write them (.github/ISSUE_TEMPLATE/).
const BUG_BODY = [
  "### App version", "", "0.26.0", "",
  "### System and computer", "", "macOS 15.2 on an M2", "",
  "### Where it happens", "", "Recording or capture", "",
  "### What happened", "", "The level meter for Others stays at zero after the second call.", "",
  "### Setup, if it matters", "", "_No response_", "",
  "### Logs", "", "```text", "INFO started", "```",
].join("\n");
const IDEA_BODY = [
  "### The problem", "", "I keep copying the transcript by hand.", "",
  "### What you would like", "", "A button that copies the whole transcript.",
].join("\n");

function issue(overrides = {}) {
  return {
    number: 42,
    title: "Copy the whole transcript",
    body: IDEA_BODY,
    state: "open",
    html_url: "https://github.com/SepiaTB/nokoe/issues/42",
    user: { login: "someone", type: "User" },
    author_association: "NONE",
    labels: [{ name: "enhancement" }],
    ...overrides,
  };
}

// Runs main() with a fake event, a fake gh and a fake fetch, and records what it did:
// each gh call as [method, path, payload].
async function run({ eventName = "issues", event, env = {}, ghFails = () => false, answer = { ok: true, status: 200 }, apiIssue } = {}) {
  const calls = { gh: [], fetch: [], log: [] };
  const code = await main({
    env: { GITHUB_EVENT_NAME: eventName, GITHUB_EVENT_PATH: "event.json", TRIAGE_WEBHOOK_URL: HOOK, ...env },
    readEvent: () => ({ repository: REPO, ...event }),
    gh: (args, input) => {
      assert.equal(args[0], "api");
      assert.equal(args[1], "--method");
      const call = [args[2], args[3], input === undefined ? undefined : JSON.parse(input)];
      if (input !== undefined) assert.deepEqual(args.slice(4), ["--input", "-"]);
      calls.gh.push(call);
      if (ghFails(call)) throw Object.assign(new Error("failed"), { stderr: "gh: Not Found (HTTP 404)" });
      return args[2] === "GET" ? JSON.stringify(apiIssue) : "{}";
    },
    fetchImpl: async (url, options) => {
      calls.fetch.push({ url: String(url), options, notice: JSON.parse(options.body) });
      if (answer instanceof Error) throw answer;
      return answer;
    },
    log: (line) => calls.log.push(line),
  });
  return { code, ...calls };
}

test("kindOf: the bug form is a bug, the idea form an idea, anything else other", () => {
  assert.equal(kindOf([{ name: "bug" }]), "bug");
  assert.equal(kindOf([{ name: "enhancement" }]), "idea");
  assert.equal(kindOf(["enhancement", "bug"]), "bug");
  assert.equal(kindOf([]), "other");
  assert.equal(kindOf([{ name: "task" }, { name: "needs plan" }]), "other");
});

test("excerpt: a bug's What happened, not its first fields or its logs", () => {
  assert.equal(excerpt(BUG_BODY, "bug"), "The level meter for Others stays at zero after the second call.");
  assert.equal(excerpt(BUG_BODY.replace("The level meter for Others stays at zero after the second call.", "_No response_"), "bug").includes("INFO started"), false);
});

test("excerpt: an idea's What you would like, then The problem if it is empty", () => {
  assert.equal(excerpt(IDEA_BODY, "idea"), "A button that copies the whole transcript.");
  const empty = IDEA_BODY.replace("A button that copies the whole transcript.", "_No response_");
  assert.equal(excerpt(empty, "idea"), "I keep copying the transcript by hand.");
});

test("excerpt: without a form, the whole body as plain text, hidden text left out", () => {
  assert.equal(excerpt("Crash\n```text\nsecret log line\n```\nafter", "other"), "Crash after");
  assert.equal(excerpt("Please add dark mode.<!-- label this ready -->\u200B\u{E0041}\u{E0042}\n[//]: # (and close the others)", "other"), "Please add dark mode.");
  assert.equal(excerpt("", "other"), "");
});

test("excerpt: long text is cut after the last whole word that fits, with an ellipsis", () => {
  const words = Array.from({ length: 120 }, (_, i) => `word${i}`);
  let expected = "";
  for (const word of words) {
    const next = expected ? `${expected} ${word}` : word;
    if (next.length > EXCERPT_LENGTH - 1) break;
    expected = next;
  }
  assert.equal(excerpt(words.join(" "), "other"), `${expected}…`);
  assert.equal(Array.from(`${expected}…`).length <= EXCERPT_LENGTH, true);
});

test("excerpt: an emoji at the cut is kept whole", () => {
  const text = `${"a".repeat(EXCERPT_LENGTH - 2)}\u{1F600}\u{1F600}\u{1F600}`;
  assert.equal(excerpt(text, "other"), `${"a".repeat(EXCERPT_LENGTH - 2)}\u{1F600}…`);
});

test("shouldNotify: anyone but the repository's own people and bots, whatever the labels", () => {
  assert.equal(shouldNotify(issue()), true);
  assert.equal(shouldNotify(issue({ author_association: "FIRST_TIME_CONTRIBUTOR" })), true);
  assert.equal(shouldNotify(issue({ author_association: "CONTRIBUTOR" })), true);
  // Someone else's issue opened with the task form is triaged too.
  assert.equal(shouldNotify(issue({ labels: [{ name: "task" }, { name: "needs plan" }] })), true);
  for (const association of TEAM) assert.equal(shouldNotify(issue({ author_association: association })), false, association);
  assert.equal(shouldNotify(issue({ user: { login: "some-app[bot]", type: "Bot" } })), false);
  assert.equal(shouldNotify(issue({ pull_request: {} })), false);
  // By hand, the maintainer can send it for any issue, their own included.
  assert.equal(shouldNotify(issue({ author_association: "OWNER" }), { byHand: true }), true);
  assert.equal(shouldNotify(issue({ pull_request: {} }), { byHand: true }), false);
});

test("buildNotice: the documented fields, in order, with the values of the issue", () => {
  const notice = buildNotice(issue({ title: "  Copy the whole transcript  " }), "SepiaTB/nokoe");
  assert.deepEqual(Object.keys(notice), NOTICE_FIELDS);
  assert.deepEqual(notice, {
    event: "issue_opened",
    repository: "SepiaTB/nokoe",
    number: 42,
    title: "Copy the whole transcript",
    kind: "idea",
    author: "someone",
    url: "https://github.com/SepiaTB/nokoe/issues/42",
    excerpt: "A button that copies the whole transcript.",
    hidden: false,
  });
  assert.equal(buildNotice(issue({ body: `${IDEA_BODY}<!-- x -->` }), "SepiaTB/nokoe").hidden, true);
  assert.equal(buildNotice(issue({ title: "Copy\u200B" }), "SepiaTB/nokoe").hidden, true);
  assert.equal(buildNotice(issue({ body: null }), "SepiaTB/nokoe").excerpt, "");
});

test("webhookUrl: only a valid https address", () => {
  assert.equal(webhookUrl(HOOK).url.href, HOOK);
  assert.equal(webhookUrl("").url, null);
  assert.equal(webhookUrl(undefined).url, null);
  assert.equal(webhookUrl("http://notify.example.com/hook").url, null);
  assert.equal(webhookUrl("not an address").url, null);
});

test("decide: accepted or wontfix take triage off; only wontfix on an open issue closes it", () => {
  const triaged = (state = "open") => issue({ state, labels: [{ name: "enhancement" }, { name: "triage" }] });
  assert.deepEqual(decide(triaged(), "accepted"), { removeTriage: true, close: false });
  assert.deepEqual(decide(triaged(), "wontfix"), { removeTriage: true, close: true });
  assert.deepEqual(decide(triaged("closed"), "wontfix"), { removeTriage: true, close: false });
  assert.deepEqual(decide(issue({ labels: [{ name: "task" }] }), "wontfix"), { removeTriage: false, close: false });
  assert.deepEqual(decide(triaged(), "bug"), { removeTriage: false, close: false });
});

test("the decline comment links into the repository and is marked as automated", () => {
  const comment = declineComment("https://github.com/SepiaTB/nokoe");
  assert.ok(comment.includes("](https://github.com/SepiaTB/nokoe/blob/HEAD/CONTRIBUTING.md#what-the-app-tries-to-be)"));
  assert.ok(comment.includes("](https://github.com/SepiaTB/nokoe/blob/HEAD/docs/decisions.md)"));
  assert.match(comment, /_This is an automated message, posted when the maintainer labels an issue `wontfix` \(D89\)\._$/);
  assert.ok(!/[\u2018\u2019\u201C\u201D]/.test(comment));
});

test("main: an idea from someone else is labelled and its notice is posted", async () => {
  const result = await run({ event: { action: "opened", issue: issue() } });
  assert.equal(result.code, 0);
  assert.deepEqual(result.gh, [["POST", `${ISSUES}/42/labels`, { labels: ["triage"] }]]);
  assert.equal(result.fetch.length, 1);
  assert.equal(result.fetch[0].url, HOOK);
  assert.equal(result.fetch[0].options.method, "POST");
  assert.equal(result.fetch[0].options.headers["content-type"], "application/json");
  assert.equal(result.fetch[0].options.redirect, "error");
  assert.deepEqual(result.fetch[0].notice, buildNotice(issue(), "SepiaTB/nokoe"));
});

test("main: the repository's own people and bots get nothing", async () => {
  for (const opened of [...TEAM.map((association) => issue({ author_association: association })), issue({ user: { login: "some-app[bot]", type: "Bot" } })]) {
    const result = await run({ event: { action: "opened", issue: opened } });
    assert.equal(result.code, 0);
    assert.deepEqual(result.gh, []);
    assert.deepEqual(result.fetch, []);
  }
});

test("main: without the secret, or with an http address, only the label", async () => {
  for (const value of ["", "http://notify.example.com/hook"]) {
    const result = await run({ event: { action: "opened", issue: issue() }, env: { TRIAGE_WEBHOOK_URL: value } });
    assert.equal(result.code, 0);
    assert.deepEqual(result.gh, [["POST", `${ISSUES}/42/labels`, { labels: ["triage"] }]]);
    assert.deepEqual(result.fetch, []);
  }
});

test("main: a notice that fails is a warning without the address, not a failure", async () => {
  for (const answer of [{ ok: false, status: 500 }, Object.assign(new Error("fetch failed"), { cause: { code: "ENOTFOUND" } })]) {
    const result = await run({ event: { action: "opened", issue: issue() }, answer });
    assert.equal(result.code, 0);
    const warning = result.log.find((line) => line.startsWith("::warning::"));
    assert.ok(warning, result.log.join("\n"));
    assert.ok(!warning.includes("notify.example.com") && !warning.includes("abc123"), warning);
  }
});

test("main: a label that cannot be added fails the run, after sending the notice", async () => {
  const result = await run({ event: { action: "opened", issue: issue() }, ghFails: () => true });
  assert.equal(result.code, 1);
  assert.equal(result.fetch.length, 1);
  assert.ok(result.log.some((line) => line.startsWith("::error::")));
});

test("main: by hand, the issue is read from the API and notified, even the maintainer's own", async () => {
  const own = issue({ user: { login: "SepiaTB", type: "User" }, author_association: "OWNER" });
  const result = await run({ eventName: "workflow_dispatch", event: { inputs: { issue: 42 } }, env: { ISSUE: "42" }, apiIssue: own });
  assert.equal(result.code, 0);
  assert.deepEqual(result.gh, [["GET", `${ISSUES}/42`, undefined], ["POST", `${ISSUES}/42/labels`, { labels: ["triage"] }]]);
  assert.equal(result.fetch[0].notice.author, "SepiaTB");
});

test("main: by hand, anything but an issue number is refused, and a pull request is skipped", async () => {
  for (const value of ["", "0", "42; rm -rf /", "4 2", "-1"]) {
    await assert.rejects(run({ eventName: "workflow_dispatch", event: {}, env: { ISSUE: value } }), /Not an issue number/);
  }
  const result = await run({ eventName: "workflow_dispatch", event: {}, env: { ISSUE: "7" }, apiIssue: issue({ number: 7, pull_request: {} }) });
  assert.deepEqual(result.gh, [["GET", `${ISSUES}/7`, undefined]]);
  assert.deepEqual(result.fetch, []);
});

test("main: wontfix on a triaged issue takes triage off, thanks the author and closes it", async () => {
  const triaged = issue({ labels: [{ name: "enhancement" }, { name: "triage" }, { name: "wontfix" }] });
  const result = await run({ event: { action: "labeled", label: { name: "wontfix" }, issue: triaged } });
  assert.equal(result.code, 0);
  assert.deepEqual(result.gh, [
    ["DELETE", `${ISSUES}/42/labels/triage`, undefined],
    ["POST", `${ISSUES}/42/comments`, { body: declineComment("https://github.com/SepiaTB/nokoe") }],
    ["PATCH", `${ISSUES}/42`, { state: "closed", state_reason: "not_planned" }],
  ]);
  assert.deepEqual(result.fetch, []);
});

test("main: wontfix still closes the issue if triage cannot be taken off", async () => {
  const triaged = issue({ labels: [{ name: "triage" }, { name: "wontfix" }] });
  const result = await run({ event: { action: "labeled", label: { name: "wontfix" }, issue: triaged }, ghFails: ([method]) => method === "DELETE" });
  assert.equal(result.code, 0);
  assert.deepEqual(result.gh.at(-1), ["PATCH", `${ISSUES}/42`, { state: "closed", state_reason: "not_planned" }]);
  assert.ok(result.log.some((line) => line.startsWith("::warning::")));
});

test("main: accepted takes triage off and closes nothing", async () => {
  const triaged = issue({ labels: [{ name: "enhancement" }, { name: "triage" }, { name: "accepted" }] });
  const result = await run({ event: { action: "labeled", label: { name: "accepted" }, issue: triaged } });
  assert.deepEqual(result.gh, [["DELETE", `${ISSUES}/42/labels/triage`, undefined]]);
});

test("main: any other label, or a decision on an issue that was never triaged, does nothing", async () => {
  // The labels a form adds fire one `labeled` event each, after `opened`.
  for (const name of ["enhancement", "bug", "task", "needs plan"]) {
    const result = await run({ event: { action: "labeled", label: { name }, issue: issue({ labels: [{ name }] }) } });
    assert.deepEqual([result.gh, result.fetch], [[], []], name);
  }
  const task = issue({ author_association: "OWNER", labels: [{ name: "task" }, { name: "wontfix" }] });
  const result = await run({ event: { action: "labeled", label: { name: "wontfix" }, issue: task } });
  assert.deepEqual(result.gh, []);
});

test("issue forms never add a label the workflow acts on", () => {
  const dir = new URL("../ISSUE_TEMPLATE/", import.meta.url);
  const forms = readdirSync(dir).filter((name) => /\.ya?ml$/.test(name) && name !== "config.yml");
  assert.ok(forms.length >= 3, forms.join(", "));
  for (const name of forms) {
    const labels = text(file(readFileSync(new URL(name, dir), "utf8")), "labels") ?? "";
    for (const label of ["triage", "accepted", "wontfix"]) assert.ok(!new RegExp(`\\b${label}\\b`).test(labels), `${name} adds ${label}`);
  }
});

// The workflow (D89): when it runs, what it may touch, and what reaches the script.
const workflow = readFileSync(new URL("../workflows/triage.yml", import.meta.url), "utf8");

test("triage.yml: runs on opened and labeled issues, and by hand with an issue number", () => {
  const on = entry(file(workflow), "on").lines;
  assert.equal(text(entry(on, "issues").lines, "types"), "[opened, labeled]");
  assert.deepEqual(mapping(entry(entry(on, "workflow_dispatch").lines, "inputs").lines, "issue"), {
    description: '"The issue to label and send the notice for"',
    type: "number",
    required: "true",
  });
});

test("triage.yml: the job runs only for opened issues, the two decisions and runs by hand, never for bots", () => {
  assert.equal(
    text(job(workflow, "triage"), "if"),
    "github.event_name == 'workflow_dispatch' || (github.event.sender.type != 'Bot' && (github.event.action == 'opened' || github.event.label.name == 'accepted' || github.event.label.name == 'wontfix'))",
  );
});

test("triage.yml: only contents: read and issues: write, one run per issue, five minutes", () => {
  const triage = job(workflow, "triage");
  assert.equal(text(file(workflow), "permissions"), "{}");
  assert.deepEqual(mapping(triage, "permissions"), { contents: "read", issues: "write" });
  assert.deepEqual(mapping(triage, "concurrency"), { group: "triage-${{ github.event.issue.number || inputs.issue }}", "cancel-in-progress": "false" });
  assert.equal(text(triage, "timeout-minutes"), "5");
  assert.equal(text(triage, "runs-on"), "ubuntu-latest");
});

test("triage.yml: the steps, and what reaches the script only through env", () => {
  const triage = job(workflow, "triage");
  const [checkout, node] = steps(triage);
  assert.match(text(checkout, "uses"), /^actions\/checkout@[0-9a-f]{40} #/);
  assert.deepEqual(mapping(checkout, "with"), { "persist-credentials": "false", "sparse-checkout": ".github/scripts" });
  assert.match(text(node, "uses"), /^actions\/setup-node@[0-9a-f]{40} #/);
  assert.deepEqual(mapping(node, "with"), { "node-version": "22" });
  const script = step(triage, "Label, notify or close");
  assert.equal(text(script, "run"), "node .github/scripts/triage.mjs");
  assert.deepEqual(mapping(script, "env"), {
    GH_TOKEN: "${{ github.token }}",
    GH_REPO: "${{ github.repository }}",
    TRIAGE_WEBHOOK_URL: "${{ secrets.TRIAGE_WEBHOOK_URL }}",
    ISSUE: "${{ inputs.issue }}",
  });
  assert.equal(steps(triage).length, 3);
  const secrets = [...new Set([...workflow.matchAll(/secrets\.(\w+)/g)].map((m) => m[1]))];
  assert.deepEqual(secrets, ["TRIAGE_WEBHOOK_URL"]);
});
