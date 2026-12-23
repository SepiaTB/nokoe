// The pages that show the app's screenshots (D68, D92): the three landing pages and the
// three READMEs. Every image they show exists, each feature shows its screenshot, and the
// Spanish and Catalan ones stay in step with the English one.
import { existsSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

// Each page and the address it is served at. vite.config.mjs serves docs/images/ at the
// root, so "./ask-light.png" on /es/ is docs/images/es/ask-light.png.
const PAGES = { "landing/index.html": "/", "landing/es/index.html": "/es/", "landing/ca/index.html": "/ca/" };
// The rows of "What it does", in order, by the screenshot each one shows.
const ROWS = ["recording", "ai", "import", "ask"];
// The screenshots this task adds, in each page's folder.
const NEW_SHOTS = ["ai", "import", "ask"];

const parse = (file) => new DOMParser().parseFromString(readFileSync(file, "utf8"), "text/html");
/** The names the app gives Settings and meeting detection in a language. */
function appNames(language) {
  const texts = JSON.parse(readFileSync(`src/i18n/locales/${language}.json`, "utf8"));
  return { settings: texts.nav.settings, detection: texts.settings.detection.title };
}
/** The item of "And also" about meeting detection, and the name Settings has in the page's language. */
function detectionItem(file) {
  const page = parse(file);
  const { settings, detection } = appNames(page.documentElement.lang);
  const item = [...page.querySelectorAll("#features .more li")].find((li) => li.textContent.includes(detection));
  expect(item, `an item that names "${detection}" in ${file}`).toBeDefined();
  return { text: item.textContent, settings };
}
const images = (page) =>
  [...page.querySelectorAll("img[src], source[srcset]")].map((el) => el.getAttribute("src") ?? el.getAttribute("srcset"));

describe("the landing pages", () => {
  it.each(Object.entries(PAGES))("every image %s shows exists", (file, path) => {
    const local = images(parse(file)).filter((src) => !/^https?:/.test(src));
    expect(local.length).toBeGreaterThan(10);
    for (const src of local) {
      const served = new URL(src, `https://nokoe.app${path}`).pathname;
      expect(existsSync(`docs/images${served}`), `${src} in ${file}`).toBe(true);
    }
  });

  it.each(Object.values(PAGES))("the new screenshots are in docs/images%s, light and dark", (path) => {
    for (const shot of NEW_SHOTS) {
      for (const scheme of ["light", "dark"]) {
        const file = `docs/images${path}${shot}-${scheme}.png`;
        expect(existsSync(file), file).toBe(true);
      }
    }
  });

  it.each(Object.keys(PAGES))("%s has a row with its screenshot for each feature, then the list", (file) => {
    const page = parse(file);
    const rows = [...page.querySelectorAll("#features .feature")];
    expect(rows.map((row) => [row.querySelector("source").getAttribute("srcset"), row.querySelector("img").getAttribute("src")])).toEqual(
      ROWS.map((shot) => [`./${shot}-dark.png`, `./${shot}-light.png`]),
    );
    for (const row of rows) {
      expect(row.querySelector(".feature-text h3").textContent.trim()).not.toBe("");
      expect(row.querySelector(".feature-text p").textContent.trim()).not.toBe("");
      expect(row.querySelector("img").getAttribute("alt")).not.toBe("");
    }
    expect(page.querySelectorAll("#features .more li")).toHaveLength(6);
    expect(page.querySelector("#features .grid")).toBeNull();
    expect(page.querySelector(".shots")).toBeNull();
  });

  // Meeting detection is off until the person turns it on, so the page says where.
  it.each(Object.keys(PAGES))("%s says meeting detection is turned on in Settings, with the app's names", (file) => {
    const { text, settings } = detectionItem(file);
    expect(text).toContain(settings);
  });

  // The page offers the Linux download too, and on Linux Settings has no meeting detection.
  // What stops is the recording: "Teams starts using the microphone, and stops" says otherwise.
  it.each([
    ["landing/index.html", "On Mac and Windows.", "the recording stops on its own"],
    ["landing/es/index.html", "En Mac y Windows.", "la grabación se para sola"],
    ["landing/ca/index.html", "En Mac i Windows.", "la gravació s'atura sola"],
  ])("%s says which systems have meeting detection, and that the recording stops on its own", (file, systems, stops) => {
    const { text } = detectionItem(file);
    expect(text).toContain(systems);
    expect(text).toContain(stops);
  });

  it("the three pages show the same images in the same order, with texts in their language", () => {
    const shape = (file) => {
      const page = parse(file);
      return {
        images: images(page).map((src) => src.split("/").pop()),
        alts: [...page.querySelectorAll("#features img")].map((img) => img.getAttribute("alt")),
        headings: [...page.querySelectorAll("#features h3")].map((h) => h.textContent),
      };
    };
    const [english, ...others] = Object.keys(PAGES).map(shape);
    for (const other of others) {
      expect(other.images).toEqual(english.images);
      other.alts.forEach((alt, i) => expect(alt).not.toBe(english.alts[i]));
      other.headings.forEach((heading, i) => expect(heading).not.toBe(english.headings[i]));
    }
  });
});

// The three READMEs (D68, D92): the same sections and screenshots, each in its language.
const READMES = {
  "README.md": {
    language: "en",
    folder: "docs/images/",
    section: "What it does",
    headings: ["🎙️ Who says what, as it is said", "📝 Notes from the AI you already use", "🔗 Videos and podcasts from a link", "💬 Ask the meeting", "And also"],
  },
  "README.es.md": {
    language: "es",
    folder: "docs/images/es/",
    section: "Qué hace",
    headings: ["🎙️ Quién dice qué, mientras se dice", "📝 Notas con la IA que ya usas", "🔗 Vídeos y podcasts desde un enlace", "💬 Pregúntale a la reunión", "Y además"],
  },
  "README.ca.md": {
    language: "ca",
    folder: "docs/images/ca/",
    section: "Què fa",
    headings: ["🎙️ Qui diu què, mentre es diu", "📝 Notes amb la IA que ja fas servir", "🔗 Vídeos i podcasts des d'un enllaç", "💬 Pregunta-li a la reunió", "I a més"],
  },
};
// The README's screenshots, in order: the big one, the three highlights, the setup.
const README_SHOTS = ["meeting", "recording", "import", "ask", "setup"];
// The "And also" items, by their emoji, in order.
const ALSO = ["🔒", "🔁", "🔔", "🗒️", "📱", "🗂️", "🤖", "🌍"];

// As LF: git on Windows (core.autocrlf) checks the READMEs out with CRLF line endings, and
// the checks below match whole lines.
const readme = (file) => readFileSync(file, "utf8").replace(/\r\n/g, "\n");
const shownIn = (file) => [...readme(file).matchAll(/(?:src|srcset)="(docs\/images\/[^"]+)"/g)].map((m) => m[1]);
/** The README's "What it does" section, from its heading to the next "## ". */
function whatItDoes(file) {
  const text = readme(file);
  const start = text.indexOf(`\n## ${READMES[file].section}\n`);
  expect(start, `"## ${READMES[file].section}" in ${file}`).toBeGreaterThan(0);
  return text.slice(start, text.indexOf("\n## ", start + 1));
}
/** Each screenshot of a part of a README: [dark srcset, light src, alt]. */
const pictures = (text) =>
  [...text.matchAll(/<source media="\(prefers-color-scheme: dark\)" srcset="([^"]+)">\s*<img src="([^"]+)" width="\d+" alt="([^"]*)">/g)].map((m) => m.slice(1));

describe("the READMEs", () => {
  it.each(Object.keys(READMES))("every image %s shows exists", (file) => {
    const shown = shownIn(file);
    expect(shown.length).toBeGreaterThan(5);
    for (const path of shown) expect(existsSync(path), `${path} in ${file}`).toBe(true);
  });

  it.each(Object.entries(READMES))("%s shows its language's screenshots, dark and light, each with a text", (file, { folder }) => {
    const shots = pictures(readme(file));
    expect(shots.map(([dark, light]) => [dark, light])).toEqual(
      README_SHOTS.map((shot) => [`${folder}${shot}-dark.png`, `${folder}${shot}-light.png`]),
    );
    for (const [, , alt] of shots) expect(alt).not.toBe("");
  });

  it.each(Object.entries(READMES))("%s opens What it does with the four highlights, then the list", (file, { headings }) => {
    const section = whatItDoes(file);
    expect([...section.matchAll(/^### (.+)$/gm)].map((m) => m[1])).toEqual(headings);
    const also = section.slice(section.indexOf(`### ${headings[4]}`));
    expect([...also.matchAll(/^- (\S+) \*\*/gm)].map((m) => m[1])).toEqual(ALSO);
    expect(pictures(section).map(([, light]) => light.split("/").pop())).toEqual(["recording-light.png", "import-light.png", "ask-light.png"]);
  });

  it.each(Object.entries(READMES))("%s says meeting detection is turned on in Settings, with the app's names", (file, { language }) => {
    const { settings, detection } = appNames(language);
    const item = whatItDoes(file).split("\n").find((line) => line.startsWith("- 🔔"));
    expect(item).toContain(detection);
    expect(item).toContain(settings);
  });

  it("the Spanish and Catalan READMEs translate the screenshots' texts", () => {
    const [english, ...others] = Object.keys(READMES).map((file) => pictures(readme(file)).map(([, , alt]) => alt));
    for (const other of others) other.forEach((alt, i) => expect(alt).not.toBe(english[i]));
  });
});
