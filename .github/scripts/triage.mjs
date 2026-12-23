#!/usr/bin/env node
// Triage of issues (D89), run by .github/workflows/triage.yml:
//
// - An issue opened by someone who is not the repository's owner, a member or a
//   collaborator, and not by a bot: label it `triage` and POST a JSON notice to the
//   address in TRIAGE_WEBHOOK_URL. Without that secret, or if it is not https, only the
//   label.
// - Run by hand (workflow_dispatch) with an issue number: the same for that issue,
//   whoever opened it, to try the endpoint or to send a notice again.
// - `accepted` or `wontfix` added to an issue labelled `triage`: take `triage` off;
//   `wontfix` first thanks the author and closes the issue as not planned, so if either
//   fails the issue keeps `triage`, and adding the label again tries again.
//
// The issue's text comes from the event file or the API, never from a `${{ }}`
// expression, and reaches GitHub's REST API as JSON on stdin (`gh api --input -`, no
// shell). No AI here: opening an issue never spends tokens.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { hasHiddenText, plainText } from "./markdown.mjs";

export const TRIAGE = "triage";
export const DECISIONS = ["accepted", "wontfix"];
/** Who never gets triaged: the people who run the repository (`author_association`). */
export const TEAM = ["OWNER", "MEMBER", "COLLABORATOR"];
/** The excerpt in the notice: at most this many characters, "…" included. */
export const EXCERPT_LENGTH = 300;
export const WEBHOOK_TIMEOUT_MS = 10_000;
/** The most `gh` may answer. Node's own limit is 1 MiB, less than a list of the backlog's plans. */
const MAX_ANSWER = 64 * 1024 * 1024;
/** Who writes the comments of the repository's workflows (the job's own token). */
export const BOT = "github-actions[bot]";
/** The fields of the notice, in order (docs/releasing.md documents them). */
export const NOTICE_FIELDS = ["event", "repository", "number", "title", "kind", "author", "url", "excerpt", "hidden"];

/** The comment that closes an issue labelled `wontfix`, with links into the repository. */
export function declineComment(repositoryUrl) {
  return [
    `Thanks for taking the time to write this up. The maintainer has decided not to take it on, so this issue is closed as not planned. What Nokoe tries to be, and why some things stay out, is in [CONTRIBUTING.md](${repositoryUrl}/blob/HEAD/CONTRIBUTING.md#what-the-app-tries-to-be) and [docs/decisions.md](${repositoryUrl}/blob/HEAD/docs/decisions.md). You can still comment here, and you are welcome to open a new issue for anything else.`,
    "",
    "_This is an automated message, posted when the maintainer labels an issue `wontfix` (D89)._",
  ].join("\n");
}

// The form section the excerpt comes from, by kind; otherwise the whole body.
const MAIN_SECTIONS = { bug: ["What happened"], idea: ["What you would like", "The problem"] };

export function labelNames(labels = []) {
  return labels.map((label) => (typeof label === "string" ? label : label?.name)).filter(Boolean);
}

/** `bug` from the bug form, `idea` from the idea form (D83), `other` for anything else. */
export function kindOf(labels) {
  const names = labelNames(labels);
  if (names.includes("bug")) return "bug";
  if (names.includes("enhancement")) return "idea";
  return "other";
}

/** An issue form's `### Heading` sections, heading → text. */
export function formSections(body = "") {
  const sections = new Map();
  let heading = null;
  for (const line of body.split(/\r?\n/)) {
    const match = line.match(/^###[ \t]+(\S.*)$/);
    if (match) {
      heading = match[1].trimEnd();
      sections.set(heading, []);
    } else if (heading) {
      sections.get(heading).push(line);
    }
  }
  return new Map([...sections].map(([name, lines]) => [name, lines.join("\n").trim()]));
}

/** What the issue is about, in at most EXCERPT_LENGTH characters. */
export function excerpt(body = "", kind = "other") {
  const sections = formSections(body);
  let text = "";
  for (const heading of MAIN_SECTIONS[kind] ?? []) {
    text = plainText(sections.get(heading) ?? "");
    if (text) break;
  }
  if (!text) text = plainText(body);
  const chars = Array.from(text);
  if (chars.length <= EXCERPT_LENGTH) return text;
  let cut = chars.slice(0, EXCERPT_LENGTH - 1).join("");
  const space = cut.lastIndexOf(" ");
  if (space > cut.length * 0.8) cut = cut.slice(0, space);
  return `${cut.trimEnd()}…`;
}

/**
 * Whether an issue gets the label and the notice: not a pull request; and, unless the
 * maintainer asked by hand, not opened by a bot or by the repository's own people.
 */
export function shouldNotify(issue, { byHand = false } = {}) {
  if (issue.pull_request) return false;
  if (byHand) return true;
  if (issue.user?.type === "Bot") return false;
  return !TEAM.includes(issue.author_association);
}

/** The JSON the maintainer's endpoint receives. */
export function buildNotice(issue, repository) {
  const kind = kindOf(issue.labels);
  const body = issue.body ?? "";
  const title = (issue.title ?? "").trim();
  return {
    event: "issue_opened",
    repository,
    number: issue.number,
    title,
    kind,
    author: issue.user?.login ?? "",
    url: issue.html_url,
    excerpt: excerpt(body, kind),
    hidden: hasHiddenText(body) || hasHiddenText(title),
  };
}

/** The endpoint, if TRIAGE_WEBHOOK_URL is a valid https address; otherwise why not. */
export function webhookUrl(value) {
  if (!value?.trim()) return { url: null, reason: "TRIAGE_WEBHOOK_URL is not set: only the label" };
  let url;
  try {
    url = new URL(value.trim());
  } catch {
    return { url: null, reason: "TRIAGE_WEBHOOK_URL is not a valid address: only the label" };
  }
  if (url.protocol !== "https:") return { url: null, reason: "TRIAGE_WEBHOOK_URL is not https: only the label" };
  return { url, reason: null };
}

/** What the maintainer's label means for the issue: take `triage` off, and close it? */
export function decide(issue, label) {
  if (!DECISIONS.includes(label) || !labelNames(issue.labels).includes(TRIAGE)) {
    return { removeTriage: false, close: false };
  }
  return { removeTriage: true, close: label === "wontfix" && issue.state === "open" };
}

/** POSTs the notice. Returns null if it was delivered, otherwise why not (never the address). */
export async function postNotice(url, notice, fetchImpl = fetch) {
  try {
    const response = await fetchImpl(url, {
      method: "POST",
      headers: { "content-type": "application/json", "user-agent": "nokoe-triage" },
      body: JSON.stringify(notice),
      redirect: "error",
      signal: AbortSignal.timeout(WEBHOOK_TIMEOUT_MS),
    });
    return response.ok ? null : `the endpoint answered ${response.status}`;
  } catch (error) {
    return `it could not be sent (${error?.cause?.code ?? error?.name ?? "error"})`;
  }
}

/** Runs `gh` without a shell; `input` goes to its stdin. */
export function runGh(args, input) {
  return execFileSync("gh", args, { encoding: "utf8", input, maxBuffer: MAX_ANSWER, stdio: [input === undefined ? "ignore" : "pipe", "pipe", "pipe"] });
}

/** A REST call through `gh api`: the payload goes as JSON on stdin, the answer comes back parsed. */
export function api(gh, method, path, payload) {
  const args = ["api", "--method", method, path];
  if (payload !== undefined) args.push("--input", "-");
  const answer = gh(args, payload === undefined ? undefined : JSON.stringify(payload));
  return answer?.trim() ? JSON.parse(answer) : null;
}

/** Every item of a paged list: `gh api --paginate --slurp` answers with a list of pages. */
export function list(gh, path) {
  return JSON.parse(gh(["api", "--paginate", "--slurp", path])).flat();
}

function firstLine(error) {
  return String(error?.stderr || error?.message || error).trim().split("\n")[0];
}

/** Returns the exit code: 1 if the label could not be added, or an issue turned down could not be thanked and closed. */
export async function main({
  env = process.env,
  readEvent = (path) => JSON.parse(readFileSync(path, "utf8")),
  gh = runGh,
  fetchImpl = fetch,
  log = console.log,
} = {}) {
  const eventName = env.GITHUB_EVENT_NAME;
  const event = readEvent(env.GITHUB_EVENT_PATH);
  const repository = event.repository.full_name;
  const issues = `repos/${repository}/issues`;

  if (eventName === "issues" && event.action === "labeled") {
    const { issue } = event;
    const { removeTriage, close } = decide(issue, event.label?.name);
    if (!removeTriage) {
      log(`#${issue.number} is not labelled ${TRIAGE}, or the label is not a decision: nothing to do`);
      return 0;
    }
    if (close) {
      // `triage` stays until both are done: `decide` only acts on an issue that has it.
      try {
        const body = declineComment(event.repository.html_url);
        const comments = list(gh, `${issues}/${issue.number}/comments?per_page=100`);
        const thanked = comments.some((comment) => comment.user?.login === BOT && comment.body === body);
        if (!thanked) api(gh, "POST", `${issues}/${issue.number}/comments`, { body });
        api(gh, "PATCH", `${issues}/${issue.number}`, { state: "closed", state_reason: "not_planned" });
      } catch (error) {
        log(`::error::Could not thank and close #${issue.number}: ${firstLine(error)}. To try again, take the label off and add it again`);
        return 1;
      }
    }
    try {
      api(gh, "DELETE", `${issues}/${issue.number}/labels/${TRIAGE}`);
    } catch (error) {
      log(`::warning::Could not take ${TRIAGE} off #${issue.number}: ${firstLine(error)}`);
    }
    log(`#${issue.number}: ${TRIAGE} taken off${close ? ", thanked and closed as not planned" : ""}`);
    return 0;
  }

  let issue;
  let byHand = false;
  if (eventName === "workflow_dispatch") {
    const number = String(env.ISSUE ?? "").trim();
    if (!/^[1-9][0-9]*$/.test(number)) throw new Error(`Not an issue number: "${number}"`);
    issue = api(gh, "GET", `${issues}/${number}`);
    byHand = true;
  } else if (eventName === "issues" && event.action === "opened") {
    issue = event.issue;
  } else {
    log(`Nothing to do for ${eventName} ${event.action ?? ""}`.trim());
    return 0;
  }

  if (!shouldNotify(issue, { byHand })) {
    log(`#${issue.number}: a pull request, or opened by a bot or by the repository's own people: nothing to do`);
    return 0;
  }

  let status = 0;
  try {
    api(gh, "POST", `${issues}/${issue.number}/labels`, { labels: [TRIAGE] });
  } catch (error) {
    log(`::error::Could not label #${issue.number} ${TRIAGE}: ${firstLine(error)}`);
    status = 1;
  }

  const { url, reason } = webhookUrl(env.TRIAGE_WEBHOOK_URL);
  if (!url) {
    log(reason);
    return status;
  }
  const failure = await postNotice(url, buildNotice(issue, repository), fetchImpl);
  log(failure ? `::warning::The notice for #${issue.number} was not delivered: ${failure}` : `Notice sent for #${issue.number}`);
  return status;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = await main();
}
