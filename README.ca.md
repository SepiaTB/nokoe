<p align="center">
  <img src="docs/images/icon.png" width="128" height="128" alt="Icona de Nokoe">
</p>

<h1 align="center">Nokoe</h1>

<p align="center">
  <strong>Reunions, vídeos i notes de veu, transcrits al teu Mac i amb les notes ja escrites.</strong><br>
  Teams, Meet, Zoom, un enllaç de YouTube o una nota de veu. Sense bots a la trucada, des de la barra de menús.
</p>

<p align="center">
  <img alt="macOS 14.6 o posterior" src="https://img.shields.io/badge/macOS-14.6%2B-1d1d1f?logo=apple&logoColor=white">
  <img alt="Apple Silicon" src="https://img.shields.io/badge/Apple%20Silicon-arm64-555">
  <img alt="Transcripció en local" src="https://img.shields.io/badge/transcripci%C3%B3-en%20local-2e8540">
  <a href="https://github.com/SepiaTB/nokoe/releases/latest"><img alt="Última versió publicada" src="https://img.shields.io/github/v/release/SepiaTB/nokoe?label=versi%C3%B3%20publicada&color=c8432b"></a>
  <img alt="Versió 0.26.0, a main" src="https://img.shields.io/badge/versi%C3%B3-0.26.0%20(main)-8a4fd8">
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.es.md">Español</a> · <strong>Català</strong>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/ca/meeting-dark.png">
    <img src="docs/images/ca/meeting-light.png" width="720" alt="Una transcripció desada amb les seves notes: resum, decisions i tasques">
  </picture>
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/ca/recording-dark.png">
    <img src="docs/images/ca/recording-light.png" width="236" alt="Gravació: frases de «Jo» i «Altres» apareixent mentre es parla">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/ca/notes-dark.png">
    <img src="docs/images/ca/notes-light.png" width="236" alt="Notes: una nota ràpida amb el seu títol i les vinyetes">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/ca/settings-dark.png">
    <img src="docs/images/ca/settings-light.png" width="236" alt="Configuració: idioma, detecció de reunions i notes amb IA">
  </picture>
</p>

> [!NOTE]
> Projecte en els seus inicis: l'app es fa servir cada dia al Mac. A Windows compila i funciona, i a Linux és experimental. Es baixa des de [Releases](../../releases/latest) o [nokoe.app](https://nokoe.app). La resta de la documentació és en anglès.

## Què fa

- 🎙️ **Separa qui parla sense configurar res.** Grava el teu micròfon («Jo») i l'àudio de l'ordinador («Altres») per separat, així que funciona amb qualsevol app de videotrucades, sense bots ni connectors.
- ⚡ **Transcriu mentre es parla.** Veus cada frase en esborrany i es fixa tan bon punt hi ha una pausa.
- 🔒 **L'àudio no surt del teu Mac.** La transcripció la fa Parakeet v3 en local, unes 30 vegades més ràpid que el temps real, en 25 idiomes europeus. Per al català i altres idiomes, baixa un model Whisper des de la mateixa app.
- 📝 **Notes amb la IA que prefereixis.** Quan les demanes, o soles en acabar cada reunió si ho actives (o en directe, cada pocs minuts): resum, decisions, tasques i preguntes obertes. Amb Claude Code, Codex, Antigravity, Claude per API, un model local (Ollama, LM Studio) o Gemini, OpenRouter, Groq o OpenAI.
- 🔁 **També sense auriculars.** Cancel·la l'eco dels altaveus, com Teams o Meet, perquè el que diuen els altres no aparegui com a teu.
- 👥 **Qui va dir què.** En acabar, separa les veus dels altres («Persona 1», «Persona 2»…) i la IA et suggereix els seus noms pel context.
- 💬 **Pregunta-li a la reunió.** «Quines tasques em toquen?», «què es va decidir sobre…?»: la IA respon amb la transcripció i les notes, citant el minut.
- 🤖 **Pregunta a la teva pròpia IA per les teves reunions.** Connecta Claude Desktop, Claude Code, Codex o Gemini CLI a Configuració → Connecta la teva IA: poden llistar, cercar i llegir les teves transcripcions i notes, només lectura, fins i tot amb Nokoe tancada. El que llegeixen va al seu proveïdor.
- 🗒️ **Notes ràpides.** Per capturar només un moment (una pluja d'idees, un comentari, algú explicant com escriure un prompt) sense transcriure tota la reunió: prem Ctrl+⌥+K, parla i torna-hi a prémer. Obtens una nota amb títol i unes vinyetes, a la seva pròpia llista. Durant una gravació, agafa només aquest fragment.
- 🔔 **S'adona de les teves reunions.** Activa Detecció de reunions a Configuració: quan Teams (o Zoom, Slack, Webex, FaceTime o el navegador, els que marquis) comença a fer servir el micròfon, un tauler petit ofereix gravar, i quan la trucada acaba la gravació s'atura sola. Només mira quina app fa servir el micròfon, mai no grava sense el teu clic i no apareix si comparteixes pantalla. En Mac i Windows (FaceTime només en Mac).
- 📱 **També en persona.** Grava amb el mòbil i importa l'àudio: es transcriu com una reunió més.
- 🔗 **També vídeos i podcasts.** Enganxa una URL (YouTube, Vimeo, podcasts i centenars de llocs més): l'app baixa l'àudio amb yt-dlp, que ella mateixa baixa i manté al dia, i el transcriu. Baixar contingut és responsabilitat teva, segons les condicions de cada lloc.
- 🗂️ **Totes les teves transcripcions a mà.** Historial amb cerca, plantilles de notes (la IA tria la que encaixa, o en crees de pròpies), exportació a Markdown, també automàtica a la teva carpeta d'Obsidian, subtítols (.srt o .vtt) per als vídeos, i una carpeta per transcripció amb l'àudio.
- 🌍 **En català, castellà o anglès.** L'app fa servir l'idioma del sistema, o el que triïs a Configuració, i la IA hi escriu les notes.

## Com funciona

```mermaid
flowchart LR
  mic["🎙️ Micròfon<br>«Jo»"] --> vad["Silero VAD<br>talla en frases"]
  sys["🔊 Àudio del sistema<br>«Altres»"] --> vad
  vad --> asr["Parakeet v3<br>al teu Mac"]
  asr --> tr["Transcripció<br>en directe"]
  tr --> ia["La IA que triïs<br>només rep text"]
  ia --> notes["Notes<br>resum · decisions · tasques"]
```

L'app viu a la barra de menús. Ctrl+⌥+R comença i atura la gravació des de qualsevol lloc, Ctrl+⌥+K pren una nota ràpida i Ctrl+⌥+N mostra o amaga la finestra.

També la poden fer servir Dreceres, Raycast o un script, obrint l'app amb una acció: `--toggle-recording`, `--start-recording`, `--stop-recording`, `--quick-note` o `--show`. Per exemple:

```bash
/Applications/Nokoe.app/Contents/MacOS/nokoe --toggle-recording
```

Si l'app és oberta, ho fa sense mostrar la finestra; si no, s'obre i ho fa tan bon punt carrega el model. Només ho pot fer un programa del teu Mac: no hi ha cap enllaç que pugui fer servir una pàgina web. Quan una d'aquestes accions comença una gravació o una nota ràpida, una notificació ho avisa, per si no has estat tu.

## Privadesa

- **L'àudio no surt mai del teu Mac.** Es transcriu en local i es desa a `~/Library/Application Support/app.nokoe/meetings/`.
- **Importar des d'una URL baixa yt-dlp** de les seves versions a GitHub la primera vegada, el comprova amb les sumes i la signatura de la versió i només l'executa amb l'adreça que escrius. Res del teu àudio s'envia enlloc.
- **A la IA només li arriba el text** de la transcripció, i només quan es generen les notes: en prémer «Generar les notes», o després de cada gravació si ho actives. Amb un model local, no en surt res.
- **La teva pròpia IA, si la connectes,** llegeix només el que demana i ho envia al seu proveïdor. Nokoe no obre cap port de xarxa per a això.
- **Les API keys es desen al Clauer** de macOS, mai en fitxers.

## Ús responsable

Nokoe és una eina, i com es fa servir depèn de qui la fa servir:

- **Gravar altres persones.** En molts llocs cal avisar qui és en una trucada, o demanar-li permís, abans de gravar-la. Mira què s'aplica on sou i avisa'ls.
- **Serveis d'IA.** Les notes les escriu el servei que connectis, amb el teu compte, els seus costos i les seves condicions. Vigila l'ús si és de pagament.
- **Contingut baixat.** Importar des d'una URL està subjecte a les condicions de cada lloc i als drets d'autor.

El programari s'ofereix «tal qual», sense garantia, com diu la [llicència](LICENSE). Els detalls de privadesa són a [PRIVACY.md](PRIVACY.md) (en anglès).

## Instal·lació

Necessites un Mac amb Apple Silicon i macOS 14.6 o posterior. També hi ha un instal·lador per a Windows, i paquets per a Linux encara experimentals.

Baixa el `.dmg` de l'última versió des de [Releases](../../releases/latest), obre'l i arrossega Nokoe a Aplicacions. L'app no està signada (D76), així que la primera vegada macOS diu que no pot comprovar el desenvolupador: ves a Configuració del Sistema → Privadesa i seguretat → «Obre igualment». A Windows, SmartScreen avisa igual: «Més informació» → «Executa igualment».

Per compilar-la tu, necessites Rust, Node.js, les Xcode Command Line Tools i `cmake` (`brew install cmake`):

```bash
npm ci
npm run tauri build -- --bundles app,dmg
open src-tauri/target/release/bundle/dmg/*.dmg
```

Arrossega l'app a Aplicacions. Més detalls, inclosa la signatura i els permisos, a [Compilar a macOS](docs/building-macos.md) (en anglès).

## Primers passos

1. **Obre Nokoe** des d'Aplicacions o Spotlight. Apareix a la barra de menús, no al Dock.
2. **Segueix la configuració breu** la primera vegada: l'idioma de l'app, els idiomes que es parlen a les teves reunions (baixa el model de transcripció que els coneix, uns 670 MB per a Parakeet), una prova de so perquè macOS demani els permisos del micròfon i de l'àudio del sistema, quina IA escriu les notes, si vols, i la detecció de reunions. Cada pas es pot saltar i canviar després a Configuració.
3. **Prem «Començar a gravar»** o Ctrl+⌥+R.
4. **Per generar notes**, tria una IA a la configuració o després a Configuració. Després prem «Generar les notes» en una transcripció, o activa «Generar automàticament en acabar una gravació».

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/ca/setup-dark.png">
    <img src="docs/images/ca/setup-light.png" width="480" alt="Configuració inicial: triar l'idioma de l'app">
  </picture>
</p>

L'app fa servir l'idioma del sistema (català, castellà o anglès; si és un altre, anglès). Per canviar-lo, ves a «Idioma de l'app» a Configuració.

## Full de ruta

- [x] Captura de micròfon i sistema, transcripció en directe i cancel·lació d'eco
- [x] Notes amb IA, proveïdors intercanviables i vocabulari propi
- [x] Historial amb cerca, plantilles de notes, preguntar a una reunió i exportar a Markdown
- [x] Separació de veus d'«Altres»
- [x] Noms de les veus suggerits per la IA, plantilla automàtica, plantilles pròpies i exportar a una carpeta
- [x] Nova estètica, amb barra lateral
- [x] Importar àudio gravat amb el mòbil
- [x] Importar des d'una URL (YouTube, Vimeo, podcasts…) amb yt-dlp
- [x] Triar el model de transcripció, amb Whisper per al català (en Mac i Windows)
- [x] Interfície en català, castellà i anglès
- [x] Notes ràpides, amb la seva pròpia llista
- [x] Detecció de reunions: ofereix gravar quan Teams obre el micròfon (en Mac i Windows)
- [x] Repositori públic, la primera versió per a Mac, Windows i Linux, i la pàgina [nokoe.app](https://nokoe.app)
- [ ] Actualitzacions des de l'app
- [ ] Notes amb IA a demanda, un assistent per a la primera vegada i informar d'un problema des de l'app
- [ ] Connectar la teva pròpia IA (Claude, Codex, Gemini…) a les teves reunions, amb MCP
- [ ] Windows provat a fons, amb detecció de reunions

L'estat complet és al [full de ruta](docs/roadmap.md), les tasques amb el seu pla al [backlog](https://github.com/SepiaTB/nokoe/issues?q=is%3Aissue+is%3Aopen+label%3Aready) i el que ha canviat, al [CHANGELOG](CHANGELOG.md) (en anglès).

## Desenvolupament

Ordres, estructura del codi i tests: [docs/development.md](docs/development.md); tota la documentació, segons per a qui és: [docs/README.md](docs/README.md). Com avisar d'un error o proposar un canvi: [CONTRIBUTING.md](CONTRIBUTING.md); tasques a punt per agafar, cadascuna amb el seu pla, també per a agents d'IA: el [backlog](https://github.com/SepiaTB/nokoe/issues?q=is%3Aissue+is%3Aopen+label%3Aready) i [AGENTS.md](AGENTS.md); els problemes de seguretat: [SECURITY.md](SECURITY.md). Dubtes d'ús (micròfon compartit amb Teams, auriculars, idiomes): [docs/faq.md](docs/faq.md). Les decisions de disseny, amb els seus perquès, són a [docs/decisions.md](docs/decisions.md). Tot en anglès.

Fet amb [Tauri](https://tauri.app) (nucli en Rust, finestra en React + TypeScript), [`cpal`](https://github.com/RustAudio/cpal) per a l'àudio i [`transcribe-rs`](https://docs.rs/crate/transcribe-rs) per a Silero VAD i Parakeet.

## Crèdits

- [Meetily](https://github.com/Zackriya-Solutions/meetily) i [Handy](https://github.com/cjpais/Handy) (MIT) van servir de referència per a la captura, el VAD i la transcripció. No s'ha copiat codi de cap dels dos.
- Parakeet TDT v3 és de NVIDIA; la conversió a ONNX és d'[istupakov](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx).
- [Silero VAD](https://github.com/snakers4/silero-vad).
- Les llibreries, models i eines que fa servir, amb les seves llicències: [THIRD_PARTY.md](THIRD_PARTY.md) (en anglès).

## Llicència

[MIT](LICENSE).
