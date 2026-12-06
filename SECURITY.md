# Security

## Reporting a vulnerability

Please do not report security problems in public issues. Use GitHub's private vulnerability reporting instead: the repository's **Security** tab → **Report a vulnerability**. Include what you found, how to reproduce it, and what an attacker could do with it.

You will get an answer within a week. Once it is fixed, the release notes say so, and you are credited if you want to be.

## What matters most here

The app handles recordings of meetings, so these are the areas where a problem would hurt most:

- **Meeting data** (audio, transcripts, notes), which stays in a folder on the user's computer. Anything that reads it from outside the app, or sends it somewhere the user did not choose, is a vulnerability.
- **The window and the core.** The window has a strict content security policy and only the permissions it uses; the core checks every path and id the window sends.
- **The AI connectors.** The transcript is untrusted text (anyone in a meeting, or in an imported video, can say anything), so the command-line connectors run with their tools turned off (Claude Code's and Codex's; Antigravity has no such option and denies the ones that need permission), without MCP servers or saved sessions, and API keys live in the system keychain.
- **Downloaded components.** The transcription models are pinned to fixed revisions and checked against their SHA-256; yt-dlp is checked against its release checksums.

The full review, with what was checked and what is still pending, is in [docs/research/15-security-review.md](docs/research/15-security-review.md).

## Supported versions

Only the latest release gets fixes.
