// The download button and its menu (download-menu.js and download.js), on the pages as
// they are.
import { readFileSync } from "node:fs";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FILES, latestRelease, mainFile, releaseFiles, showDownloads, start, visitorOs, wireMenu } from "./download-menu.js";

const PAGES = { en: "landing/index.html", es: "landing/es/index.html", ca: "landing/ca/index.html" };
const API = "https://api.github.com/repos/SepiaTB/nokoe/releases?per_page=5";
const LATEST = "https://github.com/SepiaTB/nokoe/releases/latest";
const RELEASE_PAGE = "https://github.com/SepiaTB/nokoe/releases/tag/v0.26.0";
const BASE = "https://github.com/SepiaTB/nokoe/releases/download/v0.26.0/";
const url = (name) => BASE + name;
const asset = (name) => ({ name, browser_download_url: url(name) });
// The updater's files come first, so a match on anything but the name's ending picks them.
const UPDATER = ["Nokoe_0.26.0_x64-setup.exe.sig", "Nokoe_0.26.0_amd64.AppImage.sig", "Nokoe_0.26.0_amd64.deb.sig", "Nokoe_0.26.0_aarch64.app.tar.gz", "Nokoe_0.26.0_aarch64.app.tar.gz.sig", "latest.json"];
const FILES_0_26 = ["Nokoe_0.26.0_aarch64.app.zip", "Nokoe_0.26.0_aarch64.dmg", "Nokoe_0.26.0_amd64.AppImage", "Nokoe_0.26.0_amd64.deb", "Nokoe_0.26.0_x64-setup.exe"];
const release = (names) => ({ tag_name: "v0.26.0", draft: false, html_url: RELEASE_PAGE, assets: names.map(asset) });
const FULL = release([...UPDATER, ...FILES_0_26]);
const answer = (body, ok = true) => vi.fn(async () => ({ ok, json: async () => body }));

/** Puts a page's hero (the download button and the version line) in the document. */
function loadPage(lang) {
  const page = new DOMParser().parseFromString(readFileSync(PAGES[lang], "utf8"), "text/html");
  document.documentElement.lang = page.documentElement.lang;
  document.body.innerHTML = page.querySelector(".hero").outerHTML;
}

const $ = (id) => document.getElementById(id);
const menuLinks = () => [...document.querySelectorAll('#download-menu [role="menuitem"]')];
const focused = () => document.activeElement.textContent;
/** Clicking a link would make jsdom try to navigate: record the click instead. */
function recordClicks() {
  const clicked = [];
  for (const link of menuLinks()) {
    link.addEventListener("click", (e) => {
      e.preventDefault();
      clicked.push(link.textContent);
    });
  }
  return clicked;
}

describe("the release's files", () => {
  it("each system gets its own file and never the updater's", () => {
    expect(releaseFiles(FULL)).toEqual({
      mac: url("Nokoe_0.26.0_aarch64.dmg"),
      windows: url("Nokoe_0.26.0_x64-setup.exe"),
      appimage: url("Nokoe_0.26.0_amd64.AppImage"),
      deb: url("Nokoe_0.26.0_amd64.deb"),
    });
    expect(releaseFiles(release(UPDATER))).toEqual({});
    expect(releaseFiles(null)).toEqual({});
  });

  it("Linux gets the AppImage, or the .deb without it", () => {
    expect(mainFile(releaseFiles(FULL), "linux")).toBe("appimage");
    expect(mainFile(releaseFiles(release(["Nokoe_0.26.0_amd64.deb"])), "linux")).toBe("deb");
    expect(mainFile(releaseFiles(release(["Nokoe_0.26.0_amd64.deb"])), "windows")).toBeNull();
  });

  it("the latest release is the first that is not a draft, from GitHub's API", async () => {
    const draft = { ...FULL, tag_name: "v0.27.0", draft: true };
    const fetchRelease = answer([draft, FULL]);
    expect((await latestRelease(fetchRelease)).tag_name).toBe("v0.26.0");
    expect(fetchRelease).toHaveBeenCalledWith(API);
    expect(await latestRelease(answer({ message: "API rate limit exceeded" }, false))).toBeNull();
  });
});

describe("the visitor's system", () => {
  it.each([
    [{ userAgentData: { platform: "Windows" }, platform: "Win32", userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64)" }, "windows"],
    [{ platform: "Win32", userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0" }, "windows"],
    [{ platform: "Linux x86_64", userAgent: "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0" }, "linux"],
    [{ platform: "Linux x86_64", userAgent: "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36" }, "linux"],
    // Chrome on ChromeOS, with its client hints.
    [{ userAgentData: { platform: "Chrome OS" }, platform: "Linux x86_64", userAgent: "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36" }, "linux"],
    [{ userAgentData: { platform: "macOS" }, platform: "MacIntel", userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)" }, "mac"],
    [{ platform: "Linux aarch64", userAgent: "Mozilla/5.0 (Android 14; Mobile; rv:133.0) Gecko/133.0 Firefox/133.0" }, "mac"],
    [{ userAgentData: { platform: "Android" }, platform: "Linux armv8l", userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8)" }, "mac"],
    [{ platform: "iPhone", userAgent: "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X)" }, "mac"],
    [{}, "mac"],
  ])("%j is %s", (nav, os) => {
    expect(visitorOs(nav)).toBe(os);
  });
});

describe("the download button", () => {
  beforeEach(() => loadPage("en"));

  it("without a release the page names the visitor's system and keeps its link to the latest release's page", () => {
    showDownloads(document, null, "windows");
    expect($("download-main").getAttribute("href")).toBe(LATEST);
    expect($("download-label").textContent).toBe("Download for Windows");
    expect($("download-main").querySelector("svg")).toBeNull();
    expect($("download-more").hidden).toBe(true);
    expect(document.querySelector(".download").classList.contains("has-menu")).toBe(false);
    expect($("version").textContent).toBe("Free and open source (MIT) · Windows 10 or 11, 64-bit");
  });

  it("a release with none of the four files only adds the version to that", () => {
    showDownloads(document, release(["Nokoe_0.26.0_aarch64.app.zip", "latest.json"]), "windows");
    expect($("download-main").getAttribute("href")).toBe(LATEST);
    expect($("download-label").textContent).toBe("Download for Windows");
    expect($("download-more").hidden).toBe(true);
    expect($("version").textContent).toBe("Version 0.26.0 · Free and open source (MIT) · Windows 10 or 11, 64-bit");
  });

  it("a Windows visitor gets the installer, and the menu has every file", () => {
    showDownloads(document, FULL, "windows");
    expect($("download-main").getAttribute("href")).toBe(url("Nokoe_0.26.0_x64-setup.exe"));
    expect($("download-label").textContent).toBe("Download for Windows");
    expect($("download-main").querySelector("svg")).toBeNull();
    expect($("version").textContent).toBe("Version 0.26.0 · Free and open source (MIT) · Windows 10 or 11, 64-bit");
    expect($("download-more").hidden).toBe(false);
    // The main button's right corners square off to join the arrow.
    expect(document.querySelector(".download").classList.contains("has-menu")).toBe(true);
    expect(menuLinks().map((a) => a.getAttribute("href"))).toEqual([
      url("Nokoe_0.26.0_aarch64.dmg"),
      url("Nokoe_0.26.0_x64-setup.exe"),
      url("Nokoe_0.26.0_amd64.AppImage"),
      url("Nokoe_0.26.0_amd64.deb"),
      RELEASE_PAGE,
    ]);
  });

  it("a Linux visitor gets the AppImage", () => {
    showDownloads(document, FULL, "linux");
    expect($("download-main").getAttribute("href")).toBe(url("Nokoe_0.26.0_amd64.AppImage"));
    expect($("download-main").querySelector("svg")).toBeNull();
  });

  it("a Mac visitor keeps the Apple icon", () => {
    showDownloads(document, FULL, "mac");
    expect($("download-main").getAttribute("href")).toBe(url("Nokoe_0.26.0_aarch64.dmg"));
    expect($("download-main").querySelector("svg")).not.toBeNull();
  });

  it("a Mac visitor with no .dmg in the release keeps the release's page, and the menu has the rest", () => {
    showDownloads(document, release(["Nokoe_0.26.0_x64-setup.exe", "Nokoe_0.26.0_amd64.deb"]), "mac");
    expect($("download-main").getAttribute("href")).toBe(LATEST);
    expect($("download-label").textContent).toBe("Download for Mac");
    expect(menuLinks().map((a) => a.textContent)).toEqual(["Windows · installer (.exe)", "Linux · Debian, Ubuntu (.deb)", "All downloads on GitHub"]);
  });

  it("a system the release has no file for gets the Mac, and the menu only what there is", () => {
    showDownloads(document, release(["Nokoe_0.26.0_aarch64.dmg"]), "linux");
    expect($("download-main").getAttribute("href")).toBe(url("Nokoe_0.26.0_aarch64.dmg"));
    expect($("download-label").textContent).toBe("Download for Mac");
    expect($("download-main").querySelector("svg")).not.toBeNull();
    expect($("requirements").textContent).toBe("Mac with Apple Silicon and macOS 14.6 or later");
    expect(menuLinks().map((a) => a.textContent)).toEqual(["Mac · Apple Silicon (.dmg)", "All downloads on GitHub"]);
  });

  it("a release with files for neither the visitor's system nor the Mac leaves the button as it is", () => {
    const before = $("download-main").outerHTML;
    showDownloads(document, release(["Nokoe_0.26.0_amd64.deb"]), "windows");
    expect($("download-main").outerHTML).toBe(before);
    expect(menuLinks().map((a) => a.textContent)).toEqual(["Linux · Debian, Ubuntu (.deb)", "All downloads on GitHub"]);
  });

  it("only addresses on GitHub go into the page's links", () => {
    const odd = release(["Nokoe_0.26.0_x64-setup.exe"]);
    odd.html_url = "javascript:alert(1)";
    odd.assets.unshift({ name: "Nokoe_0.26.0_aarch64.dmg", browser_download_url: "javascript:alert(1)" });
    odd.assets.push({ name: "Nokoe_0.26.0_amd64.deb", browser_download_url: "http://github.com/SepiaTB/nokoe/releases/download/v0.26.0/Nokoe_0.26.0_amd64.deb" });
    expect(releaseFiles(odd)).toEqual({ windows: url("Nokoe_0.26.0_x64-setup.exe") });
    showDownloads(document, odd, "mac");
    expect($("download-main").getAttribute("href")).toBe(LATEST);
    expect(menuLinks().map((a) => a.getAttribute("href"))).toEqual([url("Nokoe_0.26.0_x64-setup.exe"), LATEST]);
  });
});

describe("the three pages", () => {
  it.each([
    ["en", "mac", "Download for Mac", "Version 0.26.0 · Free and open source (MIT) · Mac with Apple Silicon and macOS 14.6 or later"],
    ["en", "windows", "Download for Windows", "Version 0.26.0 · Free and open source (MIT) · Windows 10 or 11, 64-bit"],
    ["en", "linux", "Download for Linux", "Version 0.26.0 · Free and open source (MIT) · Linux, 64-bit, experimental"],
    ["es", "mac", "Descargar para Mac", "Versión 0.26.0 · Gratis y de código abierto (MIT) · Mac con Apple Silicon y macOS 14.6 o posterior"],
    ["es", "windows", "Descargar para Windows", "Versión 0.26.0 · Gratis y de código abierto (MIT) · Windows 10 u 11, de 64 bits"],
    ["es", "linux", "Descargar para Linux", "Versión 0.26.0 · Gratis y de código abierto (MIT) · Linux de 64 bits, experimental"],
    ["ca", "mac", "Baixa per a Mac", "Versió 0.26.0 · Gratuïta i de codi obert (MIT) · Mac amb Apple Silicon i macOS 14.6 o posterior"],
    ["ca", "windows", "Baixa per a Windows", "Versió 0.26.0 · Gratuïta i de codi obert (MIT) · Windows 10 o 11, de 64 bits"],
    ["ca", "linux", "Baixa per a Linux", "Versió 0.26.0 · Gratuïta i de codi obert (MIT) · Linux de 64 bits, experimental"],
  ])("the %s page for %s says %s", (lang, os, label, version) => {
    loadPage(lang);
    showDownloads(document, FULL, os);
    expect($("download-label").textContent).toBe(label);
    expect($("version").textContent).toBe(version);
  });

  it.each([
    ["en", "windows", "Download for Windows", "Free and open source (MIT) · Windows 10 or 11, 64-bit"],
    ["en", "linux", "Download for Linux", "Free and open source (MIT) · Linux, 64-bit, experimental"],
    ["es", "windows", "Descargar para Windows", "Gratis y de código abierto (MIT) · Windows 10 u 11, de 64 bits"],
    ["es", "linux", "Descargar para Linux", "Gratis y de código abierto (MIT) · Linux de 64 bits, experimental"],
    ["ca", "windows", "Baixa per a Windows", "Gratuïta i de codi obert (MIT) · Windows 10 o 11, de 64 bits"],
    ["ca", "linux", "Baixa per a Linux", "Gratuïta i de codi obert (MIT) · Linux de 64 bits, experimental"],
  ])("the %s page for %s, without a release, says %s", (lang, os, label, version) => {
    loadPage(lang);
    showDownloads(document, null, os);
    expect($("download-label").textContent).toBe(label);
    expect($("version").textContent).toBe(version);
    expect($("download-main").getAttribute("href")).toBe(LATEST);
  });

  it.each(["en", "es", "ca"])("the %s page for a Mac, without a release, stays as it is", (lang) => {
    loadPage(lang);
    const before = document.body.innerHTML;
    showDownloads(document, null, "mac");
    expect(document.body.innerHTML).toBe(before);
  });

  it.each([
    ["en", "Other downloads", "Windows · installer (.exe)", "All downloads on GitHub"],
    ["es", "Otras descargas", "Windows · instalador (.exe)", "Todas las descargas en GitHub"],
    ["ca", "Altres baixades", "Windows · instal·lador (.exe)", "Totes les baixades a GitHub"],
  ])("the %s page's arrow and menu, before the release arrives", (lang, arrowLabel, windows, all) => {
    loadPage(lang);
    const arrow = $("download-more");
    expect(arrow.hidden).toBe(true);
    expect(arrow.getAttribute("aria-label")).toBe(arrowLabel);
    expect(arrow.getAttribute("aria-haspopup")).toBe("menu");
    expect(arrow.getAttribute("aria-expanded")).toBe("false");
    expect(arrow.getAttribute("aria-controls")).toBe("download-menu");
    expect($("download-menu").hidden).toBe(true);
    expect($("download-menu").getAttribute("role")).toBe("menu");
    expect($("download-main").getAttribute("href")).toBe(LATEST);
    // The order and the ids come from FILES, not from a copy.
    expect(menuLinks().map((a) => a.dataset.file)).toEqual([...FILES.map((f) => f.id), "all"]);
    expect(menuLinks().map((a) => a.textContent)).toEqual(["Mac · Apple Silicon (.dmg)", windows, "Linux · AppImage", "Linux · Debian, Ubuntu (.deb)", all]);
    expect(menuLinks().every((a) => a.getAttribute("tabindex") === "-1")).toBe(true);
  });
});

describe("the menu", () => {
  beforeEach(() => {
    loadPage("en");
    showDownloads(document, FULL, "mac");
    wireMenu(document);
  });

  it("opens on its first item, moves with the arrows, Home and End, and closes with Escape", async () => {
    const user = userEvent.setup();
    const button = $("download-more");
    await user.click(button);
    expect($("download-menu").hidden).toBe(false);
    expect(button.getAttribute("aria-expanded")).toBe("true");
    expect(focused()).toBe("Mac · Apple Silicon (.dmg)");
    await user.keyboard("{ArrowDown}");
    expect(focused()).toBe("Windows · installer (.exe)");
    await user.keyboard("{End}");
    expect(focused()).toBe("All downloads on GitHub");
    await user.keyboard("{ArrowDown}");
    expect(focused()).toBe("Mac · Apple Silicon (.dmg)");
    await user.keyboard("{ArrowUp}");
    expect(focused()).toBe("All downloads on GitHub");
    await user.keyboard("{Home}");
    expect(focused()).toBe("Mac · Apple Silicon (.dmg)");
    await user.keyboard("{Escape}");
    expect($("download-menu").hidden).toBe(true);
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(button);
    await user.keyboard("{ArrowUp}");
    expect(focused()).toBe("All downloads on GitHub");
  });

  it.each([["{Enter}"], [" "], ["{ArrowDown}"]])("%s on the arrow opens the menu on its first item", async (key) => {
    const user = userEvent.setup();
    $("download-more").focus();
    await user.keyboard(key);
    expect($("download-menu").hidden).toBe(false);
    expect(focused()).toBe("Mac · Apple Silicon (.dmg)");
  });

  it.each(["{Enter>5/}", "{ >5/}"])("%s held on the arrow opens the menu and none of its items", async (held) => {
    const user = userEvent.setup();
    const clicked = recordClicks();
    $("download-more").focus();
    await user.keyboard(held);
    expect(clicked).toEqual([]);
    expect($("download-menu").hidden).toBe(false);
    expect(focused()).toBe("Mac · Apple Silicon (.dmg)");
  });

  it("Space or a click on an item opens its link and closes the menu", async () => {
    const user = userEvent.setup();
    const clicked = recordClicks();
    await user.click($("download-more"));
    await user.keyboard("{ArrowDown}");
    await user.keyboard(" ");
    expect(clicked).toEqual(["Windows · installer (.exe)"]);
    expect($("download-menu").hidden).toBe(true);
    await user.click($("download-more"));
    await user.click(menuLinks()[2]);
    expect(clicked).toEqual(["Windows · installer (.exe)", "Linux · AppImage"]);
    expect($("download-menu").hidden).toBe(true);
  });

  it.each([
    ["a click", (user) => user.click(menuLinks()[1])],
    ["Enter", (user) => user.keyboard("{ArrowDown}{Enter}")],
    ["Space", (user) => user.keyboard("{ArrowDown} ")],
    // The repeats of a held key reach the arrow, which has the focus by then.
    ["Enter, held", (user) => user.keyboard("{ArrowDown}{Enter>5/}")],
    ["Space, held", (user) => user.keyboard("{ArrowDown}{ >5/}")],
  ])("after opening an item with %s, the focus goes back to the arrow", async (_, openItem) => {
    const user = userEvent.setup();
    const clicked = recordClicks();
    await user.click($("download-more"));
    await openItem(user);
    expect(clicked).toEqual(["Windows · installer (.exe)"]);
    expect($("download-menu").hidden).toBe(true);
    expect($("download-more").getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe($("download-more"));
  });

  it("closes with Tab, with a click outside and with a second click on the arrow", async () => {
    const user = userEvent.setup();
    const button = $("download-more");
    await user.click(button);
    await user.tab();
    expect($("download-menu").hidden).toBe(true);
    await user.click(button);
    await user.click(document.body);
    expect($("download-menu").hidden).toBe(true);
    // The focus stays where the person clicked.
    expect(document.activeElement).not.toBe(button);
    // The main button is outside the menu too: a click on it starts its download.
    $("download-main").addEventListener("click", (e) => e.preventDefault());
    await user.click(button);
    await user.click($("download-main"));
    expect($("download-menu").hidden).toBe(true);
    await user.click(button);
    await user.click(button);
    expect($("download-menu").hidden).toBe(true);
    expect(button.getAttribute("aria-expanded")).toBe("false");
  });
});

describe("what the pages run", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    vi.resetModules();
  });

  it("start asks GitHub, offers the visitor's system and wires the menu", async () => {
    loadPage("en");
    const fetchRelease = answer([FULL]);
    await start(document, { platform: "Linux x86_64", userAgent: "Mozilla/5.0 (X11; Linux x86_64)" }, fetchRelease);
    expect(fetchRelease).toHaveBeenCalledWith(API);
    expect($("download-label").textContent).toBe("Download for Linux");
    await userEvent.setup().click($("download-more"));
    expect($("download-menu").hidden).toBe(false);
  });

  it.each([
    ["there is no network", vi.fn(async () => Promise.reject(new TypeError("Failed to fetch")))],
    ["the API's rate limit is reached", answer({ message: "API rate limit exceeded" }, false)],
    ["the answer is not a list", answer({ message: "Moved Permanently" })],
    ["there are no releases", answer([])],
  ])("start names the visitor's system when %s", async (_, fetchRelease) => {
    loadPage("en");
    await start(document, { platform: "Win32" }, fetchRelease);
    expect($("download-label").textContent).toBe("Download for Windows");
    expect($("requirements").textContent).toBe("Windows 10 or 11, 64-bit");
    expect($("download-main").getAttribute("href")).toBe(LATEST);
    expect($("download-more").hidden).toBe(true);
  });

  it.each([
    ["a phone", { platform: "iPhone", userAgent: "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X)" }],
    ["an unknown system", {}],
  ])("start leaves the page on the Mac for %s when GitHub fails", async (_, nav) => {
    loadPage("en");
    const before = document.body.innerHTML;
    await start(document, nav, answer(null, false));
    expect(document.body.innerHTML).toBe(before);
  });

  it("start does not fail on a release it cannot read, and the button keeps its link", async () => {
    loadPage("en");
    // A file without a name: GitHub never sends one.
    const started = start(document, { platform: "Win32" }, answer([{ assets: [{}] }]));
    await expect(started).resolves.toBeUndefined();
    expect($("download-main").getAttribute("href")).toBe(LATEST);
    expect($("download-more").hidden).toBe(true);
  });

  it("start does not name a system before it knows the release has a file for it", async () => {
    loadPage("en");
    const labels = [];
    const observer = new MutationObserver(() => labels.push($("download-label").textContent));
    observer.observe($("download-label"), { childList: true });
    let respond;
    const fetchRelease = () => new Promise((resolve) => (respond = resolve));
    const started = start(document, { platform: "Win32" }, fetchRelease);
    // A turn of the event loop, so a label set before the answer is seen.
    await new Promise((resolve) => setTimeout(resolve));
    respond({ ok: true, json: async () => [release(["Nokoe_0.26.0_aarch64.dmg"])] });
    await started;
    observer.disconnect();
    expect(labels).not.toContain("Download for Windows");
    expect($("download-label").textContent).toBe("Download for Mac");
    expect($("download-main").getAttribute("href")).toBe(url("Nokoe_0.26.0_aarch64.dmg"));
  });

  it("download.js runs start with the page's document, navigator and fetch", async () => {
    loadPage("en");
    const fetchRelease = answer([FULL]);
    vi.stubGlobal("fetch", fetchRelease);
    vi.spyOn(navigator, "platform", "get").mockReturnValue("Linux x86_64");
    await import("./download.js");
    await vi.waitFor(() => expect($("download-label").textContent).toBe("Download for Linux"));
    expect(fetchRelease).toHaveBeenCalledWith(API);
    await userEvent.setup().click($("download-more"));
    expect($("download-menu").hidden).toBe(false);
  });
});
