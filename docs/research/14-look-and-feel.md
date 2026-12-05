# Look and feel: Handy as a reference

Analysis for a decision (December 5, 2026). The user wants a better-looking app, and points to Handy as a reference: simple, functional and good-looking. The comparison uses the screenshots of Handy 0.10.2 the user shared and the ones in the README.

## What Handy does well

- **Sidebar** with an icon and a name for each section (General, History, Models, Advanced, About), and the active one highlighted in the brand color.
- **Settings in rows.** Each setting is a row with its name, an ⓘ icon that shows the explanation on hover, and the control on the right. Rows are grouped in cards under a small uppercase title (GENERAL, LANGUAGES, SOUND).
- **Little text on screen.** Long explanations go in the ⓘ, not under each field.
- **Icon actions** on each history item (copy, favorite, retry, delete), instead of a row of buttons.
- **A single accent color** for the active section, the toggles and the main button.
- **Fixed bottom bar** with the active model, which can be changed from there, and the version with "Check for updates".
- **Models** in a table with a score per language, speed as bars, the size and tags ("Recommended", "Most accurate"). That's exactly what we decided to copy in D40.
- **"Transcribe file"** above the history, which is our "Import audio" (D39).

## Where meeting-notes stands now

- Narrow window (520 × 720) with three tabs at the top: Recording, Meetings and Settings.
- **Meeting detail:** six buttons in two rows (template, Regenerate notes, Copy notes, Export, Open folder, Delete) and, below them, three more tabs (Notes, Transcript, Ask). It looks cluttered.
- **Settings:** a single long page, with explanations under each field.
- System blue as the accent color, with no identity of its own.
- Footer with the version and the shortcuts.

## Proposal

1. **Window with a sidebar**, somewhat wider (about 760 × 600), with these sections:
   - **Recording:** big button, levels and the live transcript.
   - **Meetings:** history with search and "Import audio".
   - **Models:** like in Handy (D40).
   - **Settings:** General, AI notes and Data.
   - **About:** version, data and logs folders, and credits.

   When the window is narrow, the sidebar shows icons only.
2. **Settings in rows** with ⓘ, grouped in cards with uppercase titles, like Handy.
3. **A cleaner meeting detail:**
   - one main button, "Regenerate notes";
   - the rest as icons in the header (copy, export, folder, delete);
   - the template, as a small selector next to the title.
4. **Our own accent color**, taken from the icon, and a polished dark mode.
5. **Bottom bar** with the active model and the version, and the update notice there (see [13-updates-and-downloads.md](13-updates-and-downloads.md)).
6. While we're at it, like in Handy: **"Open at login"** in Settings → General.

**How to do it:** first a clickable mockup with the simulated core (`npm run dev`) to look at it and fine-tune it. Then it moves into the app, screen by screen, keeping the component tests and the README screenshots up to date.

**To decide:**
- A window with a sidebar, or keep the narrow one and just polish the style?
- When, relative to the roadmap?

**Decided (December 5, D46):** a window with a sidebar, after 0.7.0, starting with a mockup.
