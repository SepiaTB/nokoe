// The download button (D45, D65): one main button for the visitor's system, and an
// arrow that opens a menu with every file of the latest published release. The page
// links the main button to the latest release's page, which is what stays without
// JavaScript or when GitHub does not answer (no network, or its API rate limit): the
// arrow only shows once the release's files are known. download.js calls `start`; this
// module only exports, so landing/download-menu.test.js can run it with Vitest.

export const REPO = "SepiaTB/nokoe";

/** The page is in English, Spanish or Catalan (D68): its lang attribute picks the texts. */
export const TEXTS = {
  en: {
    mac: "Download for Mac",
    windows: "Download for Windows",
    linux: "Download for Linux",
    version: "Version",
    requirements: {
      mac: "Mac with Apple Silicon and macOS 14.6 or later",
      windows: "Windows 10 or 11, 64-bit",
      linux: "Linux, 64-bit, experimental",
    },
  },
  es: {
    mac: "Descargar para Mac",
    windows: "Descargar para Windows",
    linux: "Descargar para Linux",
    version: "Versión",
    requirements: {
      mac: "Mac con Apple Silicon y macOS 14.6 o posterior",
      windows: "Windows 10 u 11, de 64 bits",
      linux: "Linux de 64 bits, experimental",
    },
  },
  ca: {
    mac: "Baixa per a Mac",
    windows: "Baixa per a Windows",
    linux: "Baixa per a Linux",
    version: "Versió",
    requirements: {
      mac: "Mac amb Apple Silicon i macOS 14.6 o posterior",
      windows: "Windows 10 o 11, de 64 bits",
      linux: "Linux de 64 bits, experimental",
    },
  },
};

/** The files the release workflow builds (D65), in the menu's order. They are matched by
 * how their names end, so the updater's `.sig` files, `latest.json` and the zipped `.app`
 * are never offered. Each one's `data-file` in the pages is its `id`. */
export const FILES = [
  { id: "mac", os: "mac", match: (name) => name.endsWith(".dmg") },
  { id: "windows", os: "windows", match: (name) => name.endsWith("-setup.exe") },
  { id: "appimage", os: "linux", match: (name) => name.endsWith(".AppImage") },
  { id: "deb", os: "linux", match: (name) => name.endsWith(".deb") },
];

/** The latest release that is not a draft, or null. */
export async function latestRelease(fetchRelease) {
  const response = await fetchRelease(`https://api.github.com/repos/${REPO}/releases?per_page=5`);
  if (!response.ok) return null;
  const releases = await response.json();
  return releases.find((r) => !r.draft) ?? null;
}

/** Only addresses on GitHub go into the page's links. GitHub's API gives nothing else for
 * this repository's releases; anything else (a `javascript:` address, say) counts as
 * missing, so the page keeps its own link. */
const onGitHub = (url) => typeof url === "string" && url.startsWith("https://github.com/");

/** The download address of each file of `release`, by `FILES` id; a file it lacks is left out. */
export function releaseFiles(release) {
  const assets = release?.assets ?? [];
  const files = {};
  for (const file of FILES) {
    const asset = assets.find((a) => file.match(a.name));
    if (asset && onGitHub(asset.browser_download_url)) files[file.id] = asset.browser_download_url;
  }
  return files;
}

/** The visitor's system, as far as the browser says. Phones and tablets get the Mac, the
 * system the app is used on every day, as does anything else it cannot tell. ChromeOS
 * gets Linux, since its Linux environment runs the AppImage and the .deb: its
 * `navigator.platform` says Linux, and Chrome's client hints say "Chrome OS". */
export function visitorOs(nav) {
  const agent = (nav.userAgent ?? "").toLowerCase();
  if (/android|iphone|ipad|ipod/.test(agent)) return "mac";
  const platform = (nav.userAgentData?.platform || nav.platform || agent).toLowerCase();
  if (platform.includes("win")) return "windows";
  if (/linux|chrom(e|ium) ?os/.test(platform)) return "linux";
  return "mac";
}

/** The `FILES` id the main button offers on `os`, or null: on Linux, the AppImage before
 * the .deb, since it runs on more distributions. */
export function mainFile(files, os) {
  const ids = os === "linux" ? ["appimage", "deb"] : [os];
  return ids.find((id) => files[id]) ?? null;
}

/** Points the main button at the visitor's file, fills the menu and shows the arrow.
 * Without a release, or without a file in it, the page stays as it is. */
export function showDownloads(doc, release, os) {
  const texts = TEXTS[doc.documentElement.lang] ?? TEXTS.en;
  if (release?.tag_name) {
    doc.getElementById("version").prepend(`${texts.version} ${release.tag_name.replace(/^v/, "")} · `);
  }
  const files = releaseFiles(release);
  if (!Object.keys(files).length) return;

  // The visitor's system, or the Mac if the release has nothing for it.
  const shown = mainFile(files, os) ? os : "mac";
  const id = mainFile(files, shown);
  if (id) {
    const main = doc.getElementById("download-main");
    main.href = files[id];
    doc.getElementById("download-label").textContent = texts[shown];
    if (shown !== "mac") main.querySelector("svg")?.remove();
    doc.getElementById("requirements").textContent = texts.requirements[shown];
  }

  for (const item of doc.querySelectorAll("#download-menu [data-file]")) {
    const file = item.dataset.file;
    if (file === "all") {
      if (onGitHub(release.html_url)) item.href = release.html_url;
    } else if (files[file]) item.href = files[file];
    else item.parentElement.remove();
  }
  doc.getElementById("download-more").hidden = false;
  doc.querySelector(".download").classList.add("has-menu");
}

/** The menu's keyboard and mouse, as in the WAI-ARIA menu button pattern: Enter, Space or
 * the down arrow opens it on its first item, the up arrow on its last; the arrows, Home
 * and End move; Enter, Space or a click opens an item's link and closes the menu, going
 * back to the button; so does Escape, without opening anything; Tab or a click outside
 * closes it. */
export function wireMenu(doc) {
  const button = doc.getElementById("download-more");
  const menu = doc.getElementById("download-menu");
  if (!button || !menu) return;
  const items = () => [...menu.querySelectorAll('[role="menuitem"]')];
  const isOpen = () => !menu.hidden;
  /** A repeat of an Enter or Space still held from opening the menu or an item. The focus has
   * moved since, so it would act on what has it now: open the first item, in WebKit, or the
   * menu again. */
  const isHeld = (e) => e.repeat && (e.key === "Enter" || e.key === " ");

  function open(focus) {
    menu.hidden = false;
    button.setAttribute("aria-expanded", "true");
    const list = items();
    (focus === "last" ? list[list.length - 1] : list[0])?.focus();
  }

  function close(returnFocus) {
    if (!isOpen()) return;
    menu.hidden = true;
    button.setAttribute("aria-expanded", "false");
    if (returnFocus) button.focus();
  }

  button.addEventListener("click", () => (isOpen() ? close(false) : open("first")));
  button.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      open(e.key === "ArrowUp" ? "last" : "first");
    } else if (e.key === "Escape") {
      close(true);
    } else if (isHeld(e)) {
      e.preventDefault();
    }
  });
  menu.addEventListener("keydown", (e) => {
    const list = items();
    const index = list.indexOf(doc.activeElement);
    const moves = {
      ArrowDown: (index + 1) % list.length,
      ArrowUp: (index - 1 + list.length) % list.length,
      Home: 0,
      End: list.length - 1,
    };
    if (e.key in moves) {
      e.preventDefault();
      list[moves[e.key]].focus();
    } else if (isHeld(e)) {
      e.preventDefault();
    } else if (e.key === " ") {
      // A link opens with Enter on its own, but not with Space.
      e.preventDefault();
      doc.activeElement.click();
    } else if (e.key === "Escape") {
      e.preventDefault();
      close(true);
    } else if (e.key === "Tab") {
      close(false);
    }
  });
  menu.addEventListener("click", (e) => {
    // A download does not leave the page: without this, the focus would fall to the body.
    if (e.target.closest('[role="menuitem"]')) close(true);
  });
  doc.addEventListener("click", (e) => {
    if (!button.contains(e.target) && !menu.contains(e.target)) close(false);
  });
}

/** What download.js runs on each page: the menu's keys, then the latest release's files. */
export function start(doc, nav, fetchRelease) {
  wireMenu(doc);
  return latestRelease(fetchRelease)
    .then((release) => showDownloads(doc, release, visitorOs(nav)))
    .catch(() => undefined);
}
