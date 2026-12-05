# Roadmap

Where the app stands and where it is going. What it does is in the [README](../README.md), what changed in each version in the [CHANGELOG](../CHANGELOG.md), and why things are the way they are in [decisions.md](decisions.md). Earlier versions of this page, with the day-by-day plan, are in the git history (D69).

Markers: ✅ done and used, ⏳ built but waiting for a real test, 🟡 partly done, ⬜ not started.

## Where it stands

Version 0.20.0, unpublished. It is used every day on macOS with Apple Silicon. What still needs a real try is listed, with its steps, in [to-test.md](to-test.md).

| Area | Status |
|---|---|
| **Capture:** microphone and system audio as two channels, two WAV files always on disk (D12) | ✅ |
| **Echo cancellation** without headphones, with AEC3 (D25) | ✅ · ⏳ in a real call |
| **Live transcription:** Parakeet v3 in 25 European languages; Whisper for Catalan and almost 100 more, macOS only (D40) | ✅ · ⏳ Whisper in Catalan with a real meeting |
| **Voices in "Others"** separated after the meeting, with names suggested by the AI (D31, D35, D66) | ✅ |
| **AI notes:** templates for each kind of content, live notes, connectors for Claude, Codex, Antigravity, API keys and local models (D51, D60, D66, D67) | ✅ with Claude Code · ⏳ Codex notes, API keys, Ollama and Gemini |
| **Ask, export, subtitles and transcript corrections** (D33, D38, D67) | ✅ · ⏳ subtitles in a video player |
| **Quick notes** (D50) | ✅ · ⏳ during a real call |
| **Import** audio files and links (D39, D52) | ✅ · ⏳ TED after its fix |
| **Meeting detection** for Teams and other chosen apps (D64) | ⏳ a real Teams call |
| **Shortcuts and Raycast** through command-line actions (D67) | ⏳ |
| **Interface** in English, Spanish and Catalan (D48, D57) | ✅ |
| **Windows** (D41) | ⏳ builds; someone has to run it |
| **Linux** (D55) | ⏳ builds in Docker; system audio capture untested |

## Now: going public

The plan, with the legal notes and the steps on the day, is in [going-public.md](going-public.md) (D45, D68). Left before the day:

- ⬜ **The name** (D49), in English or an old language (D68). Candidates below. The rename changes the identifier and the data folder, which needs a migration.
- ⬜ **The logo**, once the name is chosen: app icon, menu bar icon and landing page, with proposals to choose from.
- ⬜ **The history rewrite:** the authors' email addresses (D68).
- 🟡 **Presentation:** community files, three READMEs and the landing page are done (D67, D68); the GitHub About, the topics and a social preview image wait for the name.

Then, on the day: make it public, run the Build workflow for every system and fix what fails (D65), publish the first release, put the landing page on GitHub Pages, and turn on the tests on every push (D23).

### The name

Checked on December 5 on GitHub, the Mac App Store and the web (domains not checked yet). The first list was all Spanish words (Acta, Minuta, Escriba, Relata, Apunte, Notario), which D68 rules out. The field is crowded: most English words are already AI meeting-note apps.

| Name | Meaning | What uses it |
|---|---|---|
| **Volapenna** | Italian *vola* (it flies) + *penna* (quill): a calque of *Vuelapluma*, the Spanish name of Rita Skeeter's Quick-Quotes Quill in Harry Potter, which writes as people speak. The official Italian name is different (*Penna Prendiappunti*) | Nothing found; every domain available, .com included |
| **Tobihane** | Japanese *tobi* (flying) + *hane* (feather): the same calque. Japanese speakers will also read *tobihane*, hopping about | Nothing found; every domain available, .com included |
| **Nekohane** | Japanese *neko* (cat) + *hane* (feather): a cat and a quill, Nekoe and the quill together | Nothing found in apps; .app and .dev available (nekohane.com sells cat feather toys) |
| **Koedex** | *Koe* + the Pokédex: an index of voices | Nothing found; .app and .dev available |
| **Nekoe** | Japanese *neko* (cat) + *koe* (voice), sharing the "ko": a cat that listens. A pun, not a real word | Nothing found; .app, .dev and .io available |
| **Koemon** | *Koe* with the ending of Doraemon (the robot cat with a pocket full of gadgets), and a nod to Pokémon | Nothing found; .app, .dev and .io available |
| **Tanukoe** | *Tanuki* (the raccoon dog of folklore, Pom Poko, Animal Crossing) + *koe* | Nothing found; every domain available, .com included |
| **Mimikoe** | Japanese *mimi* (ear) + *koe* (voice) | Nothing found; .app, .dev and .io available |
| **Koetaro** | *Koe* + *Tarō*, as in Momotarō, the folk hero | Nothing found; every domain available, .com included |
| **Hakoe** | Japanese *hako* (box) + *koe* (voice): a box where voices are kept. In Spanish and Catalan the h is silent, so it sounds like Greek *akoē*, hearing | Nothing found; hakoe.app, .dev and .io available (.com taken, no site) |
| **Okoe** | Japanese *o-koe*: voice, said politely | Nothing found, but close to the many voice apps called Koe |
| **Akroama** | Greek: what is heard; Aristotle's "acroamatic" teachings were the ones given orally to listeners | Nothing found; akroama.dev and .io available |
| **Keicho** | Japanese *keichō*: attentive listening | A small Japanese "listening bot" and a payroll app |
| **Akasha** | Sanskrit *ākāśa*: the ether; in theosophy, the Akashic records keep everything ever said or done. Easy to say | No meeting or transcription app, but a busy name: the AKASHA Foundation (an Ethereum project), the "Akasha System" of the game Genshin Impact, and an open-source AI knowledge system (`chaterm/Akasha`, since July 2026). The .com and .io are for sale, .app and .dev registered |
| **Dubsar** | Sumerian *dub* (clay tablet) + *sar* (write): the oldest known word for scribe | An old dictionary project, a PR agency and a French AI company; dubsar.app available |
| **Grammateus** | Ancient Greek: the secretary of the Athenian council, who wrote down what each assembly decided | Nothing found; .app and .dev available. Long, and close to "grammar" |
| **Diurna** | From the *Acta Diurna*, the daily record Rome posted in the Forum | An old Hacker News client and an Android HR app |
| **Auris** | Latin: ear | Small unrelated projects; Auris Health, a surgical robotics company |
| **Recount** | English: to tell what happened | No app found, but a common word (a vote recount) |
| **Muninn** | Old Norse: Odin's raven of memory, who comes back to tell what he heard | "Muninn: Privacy First Diary" on the Mac App Store |
| **Scriba** | Latin: scribe | A few tiny note apps |
| **Mneme** | Greek: the muse of memory | A memory library for AI agents; hard to say and spell |
| **Skald** | Old Norse: the poet who kept the record of deeds | Several AI startups |
| **Notarius** | Latin: the Roman shorthand writer | Notarius, a Canadian digital-signature software company |

Ruled out because a meeting, transcription or notes product already has the name: **Steno** (StenoAI, local meeting notes for the Mac), **Sokki** and **Shoki** (Japanese for shorthand and for the minute-taker: a menu bar dictation app and "YouTube Scribe"), **Quill** (Quill Meetings), **Pinna** and **Penna** (a meeting transcription startup, and apps), **Plume** (a menu bar notes app), **Kalamos** (offline transcription for the Mac), **Thoth** and **Anamnesis** (private AI scribe and transcriber apps), **Notula** (AI meeting minutes), **Shruti**, **Kotodama** and **Engram** (AI assistants), **Akoe** (Akoé, a transcription service with speaker separation and subtitles, and an iPhone live-captions app), **Koe** (among others, an AI meeting-minutes app), **Kikoe**, **KoeNote** and **Koeru** (voice and notes apps), **Koebako** (an adult audio site), **Koekata** (an AR camera app for spoken words), **Papote** and **Hanepen**, **Kiite**, **Musubi** and **Zawa**, **Akouo** (an audiobook platform), **Kiroku**, **Kakitori** and **Kotonoha**, **Tiro** (a commercial AI meeting-notes app), **Scripta**, **Afterword** and **Overheard** (local meeting recorders), **Précis**, **Parley** and **Verbatim** (Mac transcription or meeting apps), **Rhema** (a Tauri app that transcribes sermons live), **Notae** (a KDE notes app), **Epitome** (an AI summarizer). Also out: **Earshot**, **Mimir**, **Gist**, **Verba**, **Tabula**, **Stylus** (big projects), **Akashic** and **Akashi** (AI memory projects, and Akashi for AI decisions), **Mnemosyne**, **Seshat**, **Smriti**, **Kioku**, **Exceptor**, **Hearsay** (it means rumour), **Colloquy** and **Sermo** (known products), **Ekoe**, **Hark**, **Earmark**, **Marginalia**, **Scribe**, **Kalamos**, **Volant**, **Lector** and **Mnemo**. Hakoe and Akasha did not convince the user in the end. The direction now is Japanese, which is easy to say syllable by syllable, mixed with something geeky, and *koe* (voice) as a pun. The user likes Nekoe (it helps the logo), and the Quick-Quotes Quill as a reference; its official names (Quick-Quotes Quill, Vuelapluma, Plume à Papote, Flotte-Schreibe-Feder…) belong to Harry Potter and are avoided, but a calque or a quill in the logo is not.

## Next

- ⬜ **In-app updates** with Tauri's `updater` plugin: our own signing key, `latest.json` from the release script and an "Update available" notice in the bottom bar ([research](research/13-updates-and-downloads.md)).
- ⬜ **Signing and notarization**, so macOS opens the app without warnings.
- ⬜ **Windows, tested:** a full pass with [manual-testing.md](manual-testing.md); then Whisper there (building whisper.cpp needs LLVM, D40) and meeting detection with WASAPI audio sessions (D64).
- ⬜ **The export format and the transcript sent to the AI in English:** the YAML keys (`titulo`, `fecha`…), "## Transcripción" and the "Yo", "Otros" and "Persona N" labels are still Spanish. They are a file format, and reading the voice names the AI suggests depends on "Persona N", so it goes with the rename (D57).
- ⬜ **Whisper crashes when the process exits:** after the real-model tests pass, whisper.cpp's Metal backend aborts while it is freed (`ggml_metal_device_free` → `ggml_abort`). Check whether quitting the app after using Whisper crashes too, and free the Whisper context before exit.
- ⬜ **Hiding personal data before a cloud AI**, an idea from Handy's forks ([research](research/17-ideas-from-handy-and-forks.md)): to discuss.

## Later

- ⬜ **Per-app audio** (D44): record only some apps, or all but some ([research](research/12-per-app-audio.md)).
- ⬜ **Linux** (D55): a build guide and checking that `cpal` captures system audio with PipeWire or PulseAudio.
- ⬜ **Old audio:** cleanup stays manual; review it after a few months of use (D34, [research](research/10-disk-space.md)).

## Not planned

- **Bots that join the call** or **cloud transcription:** the audio would leave the computer.
- **A calendar** for meeting detection: turned down by the user (D64).
- **A mobile app:** importing the phone's recordings does the job (D39, [research](research/07-mobile.md)).
- **Detecting laughter:** it would complicate the core (D65).
