# Manual testing

What automated tests can't check because it needs macOS permissions, real audio or a person in front of the computer.

The app's interface is still in Spanish, so each section gives the English meaning of a label followed by the label you'll see in the app, e.g. Import audio ("Importar audio").

> Tested on December 4, 2026 with no user involvement: build, unit tests, the VAD + Parakeet pipeline on a Spanish WAV (≈30× real time), notes with `claude -p`, and the interface with the mock core.
>
> **Not tested yet:** real capture of the microphone and system audio (requires accepting the permissions), downloading from the app, the Anthropic API with an API key, and Ollama.

## 1. Install and launch

**Option A: development mode**

```bash
npm install
npm run tauri dev
```

In development mode, macOS grants the permissions to the app the command is launched from (Terminal, iTerm…), not to meeting-notes.

**Option B: packaged app** (recommended for testing the permissions the way a user will see them)

```bash
npm run tauri build -- --bundles app
open src-tauri/target/release/bundle/macos/meeting-notes.app
```

- [ ] The waveform icon appears in the menu bar and there is no Dock icon.
- [ ] Left-clicking the icon shows and hides the window. Right-clicking opens the menu: the version and status ("Listo para grabar"), Start recording ("Empezar a grabar"), Recent meetings ("Reuniones recientes"), Copy the notes of the last meeting ("Copiar las notas de la última reunión"), Open the meetings folder ("Abrir la carpeta de reuniones"), Open meeting-notes ("Abrir meeting-notes"), Settings… ("Ajustes…") and Quit ("Salir").
- [ ] Ctrl+⌥+N shows and hides the window.
- [ ] **Single instance:** with the app running (also with the window closed, so it is only in the tray), open it again from the Start menu, Finder or Spotlight: no second process appears and the window comes to the front.
- [ ] With Ctrl+⌥+N already taken by another app, the app still starts and the log has a "Could not register the global shortcut" warning.

- [ ] The window has a sidebar with Recording ("Grabación"), Meetings ("Reuniones"), Models ("Modelos"), Settings ("Ajustes") and About ("Acerca de"), and the model and version at the bottom. When you make the window narrower, the sidebar shrinks to icons.
- [ ] **Open at login ("Abrir al iniciar sesión"):** turn it on in Settings → General, log out and log back in. The app appears in the menu bar without opening the window. Turn it off and check that it no longer starts on its own.

## 2. Model

- [ ] The first time, the Recording ("Grabación") tab asks you to download the model (~670 MB) and shows the progress.
- [ ] When it finishes, the status changes to Ready to record ("Listo para grabar") within a couple of seconds (Parakeet loading).
- [ ] On later launches it doesn't ask for the download again.

## 3. Permissions and capture

- [ ] When you press Start recording ("Empezar a grabar"), macOS asks for permission to use the **microphone** and to **record system audio**. Accept both.
- [ ] If system audio is denied, there is no error: the Others ("Otros") meter stays at zero. Check System Settings → Privacy & Security → Screen & System Audio Recording.
- [ ] With a YouTube video playing, the Others meter moves and lines appear as "Otros".
- [ ] When you speak into the mic, the Me ("Yo") meter moves and lines appear as "Yo".
- [ ] The draft (in italics) appears while someone is speaking and becomes final at the next pause.

## 4. Real meeting

- [ ] A Teams, Meet or Slack call with **headphones**: Me ("Yo") and Others ("Otros") are separated correctly.
- [ ] While meeting-notes is recording, **Teams can still hear you** (the mic is shared, not locked).
- [ ] The same call **without headphones**: the other people's lines shouldn't come out as "Yo" (echo cancellation). The Me meter should barely move when only the others are speaking.
- [ ] **Without headphones, talking over** someone or over a video: your line comes out as "Yo" and is transcribed correctly. Write down the cases where it fails.
- [ ] Ctrl+⌥+R starts and stops recording; "● REC" appears in the menu bar.
- [ ] When you stop, the meeting appears in the Meetings ("Reuniones") tab with its transcript, and its folder contains `mic.wav`, `system.wav`, `transcript.jsonl` and `meeting.json`.
- [ ] Quitting with Quit ("Salir") or Cmd+Q during a recording saves it correctly.
- [ ] In Meetings, the search box finds the meeting by a word from the transcript, with or without accents.
- [ ] Delete ("Borrar") asks for confirmation with Yes, delete ("Sí, borrar"), and the meeting folder ends up in the Trash.

## 5. AI notes

- [ ] In Settings ("Ajustes"), turn on the AI notes ("Notas con IA") switch. Changes save on their own; Saved ("Guardado") appears at the top.
- [ ] **Claude Code:** the check says Claude Code … installed ("Claude Code … instalado"). When you stop, the notes are generated and the meeting title changes to the one the AI suggests.
- [ ] **Claude via API ("Claude por API"):** save the API key (it is stored in the Keychain; check it in Keychain Access by searching for "com.meetingnotes.desktop"). The check changes to Connected ("Conectado") and the model is picked from the list. Generate notes.
- [ ] **Local model ("Modelo local"):** with Ollama open and a model downloaded, choose Local model → Ollama. Your models appear in the list. With Ollama closed, the check warns that it isn't responding.
- [ ] **Other service ("Otro servicio"):** for example Gemini with a Google AI Studio API key. Without a key, the check says it is missing.
- [ ] **Live notes ("Notas en vivo"):** turn them on with a 1-minute interval and check that they appear during the recording.
- [ ] **Vocabulary ("Vocabulario"):** add names that get transcribed wrong and regenerate the notes.
- [ ] **Automatic template ("Automática"):** with it as the default, the notes of a daily come out with the daily structure and the meeting's selector says Automatic (Daily or follow-up) ("Automática (Daily o seguimiento)"). The notes don't show the `<!-- plantilla: … -->` line.
- [ ] **Custom templates:** in Settings, New from ("Nueva a partir de") Daily → change the name and one section → Save template ("Guardar plantilla"). It appears in a meeting's selector; when you regenerate with it, the notes follow your structure.
- [ ] **Export to a folder ("Exportar a una carpeta"):** choose a folder in Settings. When the notes are generated, "YYYY-MM-DD Title.md" appears; when you change the meeting title, the file is renamed (the old one doesn't stay behind).

## 6. Voice separation

- [ ] In Settings → Transcription ("Ajustes → Transcripción"), Separate the voices in Others ("Separar las voces de «Otros»") is on and, if needed, downloads the voice models (35 MB).
- [ ] In a call with two or more people, when you stop, the meeting transcript shows Speaker 1, Speaker 2… ("Persona 1", "Persona 2"…) instead of "Otros", and it matches who spoke.
- [ ] In the meeting detail, Voices ("Voces") lets you name each person; the transcript uses the name right away, and the notes do once they are regenerated.
- [ ] When you generate the notes of a meeting with unnamed voices, some of them show a Name? ✓ ("¿Nombre? ✓") suggestion, with the name the AI infers in place of Name. Accepting it, dismissing it and Accept the N suggested names ("Aceptar los N nombres sugeridos") work, and the notes don't show the `<!-- voces: … -->` line.

## 7. Import audio

- [ ] Record a voice memo with the iPhone (or with `say -v "Eddy (Español (España))" -o x.aiff "…"` and `afconvert -f m4af -d aac x.aiff x.m4a`) and move it to the Mac.
- [ ] In Meetings ("Reuniones"), Import audio ("Importar audio") → choose the file. You see reading the audio ("leyendo el audio") and then transcribing N % ("transcribiendo N %").
- [ ] When it finishes, the meeting opens with the recording date, the transcript and, if they are turned on, the separated voices and the notes.
- [ ] A file that isn't audio gives a clear error and doesn't create a meeting.

## 8. Models and Catalan

- [ ] In Models ("Modelos"), add Catalan ("Català") to your languages: its column appears, with "—" for Parakeet.
- [ ] Download Whisper Large v3 Turbo (574 MB) and press Use ("Usar"). The bottom bar changes to "Whisper Large v3 Turbo" once it has finished loading.
- [ ] With Transcription language ("Idioma de la transcripción") set to "Català", record a video in Catalan: it is transcribed in Catalan, live, and no made-up lines appear during silences.
- [ ] In a meeting that is already recorded, Transcribe again ("Volver a transcribir") with Whisper and "Català": the transcript changes, the voices are separated again and `transcript.anterior.jsonl` is left in the folder.
- [ ] Switch back to Parakeet. Deleting Whisper asks for confirmation, and the model in use can't be deleted.

## 9. What to write down if something fails

- Logs: `~/Library/Logs/com.meetingnotes.desktop/`, in local time. When each recording stops there is a summary line with the lines per channel, the ones flagged as echo and the engine's workload. If the share of recording time spent computing gets close to 100 %, the engine is saturated and drafts will arrive late. When notes are generated, the provider and how long it took are logged.
- If the transcript lags behind or lines are cut off, write down how long the meeting was and whether there was music or noise.
- The WAV files in the meeting folder let you reproduce the problem with the `transcribe_wav` example.
