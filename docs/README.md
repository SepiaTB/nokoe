# Documentation

Everything about Nokoe, by who it is for. The documents are in English (D47); the READMEs and the landing page also come in Spanish and Catalan (D68).

## Using the app

| Document | Contents |
|---|---|
| [README](../README.md) ([es](../README.es.md), [ca](../README.ca.md)) | What the app does, installing it and first steps |
| [faq.md](faq.md) | Sharing the microphone with Teams, headphones, privacy, languages |
| [PRIVACY.md](../PRIVACY.md) | What the app does with your data: everything stays on your computer |
| [THIRD_PARTY.md](../THIRD_PARTY.md) | The libraries and models it uses, with their licenses |
| [CHANGELOG.md](../CHANGELOG.md) | What changed in each version |

## Contributing

| Document | Contents |
|---|---|
| [CONTRIBUTING.md](../CONTRIBUTING.md) | How to report a bug or propose a change, and what a pull request needs |
| [development.md](development.md) | Commands, code structure, tests, translations and conventions |
| [architecture.md](architecture.md) | Modules, threads, the window ↔ core contract and the data on disk |
| [building.md](building.md) | Building on each system, with the [macOS](building-macos.md) and [Windows](building-windows.md) guides |
| [releasing.md](releasing.md) | Versions during development, the GitHub workflows, the triage of new issues and Claude's draft plans, and publishing a release |
| [manual-testing.md](manual-testing.md) | What to try by hand, with real audio and the system's permissions |
| [SECURITY.md](../SECURITY.md) | How to report a security problem |
| [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) | How everyone taking part is expected to behave |
| [AGENTS.md](../AGENTS.md) | The rules for AI coding agents (Claude Code through [CLAUDE.md](../CLAUDE.md), Codex, Antigravity…) |
| [.claude/skills/](../.claude/skills/) | The workflows, as Claude Code skills any agent can follow: checks, docs, branches, versions, releases, and planning, implementing and reviewing backlog tasks |

## The project

| Document | Contents |
|---|---|
| [roadmap.md](roadmap.md) | Where the app stands and where it is going |
| [The backlog](https://github.com/SepiaTB/nokoe/issues?q=is%3Aissue+is%3Aopen+label%3Atask) | The tasks to do, as GitHub issues with a plan; `ready` ones can be taken by anyone, or by any AI (D77) |
| [decisions.md](decisions.md) | What was decided, why, and what was ruled out, numbered D1, D2… |
| [going-public.md](going-public.md) | The plan to open the repository: legal notes, what is ready and the steps on the day |
| [to-test.md](to-test.md) | What is built but still needs a real try |
| [renaming.md](renaming.md) | Every place the app's name lives, and what moves on the user's computer when it changes |
| [references.md](references.md) | Reference projects, models and articles |

## Research

The findings behind the decisions, in the order they came up.

| Document | Contents |
|---|---|
| [01-how-it-works.md](research/01-how-it-works.md) | How note takers work, the flow and the costs |
| [02-audio-capture.md](research/02-audio-capture.md) | System and microphone capture on macOS, Windows and Linux |
| [03-existing-solutions.md](research/03-existing-solutions.md) | Meetily, ownscribe and others: a comparison |
| [04-live-transcription.md](research/04-live-transcription.md) | Levels of "live" and transcription engines |
| [05-desktop-app.md](research/05-desktop-app.md) | Tauri, where the core lives and the contract |
| [06-podcast-test.md](research/06-podcast-test.md) | A podcast test: cuts, echo, language, voice separation and notes |
| [07-mobile.md](research/07-mobile.md) | A mobile app: what it would take, and importing audio instead |
| [08-windows.md](research/08-windows.md) | What was missing for the Windows version |
| [09-catalan-and-other-models.md](research/09-catalan-and-other-models.md) | Catalan and choosing the transcription model |
| [10-disk-space.md](research/10-disk-space.md) | How much space meetings take and cleanup options |
| [12-per-app-audio.md](research/12-per-app-audio.md) | Including or excluding apps from the system audio |
| [13-updates-and-downloads.md](research/13-updates-and-downloads.md) | In-app updates and the download page |
| [14-look-and-feel.md](research/14-look-and-feel.md) | Look and feel, with Handy as a reference |
| [15-security-review.md](research/15-security-review.md) | Security review before going public |
| [16-meeting-detection.md](research/16-meeting-detection.md) | Detecting that a call starts and ends from which app uses the microphone |
| [17-ideas-from-handy-and-forks.md](research/17-ideas-from-handy-and-forks.md) | How Handy builds for every system, and ideas from its forks |
| [18-naming.md](research/18-naming.md) | How the name was chosen, and every candidate checked |
| [19-mcp-server.md](research/19-mcp-server.md) | An MCP server so the user's own AI can read the meetings: the protocol, the library and the clients |

The screenshots of the READMEs and the landing page are in [images/](images/) (English), [images/es/](images/es/) and [images/ca/](images/ca/), made with `node scripts/screenshots.mjs`.
