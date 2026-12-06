# Going public

The plan to open the repository (D45), started on December 5, 2026. It collects what has to be decided, what is ready, and what to do on the day. It is not legal advice: for certainty on a specific risk, ask a lawyer.

## Legal: what protects whom

### The license already limits liability

The MIT license (D43, [LICENSE](../LICENSE)) gives the software "as is", without warranty, and says the authors are not liable for any claim or damages arising from its use. That is the standard protection of open source projects, and most rely on it alone. It covers, for example:

- someone whose API account runs up costs because they connected it to the app;
- someone who loses recordings or notes;
- an AI that writes something wrong in the notes.

It does not make anyone immune to a lawsuit, but it makes clear that whoever uses the app does so at their own risk.

### What is the user's responsibility, said clearly

Besides the license, the README and the app should say plainly who is responsible for what (the "Responsible use" section of the READMEs):

- **Recording consent.** Whether people must be told, or must agree, before a call is recorded depends on the country: some only need one party's consent, others need everyone's. The app records what the user decides to record; telling the others and asking for consent is the user's job.
- **AI costs and terms.** The notes go to the AI service the user configures, with their own account, costs and terms. The app sends text only when notes are on, and the user chooses the service.
- **Downloaded content.** Importing from a URL uses yt-dlp; the app already says that downloading content is the user's responsibility under each site's terms.

### Names of other products

Mentioning Claude, Teams, YouTube, Zoom or Whisper to say what the app works with is fine (descriptive use). Their logos should not be used, and nothing should suggest that those companies endorse the app.

### Dependencies

Checked on December 5 (`cargo metadata` and `package-lock.json`):

- **No GPL or AGPL** code in the app.
- **MPL-2.0** in a few libraries used as they are: `symphonia` (audio decoding), `cssparser`, `selectors` and `dtoa-short` (through Tauri's HTML parsing), and `option-ext`. The MPL only asks that changes to those files be shared, and that their license be noted; their source is public on crates.io. `lightningcss` is MPL too, but only a build tool and not in the app.
- **Everything else** is MIT, Apache-2.0, BSD, ISC, Zlib, Unicode or similar permissive licenses.
- [THIRD_PARTY.md](../THIRD_PARTY.md) lists them, with the models.

### Models and tools downloaded at runtime

The app does not include them: it downloads them from their sources when the user asks.

| What | Source | License |
|---|---|---|
| Parakeet TDT 0.6B v3 (NVIDIA), ONNX by istupakov | Hugging Face | CC-BY-4.0: needs attribution, given in About and in THIRD_PARTY.md |
| Silero VAD | GitHub (snakers4) | MIT |
| pyannote segmentation 3.0 | pyannote-rs releases | MIT |
| WeSpeaker CAM++ (VoxCeleb) | pyannote-rs releases | CC-BY-4.0, following VoxCeleb (WeSpeaker's docs; its Hugging Face card says Apache-2.0): attribution in About and THIRD_PARTY.md |
| Whisper (ggml) | Hugging Face (ggerganov) | MIT |
| yt-dlp | GitHub releases | Unlicense |

### Privacy

[PRIVACY.md](../PRIVACY.md) says what the app does with data: everything stays on the computer, nothing is collected by the authors, and only the transcript text goes to the AI service the user chooses, when notes are on.

## Checklist

**Waiting for the user:**

- [x] The name: **Nokoe** (D72), renamed in 0.21.0, and the repository to `SepiaTB/nokoe`. GitHub Pages changes on the day ([renaming.md](renaming.md), section 4).
- [x] nokoe.app, registered at Cloudflare and serving the landing page through GitHub Pages.
- [x] The logo (D73), with the social preview image in `docs/images/social.png`.
- [x] The authors' email addresses out of the history, and the history published as a new repository, without the old pull requests (D68).

**Ready or in progress:**

- [x] License (MIT), code of conduct, CONTRIBUTING with the fork and pull request flow, SECURITY, issue and pull request templates (D67, D74).
- [x] English for code, docs and commits; READMEs and landing in English, Spanish and Catalan (D47, D48, D68).
- [x] Security review, with the audits rerun on December 5 (no vulnerabilities, no leaks).
- [x] Build and release workflows for macOS, Windows and Linux, ready to run (D65).
- [x] "Responsible use" in the READMEs, PRIVACY.md and THIRD_PARTY.md.
- [x] Nothing from local tests in the files, the history or the PR descriptions (D68).
- [x] Decided (D68): the personal account, Discussions off, README and landing in English, Spanish and Catalan.
- [x] The landing page updated to what the app does in 0.20.0, with responsible use and links to the privacy, license and third-party notes; its download buttons light up for Mac, Windows and Linux when the latest release has their files (`npm run landing`, to review). In English at the root, with Spanish (`/es/`) and Catalan (`/ca/`) pages and a switch in the header (D68).

**Before the day (the user):**

- Register nokoe.app.
- In GitHub → Settings → Emails, tick "Keep my email addresses private" and "Block command line pushes that expose my email". Commits then carry the no-reply address, which this repository already uses (D74), and a push with the personal address is refused.

**On the day (in this order).** The repository went public on December 6, 2026; ✅ marks what is done.

1. ✅ The audits, run again the same day: no vulnerabilities and no leaks (S14–S29 in the [security review](research/15-security-review.md)).
2. ✅ One last commit: the READMEs and the Windows guide no longer say the repository is private, and the tests run on every push and pull request (D23). Left for the Pages step: the `CI_ON_PUSH` gate in `pages.yml`, and the landing page's `og:image` and links as absolute `https://nokoe.app/…` addresses.
3. ✅ The repository is public.
4. Repository settings:
   - ✅ the description and the topics; the website `https://nokoe.app` once the page is published;
   - ✅ the social preview image, `docs/images/social.png`, uploaded by hand (the API cannot);
   - ✅ Features: Issues on; the wiki, Discussions and Projects off (D68);
   - ✅ Pull Requests: merge commits and squash merging, both titled with the pull request's title; rebase merging off; "Automatically delete head branches" and "Always suggest updating pull request branches" (D74);
   - ✅ the `main` ruleset for the default branch, with "Repository admin" allowed to bypass it: no deleting, no force pushes, a pull request with 1 approval, and the status checks "UI (types, Vitest and build)" and "Core (cargo test)" from GitHub Actions (D74);
   - ✅ Code security: private vulnerability reporting, secret scanning with push protection, and Dependabot alerts and security updates;
   - ✅ Actions: approval for first-time contributors, read-only workflow permissions, and actions must be pinned by commit (S15).
5. ✅ When each workflow runs (D75): tests on every push and pull request, Build on every pull request and push to `main` that touches code, Release on a version tag, Pages when the landing page changes. The first Build: macOS and Linux fine; Windows failed in ONNX Runtime's build script and was fixed ([releasing.md](releasing.md#the-first-build-on-github)).
6. ✅ The first public release, 0.24.0: the tag built every system on GitHub Actions (D75), the user tested the `.dmg`, and it was published as a regular release (D79), with downloads for macOS, Windows and Linux.
7. ✅ GitHub Pages: built by the Pages workflow, custom domain `nokoe.app` (DNS at Cloudflare, "DNS only": four A and four AAAA records to GitHub Pages and `www` as a CNAME to `sepiatb.github.io`), and the domain verified in the account settings with a TXT record. Then "Enforce HTTPS" once GitHub has the certificate, and the website in the About (D45).
8. Ask a contributor to try the flow: a fork, a branch and a pull request (D74). When someone is available.
9. ✅ The old private repository, `nokoe-backup`, deleted by the user once the public one was checked.
