// Enlace directo al .dmg de la última release y su versión. Si GitHub no responde
// (por ejemplo, mientras el repositorio es privado), se queda el enlace a Releases.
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
    version.textContent = `Versión ${release.tag_name.replace(/^v/, "")} · ${version.textContent}`;
  })
  .catch(() => undefined);
