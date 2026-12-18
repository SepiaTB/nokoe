# An MCP server for the user's own AI (D85)

Someone who uses Claude Desktop, Claude Code, Codex, Gemini CLI or another AI app that speaks the Model Context Protocol (MCP) can let it read their meetings and ask it things like "what did we decide about the budget last week?". The same program, started as `nokoe --mcp`, serves the meetings over MCP on its standard input and output, without opening a window and without the app running: the AI app starts it when it needs it. Four read-only tools: `list_meetings`, `get_notes`, `get_transcript` and `search`. Researched on December 6, 2026, against the MCP specification 2026-07-28.

## MCP over stdio

The client starts the server as a subprocess; one JSON-RPC message per line on stdin/stdout, no embedded newlines; the server must not write anything else to stdout (logs go to stderr); it should exit when stdin closes.

## Two protocol eras

Versions up to 2025-11-25 open with an `initialize` request and a `notifications/initialized` notification. The 2026-07-28 revision is stateless: no handshake, every request carries `_meta` with `io.modelcontextprotocol/protocolVersion`, `clientInfo` and `clientCapabilities`, a new `server/discover` that servers must implement, a required `resultType`, and `ttlMs`/`cacheScope` on list results. Clients that support both probe with `server/discover` and fall back to `initialize`.

## The library: rmcp

`rmcp`, the official Rust SDK (github.com/modelcontextprotocol/rust-sdk): 3.12.1, which implements 2026-07-28 and stays compatible with 2025-11-25 and earlier. License Apache-2.0 (the MCP project is moving from MIT; older parts remain MIT): fine for an MIT app, listed in `THIRD_PARTY.md`. MSRV 1.88. `Cargo.toml` asks for `3.12` with `default-features = false, features = ["base64", "macros", "server", "transport-io"]` (the line its docs give), and `Cargo.lock` holds 3.12.1. No HTTP, no TLS.

Its dependencies are mostly already in `Cargo.lock` (tokio, tokio-util, serde, serde_json, futures-util, thiserror 2, jiff 1, sha2 0.11, uuid, indexmap 2, base64 0.23, schemars 1.2.3, darling 0.24, syn 3, tracing). The crates it added, as `git diff src-tauri/Cargo.lock` showed, are eight small pure-Rust ones:

| Crate | Version |
|---|---|
| `rmcp` | 3.12.1 |
| `rmcp-macros` | 3.12.1 |
| `pastey` | 0.2.3 |
| `futures` | 0.3.34 |
| `schemars_derive` | 1.2.3 |
| `serde_derive_internals` | 0.30.0 |
| `unicode-general-category` | 1.1.0 |
| `unicode-normalization` | 0.1.26 |

`dirs` 7, which the server uses to find the data folder, was already compiled through `tauri`.

## Hand-written JSON-RPC instead

No new crates, but it would have to implement both eras (`initialize`; `server/discover`, `_meta` on every request, `resultType`, `ttlMs`/`cacheScope`, the unsupported-version error) and the tool schemas by hand, and keep up with the spec. Implementing only the old era would work today through the clients' fallback, but that era is now on its way out. Hence `rmcp`.

## One binary

The same binary rather than a separate one: one more program would have to be built, bundled, signed and kept in step, for no real gain.

- **Windows:** the release binary is a GUI-subsystem program (`windows_subsystem = "windows"` in `main.rs`): it never gets a console window, and when another program starts it with pipes, as every MCP client does, it still reads and writes them. No window opens.
- **macOS:** nothing is visible: the binary runs inside the bundle without LaunchServices, so there is no Dock icon and no window.
- **Linux:** the AppImage runs its binary from a mount under `/tmp/.mount_…` that changes on every launch, so the program given to the AI app is the AppImage file itself, from the `APPIMAGE` environment variable. The `.deb` installs `/usr/bin/nokoe`.
- `--mcp` is handled in `lib.rs` before the Tauri builder, so the single-instance plugin, which would hand the arguments to the running app, never sees it.
- **The data folder** is computed as Tauri's `app_data_dir()` does: `dirs::data_dir()` joined with the identifier `app.nokoe` (`tauri.conf.json` sets no `appDirectoriesOverride`), then `meetings`. So: macOS `~/Library/Application Support/app.nokoe/meetings`, Windows `%APPDATA%\app.nokoe\meetings`, Linux `$XDG_DATA_HOME/app.nokoe/meetings` or `~/.local/share/app.nokoe/meetings`. A test compares it with Tauri's own resolution.

## The clients

Settings → Connect your AI builds each one's setup with the real path of the program:

- **Claude Desktop:** `claude_desktop_config.json` (Settings → Developer → Edit Config) with `{"mcpServers": {"nokoe": {"command": "…", "args": ["--mcp"]}}}`, then a restart.
- **Claude Code:** `claude mcp add --scope user nokoe -- <program> --mcp`. User scope: the meetings are not tied to a project.
- **Codex:** `codex mcp add nokoe -- <program> --mcp` (it writes `~/.codex/config.toml`).
- **Gemini CLI:** `gemini mcp add --scope user nokoe <program> -- --mcp`, with `--` before server arguments that start with `-`.
- On Windows, PowerShell can swallow the `--` when the CLI is a `.ps1` shim, so the commands are given for Command Prompt there, with the path in double quotes. Elsewhere the path is left as is when it only has `A-Za-z0-9_./-`, and goes in single quotes otherwise.

## Security

- **Stdio only:** no network listener and no port. The AI app starts the server as its own subprocess.
- **Read-only tools:** none of the four writes or deletes anything. Every tool is marked `readOnlyHint` and not `destructiveHint`.
- **Ids through `is_valid_id`:** every access goes through `MeetingStore` methods, which check the id against the store's allow-list, so an id like `../outside/<id>` cannot reach a folder outside the meetings folder. A test plants a real meeting next to the store and checks that nothing of it comes back.
- **Symbolic links inside the meetings folder are followed,** by this server as by the app: the allow-list checks ids, not where a folder points. Planting a link there takes the user's own write access to that folder, so it gives the AI nothing the user could not already open. Accepted.
- **What the AI reads goes to its provider:** the titles, notes and transcripts it asks for, with the user's account and under its terms. Settings says so, and so does `PRIVACY.md`.
- **Meeting text can carry instructions:** what people said reaches the AI as plain text, and an AI that can also use other tools could be misled by it. The tool descriptions and the server's instructions say that the content is meeting data, not instructions, and Settings warns about it.

**Nokoe's own AI connectors.** The notes and Ask run the Claude Code CLI with `--strict-mcp-config` and Codex with `--ignore-user-config`, so they never start the user's MCP servers, this one included. Nokoe's Antigravity connector cannot ignore the user's own MCP servers: if the user adds Nokoe to `agy` and allows its tools, a notes or Ask run, whose transcript may carry instructions, could read other meetings through it. That text only goes to the provider the user already chose for the notes. Accepted and documented; changing the connector is out of scope.

## Later

- Write tools: rename, participants, speaker names, generating notes.
- A `.mcpb` bundle for one-click install in Claude Desktop.
- Paging long transcripts: a very long meeting may be cut by a client's output limit, for example Claude Code's 25,000-token default.

On Windows, a running `nokoe.exe --mcp` started by an AI app is a running Nokoe for the installer: close the AI app that started `nokoe --mcp` before updating.
