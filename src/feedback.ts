/** Feedback through GitHub's issue forms, pre-filled in the URL. The app sends nothing. */
export const REPO_URL = "https://github.com/SepiaTB/nokoe";
/** Longest issue URL the app opens: GitHub answers 414 past its limit, and signing in carries the URL along. */
export const MAX_ISSUE_URL_LENGTH = 6000;

/** The bug form's text fields, by their ids in `.github/ISSUE_TEMPLATE/bug_report.yml`. */
export type BugReport = { version: string; system: string; setup: string; logs: string };

function issueUrl(template: string, fields: Record<string, string>): string {
  const params = new URLSearchParams({ template });
  for (const [id, value] of Object.entries(fields)) {
    if (value.trim()) params.set(id, value.trim());
  }
  return `${REPO_URL}/issues/new?${params}`;
}

/**
 * The bug form with the fields filled in. If the URL would pass MAX_ISSUE_URL_LENGTH, the
 * oldest log lines go first; then `setup` and `system` are shortened from the end, 50
 * characters at a time. What is sent is always part of what the user saw.
 */
export function bugReportUrl(report: BugReport): string {
  let lines = report.logs.trim() ? report.logs.trim().split("\n") : [];
  let { setup, system } = report;
  const build = () =>
    issueUrl("bug_report.yml", { version: report.version, system, setup, logs: lines.join("\n") });
  let url = build();
  while (url.length > MAX_ISSUE_URL_LENGTH && lines.length > 0) {
    lines = lines.slice(1);
    url = build();
  }
  while (url.length > MAX_ISSUE_URL_LENGTH && setup.length > 0) {
    setup = setup.slice(0, -50);
    url = build();
  }
  while (url.length > MAX_ISSUE_URL_LENGTH && system.length > 0) {
    system = system.slice(0, -50);
    url = build();
  }
  return url;
}

/** The idea form, empty. */
export function ideaUrl(): string {
  return issueUrl("feature_request.yml", {});
}
