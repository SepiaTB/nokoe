// Direct link to the latest release's .dmg, plus its version. If GitHub doesn't respond
// (for example, while the repository is private), the link to Releases stays.
const REPO = "SepiaTB/meeting-notes";

async function latestRelease() {
  const response = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=5`);
  if (!response.ok) return null;
  const releases = await response.json();
  return releases.find((r) => !r.draft) ?? null;
}

latestRelease()
  .then((release) => {
    const dmg = release?.assets?.find((a) => a.name.endsWith(".dmg"));
    if (!release || !dmg) return;
    document.getElementById("descarga-mac").href = dmg.browser_download_url;
    const version = document.getElementById("version");
    version.textContent = `Version ${release.tag_name.replace(/^v/, "")} · ${version.textContent}`;
  })
  .catch(() => undefined);
