// Renders the Nokoe logo (D73) from logo.html with headless Chrome:
//
//   node scripts/logo/render.mjs
//
// writes src-tauri/icons/app-icon.png (1024, then `npx tauri icon` makes every app
// icon from it), src-tauri/icons/tray-template.png (menu bar), src/assets/icon.png
// (the window), docs/images/icon.png (READMEs and the landing page) and
// docs/images/social.png (GitHub's social preview). It needs Google Chrome and the
// network, for the fonts. Another Chrome: CHROME=/path/to/binary.
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const CHROME = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
const page = pathToFileURL(join(here, "logo.html")).href;

/** One screenshot of the page in a mode, at its own size, scaled to `out` pixels if given. */
function render(mode, [width, height], file, out) {
  const profile = mkdtempSync(join(tmpdir(), "logo-"));
  try {
    execFileSync(CHROME, [
      "--headless=new", "--disable-gpu", "--hide-scrollbars", `--user-data-dir=${profile}`,
      "--default-background-color=00000000", "--virtual-time-budget=8000",
      `--window-size=${width},${height}`, `--screenshot=${file}`, `${page}?mode=${mode}`,
    ], { stdio: "ignore" });
  } finally {
    rmSync(profile, { recursive: true, force: true });
  }
  if (out) execFileSync("sips", ["-Z", String(out), file], { stdio: "ignore" });
  console.log(file.replace(root + "/", ""));
}

render("app", [1024, 1024], join(root, "src-tauri/icons/app-icon.png"));
render("tray", [88, 88], join(root, "src-tauri/icons/tray-template.png"), 44);
render("flat", [1024, 1024], join(root, "src/assets/icon.png"), 128);
render("flat", [1024, 1024], join(root, "docs/images/icon.png"), 256);
render("social", [1280, 640], join(root, "docs/images/social.png"));
