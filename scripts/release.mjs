#!/usr/bin/env node
// Release desde tu Mac: comprueba la versión y el repositorio, pasa los tests,
// compila y sube a GitHub una release EN BORRADOR con el .dmg y la .app comprimida.
// Publicarla es un paso aparte, después de probar el .dmg. Ver
// docs/compilar-y-publicar.md.
//
//   npm run release -- 0.2.0            release de verdad (borrador en GitHub)
//   npm run release -- 0.2.0 --ensayo   todo menos subir; las comprobaciones que
//                                       fallen avisan en lugar de parar
//
// Necesita: Mac con Apple Silicon, gh con la sesión iniciada, el árbol limpio y la
// rama main subida a GitHub.

import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const dryRun = args.includes("--ensayo");
const version = args.find((a) => !a.startsWith("--"));
const tag = `v${version}`;
const bundle = join(root, "src-tauri/target/release/bundle");
const out = join(bundle, "publicar");

/** Ejecuta un comando. `capture` devuelve la salida en lugar de mostrarla. */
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

/** Una comprobación previa: en ensayo avisa y sigue; de verdad, para. */
function check(ok, message) {
  if (ok) return;
  if (!dryRun) fail(message);
  console.warn(`  ⚠ ${message} (en una release de verdad, esto pararía)`);
}

if (!version) fail("falta la versión. Uso: npm run release -- 0.2.0 [--ensayo]");
if (process.arch !== "arm64" || process.platform !== "darwin") fail("hace falta un Mac con Apple Silicon");

console.log(dryRun ? `Ensayo de la release ${tag} (no se sube nada)` : `Release ${tag}`);

step("Comprobaciones");
const versionCheck = run("node", ["scripts/version.mjs", "check", version], { capture: true });
check(versionCheck.ok, versionCheck.err.replace(/^Error: /, "") || "la versión no es correcta");
if (versionCheck.ok) console.log(`  ${versionCheck.out}`);

check(run("gh", ["auth", "status"], { capture: true }).ok, "gh no tiene la sesión iniciada (gh auth login)");
check(run("git", ["status", "--porcelain"], { capture: true }).out === "", "hay cambios sin commit");
check(
  run("git", ["rev-parse", "--abbrev-ref", "HEAD"], { capture: true }).out === "main",
  "no estás en la rama main",
);
run("git", ["fetch", "--quiet", "origin"], { capture: true });
const sha = run("git", ["rev-parse", "HEAD"], { capture: true }).out;
check(
  sha === run("git", ["rev-parse", "origin/main"], { capture: true }).out,
  "main no coincide con origin/main: haz git pull o git push primero",
);
check(
  !run("git", ["ls-remote", "--exit-code", "--tags", "origin", `refs/tags/${tag}`], { capture: true }).ok,
  `el tag ${tag} ya existe en GitHub`,
);
check(!run("gh", ["release", "view", tag], { capture: true }).ok, `ya hay una release ${tag} (quizá en borrador)`);

step("Tests de la interfaz");
if (!run("npx", ["tsc", "--noEmit"]).ok || !run("npm", ["test"]).ok) fail("fallan los tests de la interfaz");

step("Tests del núcleo");
if (!run("cargo", ["test"], { cwd: join(root, "src-tauri") }).ok) fail("fallan los tests del núcleo");

step("Compilar (.app y .dmg)");
// CI=true: el .dmg se genera sin abrir ventanas del Finder, igual que en GitHub.
if (!run("npm", ["run", "tauri", "build", "--", "--bundles", "app,dmg"], { env: { CI: "true" } }).ok) {
  fail("la compilación falló");
}

step("Reunir los ficheros");
const appVersion = run("node", ["-p", "require('./package.json').version"], { capture: true }).out;
const dmg = join(bundle, "dmg", `meeting-notes_${appVersion}_aarch64.dmg`);
if (!existsSync(dmg)) fail(`no se encuentra ${dmg}`);
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const files = [join(out, `meeting-notes_${appVersion}_aarch64.dmg`), join(out, `meeting-notes_${appVersion}_aarch64.app.zip`)];
cpSync(dmg, files[0]);
if (!run("ditto", ["-c", "-k", "--keepParent", join(bundle, "macos/meeting-notes.app"), files[1]]).ok) {
  fail("no se pudo comprimir la .app");
}
const notes = run("node", ["scripts/version.mjs", "notes", version], { capture: true });
const notesFile = join(out, "notas.md");
writeFileSync(notesFile, notes.ok ? notes.out : `(Falta la sección ${version} en CHANGELOG.md)`);
for (const f of files) console.log(`  ${f}`);

const create = ["release", "create", tag, ...files, "--draft", "--target", sha, "--title", `meeting-notes ${version}`, "--notes-file", notesFile];
if (dryRun) {
  step("Ensayo terminado: no se ha subido nada");
  console.log(`  Se habría ejecutado: gh ${create.map((a) => (a.includes(" ") ? `"${a}"` : a)).join(" ")}`);
  console.log(`  Puedes probar el .dmg: open "${files[0]}"`);
  process.exit(0);
}

step("Subir la release en borrador a GitHub");
const created = run("gh", create, { capture: true });
if (!created.ok) fail(`gh release create falló: ${created.err}`);
console.log(`  ${created.out}`);

console.log(`
✓ Release ${tag} creada en borrador. Siguientes pasos:
  1. Prueba el .dmg (está en ${out}) siguiendo docs/pruebas.md.
  2. Si va bien, publícala (crea el tag ${tag}):  gh release edit ${tag} --draft=false
     Si no, bórrala y repite tras arreglarlo:      gh release delete ${tag} --yes`);
