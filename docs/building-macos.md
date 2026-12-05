# Building on macOS

How to build meeting-notes on a Mac, install it, and what ad hoc signing means for permissions. To build on a Windows PC, see [building-windows.md](building-windows.md); to publish a version, [releasing.md](releasing.md).

## What you need

- macOS 14.6 or later on Apple Silicon.
- Rust (stable) and Node.js 22.
- The Xcode Command Line Tools (`xcode-select --install`). Full Xcode is not needed.
- `cmake` (`brew install cmake`), which builds whisper.cpp for the Whisper models (D40). GitHub's macOS runners already have it.

## Build

```bash
npm ci
npm run tauri build -- --bundles app,dmg
```

This leaves two things in `src-tauri/target/release/bundle/`:

| File | What for |
|---|---|
| `macos/meeting-notes.app` | The app, ready to open |
| `dmg/meeting-notes_<version>_aarch64.dmg` | The installer: open it and drag the app to Applications |

To install it without the `.dmg`:

```bash
ditto src-tauri/target/release/bundle/macos/meeting-notes.app /Applications/meeting-notes.app
```

## Signing and permissions

The app is signed **ad hoc** (no Apple certificate: `signingIdentity: "-"` in `tauri.conf.json`). This has two consequences:

- **Permissions after rebuilding:** macOS ties the microphone and system audio permissions to the signature, which changes with every build. It may ask for them again or, for system audio, silently stop applying them: the "Others" meter ("Otros") stays at zero. Fix it in System Settings → Privacy & Security → Screen & System Audio Recording.
- **Downloaded apps:** an app built on your Mac opens without problems. One downloaded from GitHub carries the quarantine flag, and macOS blocks it the first time. Open it from System Settings → Privacy & Security → "Open Anyway", or with:

  ```bash
  xattr -dr com.apple.quarantine /Applications/meeting-notes.app
  ```

To avoid this, the app would have to be signed with a Developer ID certificate and notarized by Apple (a paid Apple Developer account). It is on the to-do list.

## Development builds

- `npm run tauri dev` runs the full app in development mode, with hot reload. macOS asks for permissions for the terminal you launch it from, not for the app.
- `npm run dev`, then open http://localhost:1420, runs only the window, with a simulated core: no microphone, no permissions and no Rust build (D17).
- To try a change in the built app, bump the version first (every batch of changes does, see [releasing.md](releasing.md#versions-during-development)) and rebuild just the `.app`:

  ```bash
  CI=true npm run tauri build -- --bundles app
  ```

  Rebuilding does not change an app that is already open: quit it from the menu bar icon with Quit ("Salir") and open it again. The version at the bottom of the window tells you which build you have open.

Tests, examples and the other commands are in [development.md](development.md).
