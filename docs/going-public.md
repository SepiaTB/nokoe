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

Besides the license, the README and the app should say plainly who is responsible for what (drafts in the "Responsible use" section of the READMEs):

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
| WeSpeaker CAM++ (VoxCeleb) | pyannote-rs releases | To verify before going public |
| Whisper (ggml) | Hugging Face (ggerganov) | MIT |
| yt-dlp | GitHub releases | Unlicense |

### Privacy

[PRIVACY.md](../PRIVACY.md) says what the app does with data: everything stays on the computer, nothing is collected by the authors, and only the transcript text goes to the AI service the user chooses, when notes are on.

## Checklist

**Waiting for the user:**

- [x] The name: **Nokoe** (D72), renamed in 0.21.0, and the repository to `SepiaTB/nokoe`. GitHub Pages changes on the day ([renaming.md](renaming.md), section 4).
- [ ] Registering nokoe.app (and .dev or .io if wanted): available on December 5.
- [x] The logo (D73), with the social preview image in `docs/images/social.png`.
- [ ] The authors' email addresses out of the history (D68).
- [ ] New repository with the rewritten history (recommended, with the new name) or GitHub Support removing the old commits kept by the pull requests (D68).

**Ready or in progress:**

- [x] License (MIT), code of conduct, CONTRIBUTING, SECURITY, issue and pull request templates (D67).
- [x] English for code, docs and commits; READMEs and landing in English, Spanish and Catalan (D47, D48, D68).
- [x] Security review, with the audits rerun on December 5 (no vulnerabilities, no leaks).
- [x] Build and release workflows for macOS, Windows and Linux, ready to run (D65).
- [x] "Responsible use" in the READMEs, PRIVACY.md and THIRD_PARTY.md (drafts to review).
- [x] Nothing from local tests in the files, the history or the PR descriptions (D68).
- [x] Decided (D68): the personal account, Discussions off, README and landing in English, Spanish and Catalan.
- [x] The landing page updated to what the app does in 0.20.0, with responsible use and links to the privacy, license and third-party notes; its download buttons light up for Mac, Windows and Linux when the latest release has their files (`npm run landing`, to review). In English at the root, with Spanish (`/es/`) and Catalan (`/ca/`) pages and a switch in the header (D68).

**On the day (in this order):**

1. The repository is already `SepiaTB/nokoe` (renamed on December 5). If the old commits kept by the pull requests must go, publish the rewritten history as a new repository or ask GitHub Support (D68).
2. Rewrite the history: the authors' email addresses (D68). Then publish it as a new repository with the new name, or ask GitHub Support to remove the old commits the pull requests keep.
3. Run the audits again: `cargo audit`, `npm audit`, `gitleaks git --log-opts=--all`.
4. Remove the notes that say the repository is private: the warning and the license line in the three READMEs, and the Git row in `building-windows.md`.
5. Make the repository public (Settings → General → Danger Zone).
6. Repository settings:
   - description and topics (proposed in a pull request);
   - private vulnerability reporting, secret scanning with push protection, and Dependabot alerts and security updates (Settings → Code security);
   - "Automatically delete head branches";
   - a rule on `main` that blocks force pushes;
   - the social preview image, `docs/images/social.png` (Settings → General);
   - the wiki and Discussions off (D68).
7. Run the Build workflow and fix what fails (D65), then publish the first release from Actions.
8. Publish the landing page on GitHub Pages (D45).
9. Turn on the tests on every push (`CI_ON_PUSH`, D23), now that minutes are free.
