# In-app updates and download page

Analysis for a decision (December 5, 2026). Two of the user's notes that go together:

- an "update available" notice with a button to update, like in Handy;
- a simple page to download the installers.

## Short answer

Both are easy with Tauri and GitHub. They share one requirement: **each version's files must be downloadable without signing in**. Right now the repository is private, and the releases of a private repository can only be downloaded by people with access. So the first step is to decide where the downloads are published.

## Updates: Tauri's `updater` plugin

It's what Handy uses.

1. **Our own key to sign updates** (minisign, free). It has nothing to do with Apple's signing: it makes sure the app only installs updates from us.
   - The private key is stored in the Keychain of the Mac that publishes. If it's lost, installed versions can no longer update themselves and will have to be reinstalled by hand.
2. **When building** (`createUpdaterArtifacts`), Tauri also generates a signed `.app.tar.gz`.
3. **A `latest.json`** with the version, the notes and the link for each platform. The release script generates it and uploads it with everything else.
4. **In the app**, on launch and every few hours, it checks `latest.json`. If there's a new version, a notice appears ("Version 0.8.0 available · Update"): it downloads, installs and restarts.
   - It also works without Apple's signing. What the app downloads by itself doesn't get the macOS quarantine flag, so Gatekeeper only warns on the first install.
   - On Windows it works the same way, with the installer.

## Download page

A static page, with no server: name, one sentence, screenshots and one button per platform ("Download for Mac", "Download for Windows"). The buttons point to the latest version. It can be built from the README itself and published with GitHub Pages, which is free for public repositories.

## Where the downloads are published

| Option | Updates | Page | Code |
|---|---|---|---|
| **Public repository** (MIT license, already decided) | ✅ GitHub Releases | ✅ GitHub Pages | Public |
| **Public downloads-only repository** (for example, `meeting-notes-downloads`): releases, `latest.json` and the page; the code stays in the private one | ✅ | ✅ | Private |
| **Private, as now** | ❌ A GitHub token would have to be embedded in the app | ❌ Pages on a private repository needs a paid plan, and the downloads would still be closed | Private |
| Other hosting (Cloudflare, S3, a company server) | ✅ | ✅ | Private |

The second option gives updates and a page without opening the code, and later on it can move to the first one without changing anything in the app. The release script only changes the repository it uploads to.

**Effort:** small to medium. The plugin, the key, the `latest.json` in the release script, the notice in the window and the page.

**To decide:** who needs to be able to download it and, therefore, where it's published.

**Decided (December 5, D45):** this repository will be made public, with in-app updates and the page on GitHub Pages, once the app is more advanced and has had a security review. Until then it stays private and the page is developed locally.
