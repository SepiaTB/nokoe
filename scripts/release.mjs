#!/usr/bin/env node
// Release from your Mac: checks the version and the repository, runs the tests,
// builds and uploads a DRAFT release to GitHub with the .dmg and the zipped .app.
// Publishing it is a separate step, after testing the .dmg. See
// docs/releasing.md.
//
//   npm run release -- 0.2.0            real release (draft on GitHub)
//   npm run release -- 0.2.0 --dry-run   dry run: everything except uploading; failing
//                                       checks warn instead of stopping
//
// Needs: a Mac with Apple Silicon, gh logged in, a clean working tree and the
// main branch pushed to GitHub.

import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const dryRun = args.includes("--dry-run");
const version = args.find((a) => !a.startsWith("--"));
const tag = `v${version}`;
const bundle = join(root, "src-tauri/target/release/bundle");
const out = join(bundle, "publicar");

/** Runs a command. `capture` returns the output instead of showing it. */
function run(cmd, cmdArgs, { cwd = root, capture = false, env = {} } = {}) {
  const r = spawnSync(cmd, cmdArgs, {
    cwd,
    env: { ...process.env, ...env },
    encoding: "utf8",
    stdio: capture ? ["ignore", "pipe", "pipe"] : "inherit",
  });
  return { ok: r.status === 0, out: (r.stdout ?? "").trim(), err: (r.stderr ?? "").trim() };
}

function step(title) {
  console.log(`\n▸ ${title}`);
}

function fail(message) {
  console.error(`\n✗ ${message}`);
  process.exit(1);
}

/** A preliminary check: in a dry run it warns and continues; in a real release it stops. */
function check(ok, message) {
  if (ok) return;
  if (!dryRun) fail(message);
  console.warn(`  ⚠ ${message} (a real release would stop here)`);
}

if (!version) fail("missing version. Usage: npm run release -- 0.2.0 [--dry-run]");
if (process.arch !== "arm64" || process.platform !== "darwin") fail("a Mac with Apple Silicon is required");

console.log(dryRun ? `Dry run of release ${tag} (nothing is uploaded)` : `Release ${tag}`);

step("Checks");
const versionCheck = run("node", ["scripts/version.mjs", "check", version], { capture: true });
check(versionCheck.ok, versionCheck.err.replace(/^Error: /, "") || "the version is not correct");
if (versionCheck.ok) console.log(`  ${versionCheck.out}`);

check(run("gh", ["auth", "status"], { capture: true }).ok, "gh is not logged in (gh auth login)");
check(run("git", ["status", "--porcelain"], { capture: true }).out === "", "there are uncommitted changes");
check(
  run("git", ["rev-parse", "--abbrev-ref", "HEAD"], { capture: true }).out === "main",
  "you are not on the main branch",
);
run("git", ["fetch", "--quiet", "origin"], { capture: true });
const sha = run("git", ["rev-parse", "HEAD"], { capture: true }).out;
check(
  sha === run("git", ["rev-parse", "origin/main"], { capture: true }).out,
  "main does not match origin/main: run git pull or git push first",
);
check(
  !run("git", ["ls-remote", "--exit-code", "--tags", "origin", `refs/tags/${tag}`], { capture: true }).ok,
  `the tag ${tag} already exists on GitHub`,
);
check(!run("gh", ["release", "view", tag], { capture: true }).ok, `there is already a release ${tag} (maybe a draft)`);

step("UI tests");
if (!run("npx", ["tsc", "--noEmit"]).ok || !run("npm", ["test"]).ok) fail("the UI tests fail");

step("Core tests");
if (!run("cargo", ["test"], { cwd: join(root, "src-tauri") }).ok) fail("the core tests fail");

step("Build (.app and .dmg)");
// CI=true: the .dmg is created without opening Finder windows, as on GitHub.
// The binary keeps source paths for its panic messages, and on this Mac they start
// with the home folder, which has the user name. Map the home folder to "~" and this
// checkout to "." (the last match wins). Tauri still embeds the project's folder once,
// so public releases come from GitHub Actions (D74, S24).
const rustflags = [
  ...(process.env.CARGO_ENCODED_RUSTFLAGS?.split("\x1f") ?? process.env.RUSTFLAGS?.split(" ") ?? []),
  `--remap-path-prefix=${homedir()}=~`,
  `--remap-path-prefix=${root}=.`,
].filter(Boolean);
const buildEnv = { CI: "true", CARGO_ENCODED_RUSTFLAGS: rustflags.join("\x1f") };
if (!run("npm", ["run", "tauri", "build", "--", "--bundles", "app,dmg"], { env: buildEnv }).ok) {
  fail("the build failed");
}

step("Gather the files");
const appVersion = run("node", ["-p", "require('./package.json').version"], { capture: true }).out;
const dmg = join(bundle, "dmg", `Nokoe_${appVersion}_aarch64.dmg`);
if (!existsSync(dmg)) fail(`cannot find ${dmg}`);
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const files = [join(out, `Nokoe_${appVersion}_aarch64.dmg`), join(out, `Nokoe_${appVersion}_aarch64.app.zip`)];
cpSync(dmg, files[0]);
if (!run("ditto", ["-c", "-k", "--keepParent", join(bundle, "macos/Nokoe.app"), files[1]]).ok) {
  fail("could not zip the .app");
}
const notes = run("node", ["scripts/version.mjs", "notes", version], { capture: true });
const notesFile = join(out, "notes.md");
writeFileSync(notesFile, notes.ok ? notes.out : `(Missing section ${version} in CHANGELOG.md)`);
for (const f of files) console.log(`  ${f}`);

const create = ["release", "create", tag, ...files, "--draft", "--target", sha, "--title", `Nokoe ${version}`, "--notes-file", notesFile];
if (dryRun) {
  step("Dry run finished: nothing was uploaded");
  console.log(`  It would have run: gh ${create.map((a) => (a.includes(" ") ? `"${a}"` : a)).join(" ")}`);
  console.log(`  You can test the .dmg: open "${files[0]}"`);
  process.exit(0);
}

step("Upload the draft release to GitHub");
const created = run("gh", create, { capture: true });
if (!created.ok) fail(`gh release create failed: ${created.err}`);
console.log(`  ${created.out}`);

console.log(`
✓ Draft release ${tag} created. Next steps:
  1. Test the .dmg (it is in ${out}) following docs/manual-testing.md.
  2. If it works, publish it (this creates the tag ${tag}):  gh release edit ${tag} --draft=false
     If not, delete it and start again after fixing it:      gh release delete ${tag} --yes`);
