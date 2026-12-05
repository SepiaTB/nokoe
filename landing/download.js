// The download buttons point at the latest published release's files: the .dmg for
// Mac, the -setup.exe for Windows and the AppImage (or .deb) for Linux, which the
// release workflow builds (D65). A system with no file in the release keeps "coming
// soon". The visitor's system goes first. If GitHub does not answer (for example,
// while the repository is private), the buttons stay as they are.
const REPO = "SepiaTB/meeting-notes";

const FILES = {
  mac: { match: (name) => name.endsWith(".dmg"), label: "Download for Mac" },
  windows: { match: (name) => name.endsWith("-setup.exe"), label: "Download for Windows" },
  linux: {
    match: (name) => name.endsWith(".AppImage") || name.endsWith(".deb"),
    label: "Download for Linux",
  },
};

/** The visitor's system, as far as the browser says. */
function visitorOs() {
  const platform = (navigator.userAgentData?.platform || navigator.platform || navigator.userAgent).toLowerCase();
  if (platform.includes("win")) return "windows";
  if (platform.includes("linux") && !platform.includes("android")) return "linux";
  return "mac";
}

async function latestRelease() {
  const response = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=5`);
  if (!response.ok) return null;
  const releases = await response.json();
  return releases.find((r) => !r.draft) ?? null;
}

function show(release) {
  const assets = release?.assets ?? [];
  for (const [os, file] of Object.entries(FILES)) {
    const button = document.getElementById(`download-${os}`);
    // An AppImage runs on more distributions than a .deb, so it goes first.
    const asset =
      assets.find((a) => os === "linux" && a.name.endsWith(".AppImage")) ?? assets.find((a) => file.match(a.name));
    if (!button || !asset) continue;
    button.href = asset.browser_download_url;
    button.classList.remove("disabled");
    button.removeAttribute("aria-disabled");
    if (os !== "mac") button.textContent = file.label;
  }
  // The visitor's system, if it has a download, becomes the main button and goes first.
  const own = document.getElementById(`download-${visitorOs()}`);
  if (own && !own.classList.contains("disabled")) {
    document.querySelectorAll(".downloads .button").forEach((b) => b.classList.remove("primary"));
    own.classList.add("primary");
    own.parentElement.prepend(own);
  }
  if (release) {
    const version = document.getElementById("version");
    version.textContent = `Version ${release.tag_name.replace(/^v/, "")} · ${version.textContent}`;
  }
}

latestRelease().then(show).catch(() => undefined);
