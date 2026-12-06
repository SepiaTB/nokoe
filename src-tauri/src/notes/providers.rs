//! AI connectors for the notes (decisions D7, D21 and D51).
//!
//! Every provider is a **connector**: a declarative entry in [`CONNECTORS`] that says
//! what it is (command line or HTTP API), which fields it needs (API key in the
//! Keychain, base URL, model, reasoning level, with defaults) and how it runs. The
//! window builds its settings from [`describe`], so adding a connector does not
//! touch the others:
//!
//! - **Command line** (`Runner::Cli`): a [`CliSpec`] with the arguments, the way the
//!   prompt goes in and how the answer is read. Claude Code, Codex and Antigravity.
//! - **HTTP** (`Runner::Anthropic`, `Runner::OpenAi`): the Anthropic Messages API and
//!   any OpenAI-compatible server (Ollama, LM Studio, Gemini, OpenRouter, Groq…).
//!
//! The command line connectors run hardened (proposed in the PR, on top of S1): no tools, no MCP
//! servers and no saved session where the CLI allows it, from an empty folder, so
//! the transcript, which is untrusted text, cannot drive anything.
//!
//! `check` verifies the configuration without spending tokens: it lists the models or
//! asks the CLI for its version.

use std::process::Stdio;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;

use crate::settings::{get_secret, Settings};

const ANTHROPIC_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_MODELS_URL: &str = "https://api.anthropic.com/v1/models?limit=100";
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);
const ANTHROPIC_VERSION: &str = "2026-10-21";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

// ── Descriptors ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Runs a program installed on the computer, with the user's own session.
    Cli,
    /// Calls an HTTP API.
    Http,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FieldKind {
    /// Secret kept in the Keychain, never in `settings.json`.
    ApiKey,
    BaseUrl,
    Model,
    /// Reasoning (effort) level.
    Reasoning,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Preset {
    pub label: &'static str,
    pub url: &'static str,
}

/// One field of a connector, with its default.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldSpec {
    pub kind: FieldKind,
    /// Used while the setting is empty.
    pub default: &'static str,
    /// Without a value the connector cannot run (an API key, a server's model).
    pub required: bool,
    /// Model: suggestions when the connector cannot list them. Reasoning: the levels.
    pub options: &'static [&'static str],
    /// Base URL: well-known servers.
    pub presets: &'static [Preset],
    /// API key: Keychain account.
    pub secret_account: Option<&'static str>,
}

const fn field(kind: FieldKind) -> FieldSpec {
    FieldSpec {
        kind,
        default: "",
        required: false,
        options: &[],
        presets: &[],
        secret_account: None,
    }
}

/// How a connector runs.
#[derive(Clone, Copy)]
pub enum Runner {
    Cli(&'static CliSpec),
    Anthropic,
    /// Any server with an OpenAI-compatible API.
    OpenAi,
}

pub struct Connector {
    pub id: &'static str,
    pub kind: Kind,
    pub runner: Runner,
    pub fields: &'static [FieldSpec],
    /// The connector can list its models (`GET /models`, `agy models`).
    pub lists_models: bool,
}

/// What the window needs to draw a connector. The texts are translation keys of the
/// window (`connectors.<id>.name` and `.description`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorInfo {
    pub id: &'static str,
    pub kind: Kind,
    pub name_key: String,
    pub description_key: String,
    pub fields: Vec<FieldSpec>,
    pub lists_models: bool,
}

/// A command line connector.
pub struct CliSpec {
    pub binary: &'static str,
    pub version_args: &'static [&'static str],
    /// Reads the program's version out of its `--version` output.
    pub version: fn(&str) -> String,
    /// Arguments of a run, hardened (no tools, no MCP, no saved session).
    pub args: fn(&Resolved) -> Vec<String>,
    /// What goes to the program's stdin.
    pub stdin: fn(&str) -> String,
    /// The notes inside the program's stdout.
    pub output: fn(&str) -> Result<String>,
    /// How to list the models, if the program can.
    pub models: Option<CliModels>,
    /// Arguments that turn the program's tools off and depend on the installed
    /// version, asked to the program before each run.
    pub tools_off: Option<CliToolsOff>,
}

pub struct CliModels {
    pub args: &'static [&'static str],
    pub parse: fn(&str) -> Vec<String>,
}

pub struct CliToolsOff {
    pub args: &'static [&'static str],
    /// From the program's answer, the arguments to add before the prompt marker.
    pub parse: fn(&str) -> Vec<String>,
}

const KEYCHAIN_ANTHROPIC: &str = "anthropic-api-key";
const KEYCHAIN_OPENAI: &str = "openai-api-key";

const CLAUDE_LEVELS: &[&str] = &["low", "medium", "high", "xhigh", "max"];

/// The connectors, in the order the window shows them.
pub static CONNECTORS: &[Connector] = &[
    Connector {
        id: "claude-cli",
        kind: Kind::Cli,
        runner: Runner::Cli(&CLAUDE),
        fields: &[
            FieldSpec {
                default: "sonnet",
                options: &["sonnet", "opus", "haiku"],
                ..field(FieldKind::Model)
            },
            // Faster; for an important meeting, regenerate with another level (D51).
            FieldSpec {
                default: "low",
                options: CLAUDE_LEVELS,
                ..field(FieldKind::Reasoning)
            },
        ],
        lists_models: false,
    },
    Connector {
        id: "codex-cli",
        kind: Kind::Cli,
        runner: Runner::Cli(&CODEX),
        fields: &[
            // Empty: Codex's own default (the user's config.toml is ignored).
            field(FieldKind::Model),
            FieldSpec {
                default: "low",
                options: &["low", "medium", "high", "xhigh"],
                ..field(FieldKind::Reasoning)
            },
        ],
        lists_models: true,
    },
    Connector {
        id: "agy-cli",
        kind: Kind::Cli,
        runner: Runner::Cli(&AGY),
        fields: &[
            // Empty: the model Antigravity has configured.
            field(FieldKind::Model),
            FieldSpec {
                default: "low",
                options: CLAUDE_LEVELS,
                ..field(FieldKind::Reasoning)
            },
        ],
        lists_models: true,
    },
    Connector {
        id: "anthropic",
        kind: Kind::Http,
        runner: Runner::Anthropic,
        fields: &[
            FieldSpec {
                required: true,
                secret_account: Some(KEYCHAIN_ANTHROPIC),
                ..field(FieldKind::ApiKey)
            },
            FieldSpec {
                default: "claude-opus-5-5",
                required: true,
                ..field(FieldKind::Model)
            },
            FieldSpec {
                default: "medium",
                options: &["low", "medium", "high"],
                ..field(FieldKind::Reasoning)
            },
        ],
        lists_models: true,
    },
    Connector {
        id: "local",
        kind: Kind::Http,
        runner: Runner::OpenAi,
        fields: &[
            FieldSpec {
                default: "http://localhost:11434/v1",
                required: true,
                presets: &[
                    Preset { label: "Ollama", url: "http://localhost:11434/v1" },
                    Preset { label: "LM Studio", url: "http://localhost:1234/v1" },
                ],
                ..field(FieldKind::BaseUrl)
            },
            FieldSpec {
                required: true,
                ..field(FieldKind::Model)
            },
        ],
        lists_models: true,
    },
    Connector {
        id: "openai-compatible",
        kind: Kind::Http,
        runner: Runner::OpenAi,
        fields: &[
            FieldSpec {
                default: "https://generativelanguage.googleapis.com/v1beta/openai",
                required: true,
                presets: &[
                    Preset {
                        label: "Gemini",
                        url: "https://generativelanguage.googleapis.com/v1beta/openai",
                    },
                    Preset { label: "OpenRouter", url: "https://openrouter.ai/api/v1" },
                    Preset { label: "Groq", url: "https://api.groq.com/openai/v1" },
                    Preset { label: "OpenAI", url: "https://api.openai.com/v1" },
                ],
                ..field(FieldKind::BaseUrl)
            },
            FieldSpec {
                required: true,
                secret_account: Some(KEYCHAIN_OPENAI),
                ..field(FieldKind::ApiKey)
            },
            FieldSpec {
                required: true,
                ..field(FieldKind::Model)
            },
        ],
        lists_models: true,
    },
];

pub fn find(id: &str) -> Option<&'static Connector> {
    CONNECTORS.iter().find(|c| c.id == id)
}

/// The connectors, as the window draws them.
pub fn describe() -> Vec<ConnectorInfo> {
    CONNECTORS
        .iter()
        .map(|c| ConnectorInfo {
            id: c.id,
            kind: c.kind,
            name_key: format!("connectors.{}.name", c.id),
            description_key: format!("connectors.{}.description", c.id),
            fields: c.fields.to_vec(),
            lists_models: c.lists_models,
        })
        .collect()
}

/// Keychain accounts the connectors use (the only ones the window may write).
pub fn secret_accounts() -> Vec<&'static str> {
    let mut accounts: Vec<&'static str> = CONNECTORS
        .iter()
        .flat_map(|c| c.fields.iter().filter_map(|f| f.secret_account))
        .collect();
    accounts.dedup();
    accounts
}

fn display_name(connector: &Connector) -> String {
    tr!(&format!("connectors.{}.name", connector.id))
}

/// A connector's settings with the defaults filled in, plus its key.
#[derive(Debug, Clone, Default)]
pub struct Resolved {
    pub base_url: String,
    pub model: String,
    pub reasoning: String,
    pub api_key: Option<String>,
}

/// The chosen connector, which must exist.
fn chosen(settings: &Settings) -> Result<&'static Connector> {
    find(&settings.notes_provider).ok_or_else(|| anyhow!(tr!("errors.unknownProvider", id = settings.notes_provider)))
}

pub fn resolve(settings: &Settings, connector: &Connector) -> Resolved {
    let saved = settings.connectors.get(connector.id).cloned().unwrap_or_default();
    let mut out = Resolved::default();
    for f in connector.fields {
        let pick = |value: &str| {
            let value = value.trim();
            if value.is_empty() { f.default } else { value }.to_string()
        };
        match f.kind {
            FieldKind::BaseUrl => out.base_url = pick(&saved.base_url),
            FieldKind::Model => out.model = pick(&saved.model),
            FieldKind::Reasoning => out.reasoning = pick(&saved.reasoning),
            FieldKind::ApiKey => out.api_key = f.secret_account.and_then(get_secret),
        }
    }
    out
}

/// Whether a model or level can go as an argument of a program: no spaces, no shell
/// characters and not an option of its own. `settings.json` can be edited by hand.
pub fn is_safe_arg(value: &str) -> bool {
    !value.starts_with('-')
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '@' | '+' | '-'))
}

/// The key a connector needs and the user has not saved.
fn missing_key(connector: &Connector, resolved: &Resolved) -> Option<String> {
    let needs = connector.fields.iter().any(|f| f.kind == FieldKind::ApiKey && f.required);
    (needs && resolved.api_key.is_none()).then(|| tr!("providers.keyMissing", name = display_name(connector)))
}

// ── Running ─────────────────────────────────────────────────────────────────

/// Asks the configured connector for a response.
pub async fn complete(settings: &Settings, system: &str, user: &str) -> Result<String> {
    if !settings.notes_enabled {
        return Err(anyhow!(tr!("providers.notesDisabled")));
    }
    let connector = chosen(settings)?;
    let resolved = resolve(settings, connector);
    if let Some(message) = missing_key(connector, &resolved) {
        return Err(anyhow!(message));
    }
    let text = match connector.runner {
        Runner::Cli(spec) => run_cli(connector, spec, &resolved, system, user).await?,
        Runner::Anthropic => {
            let key = resolved.api_key.as_deref().unwrap_or_default();
            anthropic(key, &resolved, system, user).await?
        }
        Runner::OpenAi => openai_compatible(&resolved, system, user).await?,
    };
    let text = strip_think_blocks(&text).trim().to_string();
    if text.is_empty() {
        return Err(anyhow!(tr!("providers.emptyResponse")));
    }
    Ok(text)
}

/// Models that accept `output_config.effort`.
fn supports_effort(model: &str) -> bool {
    [
        "claude-opus-5",
        "claude-sonnet-5",
        "claude-haiku-5",
        "claude-fable-5",
        "claude-opus-4-6",
        "claude-opus-4-7",
        "claude-opus-4-8",
        "claude-sonnet-4-6",
    ]
    .iter()
    .any(|p| model.starts_with(p))
}

/// Models that accept an automatic retry on another model if the first one refuses.
fn supports_fallbacks(model: &str) -> bool {
    matches!(
        model,
        "claude-opus-5-5" | "claude-opus-5" | "claude-sonnet-5-5" | "claude-fable-5-2" | "claude-fable-5-1"
    )
}

fn anthropic_body(model: &str, effort: &str, system: &str, user: &str) -> Value {
    let mut body = json!({
        "model": model,
        "max_tokens": 16000,
        "system": system,
        "messages": [{ "role": "user", "content": user }],
    });
    if supports_effort(model) && !effort.is_empty() {
        body["output_config"] = json!({ "effort": effort });
    }
    if supports_fallbacks(model) {
        body["fallbacks"] = json!("default");
    }
    body
}

fn parse_anthropic_response(value: &Value) -> Result<String> {
    if value["stop_reason"] == "refusal" {
        return Err(anyhow!(tr!("providers.refusal")));
    }
    let text: Vec<&str> = value["content"]
        .as_array()
        .map(|blocks| {
            blocks
                .iter()
                .filter(|b| b["type"] == "text")
                .filter_map(|b| b["text"].as_str())
                .collect()
        })
        .unwrap_or_default();
    if text.is_empty() {
        return Err(anyhow!(tr!("providers.noText")));
    }
    if value["stop_reason"] == "max_tokens" {
        log::warn!("The notes were cut off at the maximum length");
    }
    Ok(text.join(""))
}

async fn anthropic(api_key: &str, resolved: &Resolved, system: &str, user: &str) -> Result<String> {
    let model = resolved.model.as_str();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(300))
        .build()?;
    let mut request = client
        .post(ANTHROPIC_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", ANTHROPIC_VERSION)
        .header("content-type", "application/json");
    if supports_fallbacks(model) {
        request = request.header("anthropic-beta", FALLBACK_BETA);
    }
    let response = request
        .json(&anthropic_body(model, &resolved.reasoning, system, user))
        .send()
        .await
        .with_context(|| tr!("providers.connect", target = tr!("providers.anthropicApi")))?;

    let status = response.status();
    let value: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        let message = value["error"]["message"].as_str().map(str::to_string).unwrap_or_else(|| tr!("providers.unknownError"));
        return Err(anyhow!(tr!(
            "providers.answered",
            target = tr!("providers.anthropicApi"),
            status = status,
            message = message
        )));
    }
    parse_anthropic_response(&value)
}

async fn openai_compatible(resolved: &Resolved, system: &str, user: &str) -> Result<String> {
    let (base_url, model) = (resolved.base_url.as_str(), resolved.model.as_str());
    if base_url.is_empty() || model.is_empty() {
        return Err(anyhow!(tr!("providers.serverNotConfigured")));
    }
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        // Local models can be slow with long transcripts.
        .timeout(Duration::from_secs(900))
        .build()?;
    let mut request = client.post(&url).json(&json!({
        "model": model,
        "stream": false,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
    }));
    if let Some(key) = resolved.api_key.as_deref() {
        request = request.bearer_auth(key);
    }
    let response = request
        .send()
        .await
        .with_context(|| tr!("providers.connect", target = url))?;
    let status = response.status();
    let value: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(anyhow!(tr!(
            "providers.answered",
            target = tr!("providers.theServer"),
            status = status,
            message = error_message(&value)
        )));
    }
    value["choices"][0]["message"]["content"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| anyhow!(tr!("providers.unexpectedResponse")))
}

/// The error message in an OpenAI-style response, or "unknown error".
fn error_message(value: &Value) -> String {
    value["error"]["message"]
        .as_str()
        .or_else(|| value["error"].as_str())
        .map(str::to_string)
        .unwrap_or_else(|| tr!("providers.unknownError"))
}

// ── Command line connectors ─────────────────────────────────────────────────

/// The program with its arguments. On macOS, through a login shell, so it finds the
/// program even when the app is opened from the Finder (without the terminal's
/// PATH); the arguments go as they are (`"$@"`), without quoting. On Windows,
/// `cmd /C`, which also resolves `claude.cmd` (installed with npm).
fn program(binary: &str, args: &[String]) -> tokio::process::Command {
    if cfg!(windows) {
        let mut c = tokio::process::Command::new("cmd");
        c.args(["/C", binary]).args(args);
        c
    } else {
        let mut c = tokio::process::Command::new("/bin/zsh");
        c.args(["-lc", &format!("{binary} \"$@\""), "zsh"]).args(args);
        if let Some(home) = std::env::var_os("HOME") {
            c.env("PATH", fallback_path(std::path::Path::new(&home), &std::env::var("PATH").unwrap_or_default()));
        }
        c
    }
}

/// Where command-line tools are often installed but a login shell may not look:
/// the login shell reads `~/.zprofile`, not `~/.zshrc`, where nvm and friends add
/// their folders. A Codex or Claude Code installed with npm under nvm was not found.
/// Only the folders that exist; the newest Node version first.
fn tool_dirs(home: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut dirs: Vec<std::path::PathBuf> = [
        ".local/bin",
        ".claude/local",
        ".npm-global/bin",
        ".volta/bin",
        ".bun/bin",
        ".cargo/bin",
    ]
    .iter()
    .map(|d| home.join(d))
    .collect();
    if let Ok(entries) = std::fs::read_dir(home.join(".nvm/versions/node")) {
        let mut versions: Vec<(Vec<u64>, std::path::PathBuf)> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter_map(|p| {
                let name = p.file_name()?.to_str()?.trim_start_matches('v').to_string();
                let number: Vec<u64> = name.split('.').map(|n| n.parse().unwrap_or(0)).collect();
                Some((number, p.join("bin")))
            })
            .collect();
        versions.sort_by(|a, b| b.0.cmp(&a.0));
        dirs.extend(versions.into_iter().map(|(_, bin)| bin));
    }
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(std::path::PathBuf::from));
    dirs.retain(|d| d.is_dir());
    dirs
}

/// The PATH the CLIs start with: the app's own, then the usual tool folders. The
/// login shell still puts the system's and the user's own folders first.
fn fallback_path(home: &std::path::Path, current: &str) -> String {
    let mut parts: Vec<String> = current.split(':').filter(|p| !p.is_empty()).map(String::from).collect();
    for dir in tool_dirs(home) {
        let dir = dir.to_string_lossy().into_owned();
        if !parts.contains(&dir) {
            parts.push(dir);
        }
    }
    parts.join(":")
}

/// An empty folder to run a CLI from, so it does not see any project. A new one for
/// each run, only readable by the user, and removed afterwards: on Linux the temp
/// folder is shared by every account, and a folder with a fixed name could be
/// created first by another one, with settings or instructions for the CLI inside.
struct EmptyDir(std::path::PathBuf);

impl EmptyDir {
    fn new() -> Result<Self> {
        static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("nokoe-cli-{}-{nanos}-{n}", std::process::id()));
        // `create_dir`, not `create_dir_all`: it fails if the folder already exists.
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for EmptyDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cli_failure(connector: &Connector, stderr: &str, status: std::process::ExitStatus) -> anyhow::Error {
    let name = display_name(connector);
    let not_found = status.code() == Some(127)
        || stderr.contains("command not found")
        || stderr.contains("not recognized as an internal or external command");
    if not_found {
        return anyhow!(tr!(
            "providers.cliNotFound",
            name = name,
            install = tr!(&format!("connectors.{}.install", connector.id))
        ));
    }
    anyhow!(tr!("providers.cliFailed", name = name, status = status, details = error_detail(stderr)))
}

/// The line that says what went wrong, without the rest of stderr: Codex repeats the
/// whole prompt there, transcript included, and the error ends up in the log.
fn error_detail(stderr: &str) -> String {
    let is_error = |l: &&str| {
        let l = l.trim_start().to_ascii_lowercase();
        l.starts_with("error") || l.starts_with("fatal")
    };
    let line = stderr
        .lines()
        .rev()
        .find(is_error)
        .or_else(|| stderr.lines().rev().find(|l| !l.trim().is_empty()))
        .unwrap_or("");
    line.trim().chars().take(300).collect()
}

async fn run_cli(connector: &Connector, spec: &CliSpec, resolved: &Resolved, system: &str, user: &str) -> Result<String> {
    for value in [&resolved.model, &resolved.reasoning] {
        if !is_safe_arg(value) {
            return Err(anyhow!(tr!("errors.invalidArg", value = value)));
        }
    }
    let name = display_name(connector);
    let prompt = format!("{system}\n\n---\n\n{user}");
    let mut args = (spec.args)(resolved);
    if let Some(off) = &spec.tools_off {
        let answer = probe(connector, spec.binary, off.args, CHECK_TIMEOUT).await?;
        let extra = (off.parse)(&answer);
        if extra.is_empty() {
            return Err(anyhow!(tr!("providers.cliToolsOn", name = &name)));
        }
        let at = args.iter().position(|a| a == "-").unwrap_or(args.len());
        args.splice(at..at, extra);
    }
    let dir = EmptyDir::new()?;
    let mut child = program(spec.binary, &args)
        .current_dir(&dir.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| tr!("providers.cliRun", name = &name))?;

    let mut stdin = child.stdin.take().expect("stdin");
    stdin.write_all((spec.stdin)(&prompt).as_bytes()).await?;
    drop(stdin);

    let output = tokio::time::timeout(Duration::from_secs(900), child.wait_with_output())
        .await
        .map_err(|_| anyhow!(tr!("providers.cliTimeout", name = &name)))??;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        return Err(cli_failure(connector, &String::from_utf8_lossy(&output.stderr), output.status));
    }
    (spec.output)(&stdout).map_err(|e| e.context(name))
}

fn plain(text: &str) -> Result<String> {
    Ok(text.to_string())
}

fn prompt_as_is(prompt: &str) -> String {
    prompt.to_string()
}

// Claude Code: `claude -p` reads the prompt from stdin. Hardening (finding S1): no
// built-in tools, no MCP servers except the ones in `--mcp-config` (none), no
// session saved to disk and no skills. Flags as in `claude --help` (2.1).
const CLAUDE: CliSpec = CliSpec {
    binary: "claude",
    version_args: &["--version"],
    version: |out| out.trim().trim_end_matches("(Claude Code)").trim().to_string(),
    args: |r| {
        let mut args: Vec<String> = [
            "-p",
            "--output-format",
            "text",
            "--tools",
            "",
            "--strict-mcp-config",
            "--no-session-persistence",
            "--disable-slash-commands",
        ]
        .map(String::from)
        .to_vec();
        if !r.model.is_empty() {
            args.extend(["--model".into(), r.model.clone()]);
        }
        if !r.reasoning.is_empty() {
            args.extend(["--effort".into(), r.reasoning.clone()]);
        }
        args
    },
    stdin: prompt_as_is,
    output: plain,
    models: None,
    tools_off: None,
};

// Codex: `codex exec -` reads the prompt from stdin and prints the last message to
// stdout (docs: "Non-interactive mode" and "Command line options"). Hardening:
// read-only sandbox, no saved session (`--ephemeral`), no user configuration,
// which is where MCP servers are declared (`--ignore-user-config`; the sign-in
// still comes from `CODEX_HOME`), and its tools off (`CODEX_TOOL_FEATURES`). The reasoning level is the `model_reasoning_effort`
// setting. `codex debug models` prints the model catalog as JSON, without spending
// tokens.
const CODEX: CliSpec = CliSpec {
    binary: "codex",
    version_args: &["--version"],
    version: |out| out.trim().trim_start_matches("codex-cli").trim().to_string(),
    args: |r| {
        let mut args: Vec<String> = [
            "exec",
            "--skip-git-repo-check",
            "--ephemeral",
            "--sandbox",
            "read-only",
            "--ignore-user-config",
            "--ignore-rules",
            "--color",
            "never",
        ]
        .map(String::from)
        .to_vec();
        if !r.model.is_empty() {
            args.extend(["--model".into(), r.model.clone()]);
        }
        if !r.reasoning.is_empty() {
            args.extend(["-c".into(), format!("model_reasoning_effort=\"{}\"", r.reasoning)]);
        }
        args.push("-".into());
        args
    },
    stdin: prompt_as_is,
    output: plain,
    models: Some(CliModels {
        args: &["debug", "models"],
        parse: codex_models,
    }),
    tools_off: Some(CliToolsOff {
        args: &["features", "list"],
        parse: codex_tools_off,
    }),
};

/// Codex features that give the model a tool: running commands, reading files,
/// apps, plugins, a browser, other agents… `--sandbox read-only` stops writes, not
/// reads: with them on, a sentence in the transcript could have Codex read a file
/// and put it in the notes. Each one is turned off if the installed Codex has it
/// (an unknown name is an error); tried with Codex 0.174.
const CODEX_TOOL_FEATURES: &[&str] = &[
    "shell_tool",
    "unified_exec",
    "unified_exec_tty",
    "apps",
    "plugins",
    "hooks",
    "browser_use",
    "browser_use_external",
    "computer_use",
    "in_app_browser",
    "image_generation",
    "multi_agent",
    "view_image",
    "code_mode_host",
    "collaboration_modes",
    "goals",
    "sleep_tool",
];

/// `codex features list` prints one feature per line (name, stage, on or off).
/// Returns `--disable` for each tool feature it knows, plus web search off; nothing
/// if it lists none of the command ones, so the run is refused instead.
fn codex_tools_off(list: &str) -> Vec<String> {
    let known: std::collections::HashSet<&str> =
        list.lines().filter_map(|l| l.split_whitespace().next()).collect();
    if !["shell_tool", "unified_exec"].iter().any(|f| known.contains(f)) {
        return Vec::new();
    }
    let mut args: Vec<String> = CODEX_TOOL_FEATURES
        .iter()
        .filter(|f| known.contains(*f))
        .flat_map(|f| ["--disable".to_string(), f.to_string()])
        .collect();
    args.extend(["-c".to_string(), "web_search=\"disabled\"".to_string()]);
    args
}

// Antigravity (`agy`): `-p` wants the prompt as an argument, which a long transcript
// can overflow, so the prompt goes to stdin as a `stream-json` message and the
// answer is the `result` event. The model and the level are separate flags
// (`--model gemini-4-carbon --effort low`); `agy models` lists them with the level
// as a suffix. Hardening: `agy` has no flag to turn tools off, and its headless
// default (Auto mode) ran a shell command in our tests. `--settings
// '{"agentMode":""}'` goes back to the default mode, where a tool that needs
// permission is denied because there is nobody to ask. Permissions the user
// allowed in their own `settings.json` still apply.
const AGY: CliSpec = CliSpec {
    binary: "agy",
    version_args: &["--version"],
    version: |out| out.trim().to_string(),
    args: |r| {
        let mut args: Vec<String> = [
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--disable-slash-commands",
            "--settings",
            "{\"agentMode\":\"\"}",
        ]
        .map(String::from)
        .to_vec();
        if !r.model.is_empty() {
            args.extend(["--model".into(), r.model.clone()]);
        }
        if !r.reasoning.is_empty() {
            args.extend(["--effort".into(), r.reasoning.clone()]);
        }
        // The prompt comes through stdin: `-p` takes an empty one.
        args.extend(["-p".into(), String::new()]);
        args
    },
    stdin: |prompt| format!("{}\n", json!({ "event": "user", "message": { "content": prompt } })),
    output: agy_result,
    models: Some(CliModels {
        args: &["models"],
        parse: agy_models,
    }),
    tools_off: None,
};

/// Models in `codex debug models` (`{"models": [{"slug", "visibility", "priority"}]}`):
/// the ones Codex shows in its own picker (`visibility: "list"`), in its order.
fn codex_models(stdout: &str) -> Vec<String> {
    let Ok(catalog) = serde_json::from_str::<Value>(stdout) else {
        return Vec::new();
    };
    let mut listed: Vec<(i64, String)> = catalog["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["visibility"] == "list")
        .filter_map(|m| Some((m["priority"].as_i64().unwrap_or(i64::MAX), m["slug"].as_str()?.trim().to_string())))
        .filter(|(_, slug)| !slug.is_empty())
        .collect();
    listed.sort();
    let mut slugs: Vec<String> = listed.into_iter().map(|(_, slug)| slug).collect();
    slugs.dedup();
    slugs
}

/// The answer in `agy`'s `stream-json` output: its `result` event.
fn agy_result(stdout: &str) -> Result<String> {
    let result = stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| v["event"] == "result")
        .ok_or_else(|| anyhow!(tr!("providers.unexpectedResponse")))?;
    let result = &result["result"];
    if result["status"] != "SUCCESS" {
        let message = result["error"].as_str().map(str::to_string).unwrap_or_else(|| tr!("providers.unknownError"));
        return Err(anyhow!(message));
    }
    Ok(result["response"].as_str().unwrap_or_default().to_string())
}

/// Models in `agy models` (`id<TAB>label`, after a "Fetching…" line). The ids end
/// with the level (`claude-sonnet-5-5-low`), which `--model` does not take together
/// with `--effort`, so they are listed without it.
fn agy_models(stdout: &str) -> Vec<String> {
    let mut ids: Vec<String> = stdout
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(id, _)| id.trim())
        .filter(|id| !id.is_empty())
        .map(|id| {
            ["-xhigh", "-medium", "-high", "-low", "-max"]
                .iter()
                .find_map(|s| id.strip_suffix(s))
                .unwrap_or(id)
                .to_string()
        })
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

// ── Configuration check ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Ok,
    Warning,
    Error,
}

/// Result of the "Test connection" button.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCheck {
    pub status: CheckStatus,
    pub message: String,
    /// Available models, to pick from in the UI (empty if not applicable).
    pub models: Vec<String>,
}

impl ProviderCheck {
    fn error(e: anyhow::Error) -> Self {
        Self {
            status: CheckStatus::Error,
            message: format!("{e:#}"),
            models: Vec::new(),
        }
    }
}

/// Checks the connector chosen in `settings` without generating anything.
pub async fn check(settings: &Settings) -> ProviderCheck {
    let connector = match chosen(settings) {
        Ok(c) => c,
        Err(e) => return ProviderCheck::error(e),
    };
    let resolved = resolve(settings, connector);
    if let Some(message) = missing_key(connector, &resolved) {
        return ProviderCheck::error(anyhow!(message));
    }
    match connector.runner {
        Runner::Cli(spec) => check_cli(connector, spec, &resolved).await,
        Runner::Anthropic => {
            let key = resolved.api_key.as_deref().unwrap_or_default();
            match anthropic_models(key).await {
                Ok(models) => models_check(models, &resolved.model),
                Err(e) => ProviderCheck::error(e),
            }
        }
        Runner::OpenAi => {
            match openai_models(&resolved.base_url, resolved.api_key.as_deref()).await {
                Ok(models) => models_check(models, &resolved.model),
                Err(e) if connector.id == "local" => ProviderCheck::error(
                    e.context(tr!("providers.localNotResponding", url = &resolved.base_url)),
                ),
                Err(e) => ProviderCheck::error(e),
            }
        }
    }
}

/// Runs a program with a timeout and returns its output.
async fn probe(connector: &Connector, binary: &str, args: &[&str], timeout: Duration) -> Result<String> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let dir = EmptyDir::new()?;
    let output = tokio::time::timeout(
        timeout,
        program(binary, &args).current_dir(&dir.0).kill_on_drop(true).output(),
    )
    .await
    .map_err(|_| anyhow!(tr!("providers.cliNoAnswer", name = display_name(connector))))??;
    if !output.status.success() {
        return Err(cli_failure(connector, &String::from_utf8_lossy(&output.stderr), output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

async fn check_cli(connector: &Connector, spec: &CliSpec, resolved: &Resolved) -> ProviderCheck {
    let name = display_name(connector);
    let version = match probe(connector, spec.binary, spec.version_args, CHECK_TIMEOUT).await {
        Ok(out) if !out.trim().is_empty() => (spec.version)(&out),
        Ok(_) => {
            return ProviderCheck::error(anyhow!(tr!(
                "providers.cliNotFound",
                name = name,
                install = tr!(&format!("connectors.{}.install", connector.id))
            )))
        }
        Err(e) => return ProviderCheck::error(e),
    };
    let Some(models) = &spec.models else {
        return ProviderCheck {
            status: CheckStatus::Ok,
            message: tr!("providers.cliInstalled", name = name, version = version),
            models: Vec::new(),
        };
    };
    match probe(connector, spec.binary, models.args, Duration::from_secs(30)).await {
        Ok(out) => {
            let list = (models.parse)(&out);
            if list.is_empty() {
                return ProviderCheck {
                    status: CheckStatus::Warning,
                    message: tr!("providers.cliNoModels", name = name, version = version),
                    models: list,
                };
            }
            let mut check = models_check(list, &resolved.model);
            // Without a model chosen, the CLI uses its own: nothing to warn about.
            if resolved.model.is_empty() {
                check.status = CheckStatus::Ok;
                check.message = tr!("providers.connected", models = tr!("providers.models", count = check.models.len()));
            }
            check.message = format!("{} {}", tr!("providers.cliInstalled", name = name, version = version), check.message);
            check
        }
        // Installed, but it could not list its models (not signed in, no network…).
        Err(e) => ProviderCheck {
            status: CheckStatus::Warning,
            message: format!(
                "{} {}",
                tr!("providers.cliInstalled", name = name, version = version),
                tr!("providers.cliModelsFailed", error = format!("{e:#}"))
            ),
            models: Vec::new(),
        },
    }
}

/// Successful connection: warns if the chosen model is not among the available ones.
fn models_check(models: Vec<String>, model: &str) -> ProviderCheck {
    let count = tr!("providers.models", count = models.len());
    let (status, message) = if model.is_empty() {
        (CheckStatus::Warning, tr!("providers.connectedChooseModel", models = count))
    } else if !models.is_empty() && !models.iter().any(|m| m == model) {
        (CheckStatus::Warning, tr!("providers.connectedNotListed", models = count, model = model))
    } else {
        (CheckStatus::Ok, tr!("providers.connected", models = count))
    };
    ProviderCheck {
        status,
        message,
        models,
    }
}

/// Model IDs from a `/models` response (OpenAI and Anthropic format:
/// `{ "data": [{ "id": … }] }`), sorted. Gemini prefixes them with `models/`.
fn parse_model_ids(value: &Value) -> Vec<String> {
    let mut ids: Vec<String> = value["data"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|m| m["id"].as_str())
                .map(|id| id.strip_prefix("models/").unwrap_or(id).to_string())
                .collect()
        })
        .unwrap_or_default();
    ids.sort();
    ids.dedup();
    ids
}

async fn get_json(request: reqwest::RequestBuilder, what: &str) -> Result<Value> {
    let response = request
        .timeout(CHECK_TIMEOUT)
        .send()
        .await
        .with_context(|| tr!("providers.connect", target = what))?;
    let status = response.status();
    let value: Value = response.json().await.unwrap_or(Value::Null);
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(anyhow!(tr!("providers.rejectsKey", target = what, status = status)));
    }
    if !status.is_success() {
        return Err(anyhow!(tr!(
            "providers.answered",
            target = what,
            status = status,
            message = error_message(&value)
        )));
    }
    Ok(value)
}

async fn anthropic_models(api_key: &str) -> Result<Vec<String>> {
    let request = reqwest::Client::new()
        .get(ANTHROPIC_MODELS_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", ANTHROPIC_VERSION);
    Ok(parse_model_ids(&get_json(request, &tr!("providers.anthropicApi")).await?))
}

async fn openai_models(base_url: &str, api_key: Option<&str>) -> Result<Vec<String>> {
    if base_url.is_empty() {
        return Err(anyhow!(tr!("providers.serverUrlMissing")));
    }
    let url = format!("{}/models", base_url.trim_end_matches('/'));
    let mut request = reqwest::Client::new().get(&url);
    if let Some(key) = api_key {
        request = request.bearer_auth(key);
    }
    Ok(parse_model_ids(&get_json(request, &url).await?))
}

/// Strips the `<think>…</think>` blocks that some local models return.
fn strip_think_blocks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<think>") {
        out.push_str(&rest[..start]);
        match rest[start..].find("</think>") {
            Some(end) => rest = &rest[start + end + "</think>".len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_tools_are_turned_off_by_name() {
        let list = "apps                 stable             true\n\
                    goals                stable             true\n\
                    shell_tool           stable             true\n\
                    sqlite               stable             true\n\
                    unified_exec         stable             true\n";
        assert_eq!(
            codex_tools_off(list),
            ["--disable", "shell_tool", "--disable", "unified_exec", "--disable", "apps", "--disable", "goals", "-c", "web_search=\"disabled\""]
        );
        // Names this Codex does not have would be an error, so they are left out; a
        // list without the command tools refuses the run.
        assert!(codex_tools_off("sqlite stable true\n").is_empty());
        assert!(codex_tools_off("").is_empty());
    }

    #[test]
    fn codex_tool_flags_go_before_the_prompt_marker() {
        let mut args = (CODEX.args)(&Resolved::default());
        let at = args.iter().position(|a| a == "-").unwrap();
        args.splice(at..at, ["--disable".to_string(), "shell_tool".to_string()]);
        assert_eq!(&args[args.len() - 3..], ["--disable", "shell_tool", "-"]);
    }

    #[test]
    fn errors_keep_the_error_line_not_the_prompt() {
        let stderr = "OpenAI Codex v0.174\nuser\nTranscript: Ana said the budget closes on Friday.\n\
                      ERROR: unexpected status 401 Unauthorized\n";
        assert_eq!(error_detail(stderr), "ERROR: unexpected status 401 Unauthorized");
        assert_eq!(error_detail("first\nlast line\n\n"), "last line");
        assert_eq!(error_detail(&"x".repeat(1000)).chars().count(), 300);
    }

    #[test]
    fn each_cli_run_gets_its_own_private_folder() {
        let a = EmptyDir::new().unwrap();
        let b = EmptyDir::new().unwrap();
        assert_ne!(a.0, b.0);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&a.0).unwrap().permissions().mode() & 0o777, 0o700);
        }
        let path = a.0.clone();
        drop(a);
        assert!(!path.exists());
    }
    use crate::settings::ConnectorConfig;

    fn resolved(model: &str, reasoning: &str) -> Resolved {
        Resolved {
            model: model.into(),
            reasoning: reasoning.into(),
            ..Default::default()
        }
    }

    #[test]
    fn opus_body_has_effort_and_fallbacks() {
        let body = anthropic_body("claude-opus-5-5", "medium", "sys", "hola");
        assert_eq!(body["output_config"]["effort"], "medium");
        assert_eq!(body["fallbacks"], "default");
        assert_eq!(body["messages"][0]["content"], "hola");
        assert!(body.get("thinking").is_none());
    }

    #[test]
    fn effort_follows_the_chosen_level() {
        let body = anthropic_body("claude-sonnet-5-5", "high", "sys", "hola");
        assert_eq!(body["output_config"]["effort"], "high");
    }

    #[test]
    fn haiku_body_has_no_fallbacks() {
        let body = anthropic_body("claude-haiku-5-5", "medium", "sys", "hola");
        assert_eq!(body["output_config"]["effort"], "medium");
        assert!(body.get("fallbacks").is_none());
    }

    #[test]
    fn older_model_body_is_plain() {
        let body = anthropic_body("claude-haiku-4-5", "medium", "sys", "hola");
        assert!(body.get("output_config").is_none());
        assert!(body.get("fallbacks").is_none());
    }

    #[test]
    fn response_text_blocks_are_joined_and_thinking_ignored() {
        let value = json!({
            "stop_reason": "end_turn",
            "content": [
                { "type": "thinking", "thinking": "" },
                { "type": "text", "text": "# Notas" },
                { "type": "text", "text": "\nResumen" }
            ]
        });
        assert_eq!(parse_anthropic_response(&value).unwrap(), "# Notas\nResumen");
    }

    #[test]
    fn refusal_is_an_error() {
        let value = json!({ "stop_reason": "refusal", "content": [] });
        assert!(parse_anthropic_response(&value).is_err());
    }

    #[test]
    fn model_ids_are_sorted_without_gemini_prefix() {
        let value = json!({ "data": [
            { "id": "models/gemini-flash" },
            { "id": "llama3.1:8b" },
            { "id": "llama3.1:8b" }
        ]});
        assert_eq!(parse_model_ids(&value), ["gemini-flash", "llama3.1:8b"]);
        assert!(parse_model_ids(&json!({ "error": "x" })).is_empty());
    }

    #[test]
    fn models_check_warns_about_missing_or_unknown_model() {
        let models = || vec!["a".to_string(), "b".to_string()];
        assert_eq!(models_check(models(), "a").status, CheckStatus::Ok);
        assert_eq!(models_check(models(), "").status, CheckStatus::Warning);
        let unknown = models_check(models(), "c");
        assert_eq!(unknown.status, CheckStatus::Warning);
        assert!(unknown.message.contains("“c”"), "{}", unknown.message);
        // If the server does not list models, there is no way to tell: accept it.
        assert_eq!(models_check(Vec::new(), "c").status, CheckStatus::Ok);
    }

    #[tokio::test]
    async fn disabled_notes_are_an_error() {
        let settings = Settings::default();
        let err = complete(&settings, "sys", "hola").await.unwrap_err();
        assert!(err.to_string().contains("turned off"), "{err}");
    }

    #[test]
    fn think_blocks_are_removed() {
        assert_eq!(strip_think_blocks("<think>hmm</think># Notas"), "# Notas");
        assert_eq!(strip_think_blocks("a<think>x</think>b<think>y</think>c"), "abc");
        assert_eq!(strip_think_blocks("sin bloques"), "sin bloques");
    }

    #[test]
    fn registry_is_consistent() {
        let mut ids: Vec<&str> = CONNECTORS.iter().map(|c| c.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), CONNECTORS.len(), "repeated ids");
        for c in CONNECTORS {
            // A kind per field, and each CLI is a CLI.
            let mut kinds: Vec<String> = c.fields.iter().map(|f| format!("{:?}", f.kind)).collect();
            kinds.sort();
            kinds.dedup();
            assert_eq!(kinds.len(), c.fields.len(), "{}: repeated field", c.id);
            assert_eq!(c.kind == Kind::Cli, matches!(c.runner, Runner::Cli(_)), "{}", c.id);
            for f in c.fields {
                assert_eq!(f.kind == FieldKind::ApiKey, f.secret_account.is_some(), "{}", c.id);
                if f.kind == FieldKind::Reasoning {
                    assert!(f.options.contains(&f.default), "{}: default level", c.id);
                }
                if f.kind == FieldKind::BaseUrl {
                    assert!(f.presets.iter().any(|p| p.url == f.default), "{}: default server", c.id);
                }
            }
        }
        assert_eq!(secret_accounts(), ["anthropic-api-key", "openai-api-key"]);
        assert!(find("codex-cli").is_some() && find("nope").is_none());
    }

    #[test]
    fn every_connector_has_its_texts_in_every_language() {
        for (lang, _) in crate::i18n::LOCALES {
            for c in CONNECTORS {
                let keys = [format!("connectors.{}.name", c.id), format!("connectors.{}.description", c.id)];
                for key in keys.into_iter().chain((c.kind == Kind::Cli).then(|| format!("connectors.{}.install", c.id))) {
                    assert_ne!(crate::i18n::text(lang, &key, &[]), key, "{lang}: {key}");
                }
            }
        }
    }

    #[test]
    fn defaults_fill_what_the_user_has_not_set() {
        let mut settings = Settings::default();
        let claude = resolve(&settings, find("claude-cli").unwrap());
        assert_eq!((claude.model.as_str(), claude.reasoning.as_str()), ("sonnet", "low"));
        let local = resolve(&settings, find("local").unwrap());
        assert_eq!(local.base_url, "http://localhost:11434/v1");
        assert_eq!(local.model, "");

        settings.connectors.insert(
            "claude-cli".into(),
            ConnectorConfig {
                model: " opus ".into(),
                reasoning: "high".into(),
                ..Default::default()
            },
        );
        let claude = resolve(&settings, find("claude-cli").unwrap());
        assert_eq!((claude.model.as_str(), claude.reasoning.as_str()), ("opus", "high"));
    }

    #[test]
    fn claude_runs_hardened_with_model_and_effort() {
        let args = (CLAUDE.args)(&resolved("sonnet", "low"));
        let has = |a: &[&str]| args.windows(a.len()).any(|w| w == a);
        assert!(has(&["--tools", ""]), "{args:?}");
        assert!(args.contains(&"--strict-mcp-config".to_string()));
        assert!(args.contains(&"--no-session-persistence".to_string()));
        assert!(has(&["--model", "sonnet"]) && has(&["--effort", "low"]));
        // No model: Claude Code's own.
        assert!(!(CLAUDE.args)(&resolved("", "")).contains(&"--model".to_string()));
    }

    #[test]
    fn codex_runs_read_only_without_session_or_user_config() {
        let args = (CODEX.args)(&resolved("gpt-5.5", "low"));
        for flag in ["exec", "--ephemeral", "--ignore-user-config", "--skip-git-repo-check"] {
            assert!(args.contains(&flag.to_string()), "{flag}");
        }
        let has = |a: &[&str]| args.windows(a.len()).any(|w| w == a);
        assert!(has(&["--sandbox", "read-only"]));
        assert!(has(&["--model", "gpt-5.5"]));
        assert!(has(&["-c", "model_reasoning_effort=\"low\""]));
        assert_eq!(args.last().map(String::as_str), Some("-"));
    }

    #[test]
    fn agy_gets_the_prompt_through_stdin_and_denies_tools() {
        let args = (AGY.args)(&resolved("gemini-4-carbon", "low"));
        let has = |a: &[&str]| args.windows(a.len()).any(|w| w == a);
        assert!(has(&["--settings", "{\"agentMode\":\"\"}"]));
        assert!(has(&["--model", "gemini-4-carbon"]) && has(&["--effort", "low"]));
        assert!(has(&["-p", ""]));
        let line = (AGY.stdin)("hola \"mundo\"");
        let message: Value = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(message["event"], "user");
        assert_eq!(message["message"]["content"], "hola \"mundo\"");
    }

    #[test]
    fn agy_result_is_read_from_the_stream() {
        let ok = "{\"event\":\"init\"}\n{\"event\":\"result\",\"result\":{\"status\":\"SUCCESS\",\"response\":\"# Notas\\n\"}}\n";
        assert_eq!(agy_result(ok).unwrap(), "# Notas\n");
        let failed = "{\"event\":\"result\",\"result\":{\"status\":\"ERROR\",\"response\":\"\",\"error\":\"quota\"}}";
        assert_eq!(agy_result(failed).unwrap_err().to_string(), "quota");
        assert!(agy_result("{\"event\":\"init\"}").is_err());
    }

    #[test]
    fn agy_models_drop_the_level_suffix() {
        let out = "Fetching available models...\n\
            gemini-4-carbon-low\tGemini 4 Carbon (Low)\n\
            gemini-4-carbon-high\tGemini 4 Carbon (High)\n\
            claude-sonnet-5-5-medium\tClaude Sonnet 5.5 (Medium)\n\
            gemini-pro-orchestrator\tOrchestrator (Carbon)\n";
        assert_eq!(agy_models(out), ["claude-sonnet-5-5", "gemini-4-carbon", "gemini-pro-orchestrator"]);
    }

    // `fallback_path` is for the login shell of macOS and Linux (`:` between folders);
    // Windows goes through `cmd /C` and never uses it.
    #[cfg(not(windows))]
    #[test]
    fn the_clis_are_also_looked_for_where_npm_under_nvm_puts_them() {
        let home = std::env::temp_dir().join(format!("mn-home-{}", std::process::id()));
        for dir in [".nvm/versions/node/v22.11.0/bin", ".nvm/versions/node/v26.11.1/bin", ".local/bin"] {
            std::fs::create_dir_all(home.join(dir)).unwrap();
        }
        let dirs = tool_dirs(&home);
        let pos = |d: &str| dirs.iter().position(|p| p == &home.join(d)).unwrap();
        // The newest Node first, and folders that do not exist left out.
        assert!(pos(".nvm/versions/node/v26.11.1/bin") < pos(".nvm/versions/node/v22.11.0/bin"));
        assert!(!dirs.contains(&home.join(".volta/bin")));
        // The app's PATH goes first, with no duplicates.
        let path = fallback_path(&home, &format!("/usr/bin:{}", home.join(".local/bin").display()));
        assert!(path.starts_with("/usr/bin:"));
        assert_eq!(path.matches(".local/bin").count(), 1);
        assert!(path.contains("v26.11.1/bin"));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn codex_models_keep_the_listed_ones_in_codex_order() {
        let out = r#"{"models": [
            {"slug": "gpt-6-sol", "visibility": "list", "priority": 7},
            {"slug": "gpt-reserve", "visibility": "hide", "priority": 4},
            {"slug": "gpt-6.2-sol", "visibility": "list", "priority": 1},
            {"slug": "", "visibility": "list", "priority": 2},
            {"slug": "gpt-6.1-terra", "visibility": "list", "priority": 3}
        ]}"#;
        assert_eq!(codex_models(out), ["gpt-6.2-sol", "gpt-6.1-terra", "gpt-6-sol"]);
        assert!(codex_models("Error: not logged in").is_empty());
        assert!(codex_models(r#"{"models": "none"}"#).is_empty());
    }

    #[test]
    fn the_cli_connectors_that_list_models_say_so() {
        for c in CONNECTORS.iter().filter(|c| c.kind == Kind::Cli) {
            let Runner::Cli(spec) = c.runner else { continue };
            assert_eq!(c.lists_models, spec.models.is_some(), "{}", c.id);
        }
    }

    #[test]
    fn only_plain_values_go_as_cli_arguments() {
        for ok in ["sonnet", "gpt-5.5", "vendor/model:free", ""] {
            assert!(is_safe_arg(ok), "{ok}");
        }
        for bad in ["--tools", "a b", "x;rm", "$(id)", "a\"b", "-x"] {
            assert!(!is_safe_arg(bad), "{bad}");
        }
    }

    #[tokio::test]
    async fn unsafe_models_never_reach_the_cli() {
        let settings = Settings {
            notes_enabled: true,
            notes_provider: "claude-cli".into(),
            connectors: [(
                "claude-cli".to_string(),
                ConnectorConfig {
                    model: "--dangerously-skip-permissions".into(),
                    ..Default::default()
                },
            )]
            .into(),
            ..Default::default()
        };
        let err = complete(&settings, "sys", "hola").await.unwrap_err();
        assert!(err.to_string().contains("--dangerously-skip-permissions"), "{err}");
    }

    #[tokio::test]
    async fn unknown_connector_is_reported() {
        let settings = Settings {
            notes_enabled: true,
            notes_provider: "no-such-connector".into(),
            ..Default::default()
        };
        assert!(check(&settings).await.message.contains("no-such-connector"));
    }

    /// With the CLIs installed and signed in: `cargo test real_cli -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "needs claude or agy installed and signed in"]
    async fn real_cli_connectors_answer() {
        for id in ["claude-cli", "agy-cli"] {
            let settings = Settings {
                notes_enabled: true,
                notes_provider: id.into(),
                ..Default::default()
            };
            let check = check(&settings).await;
            println!("{id}: {:?} {} ({} models)", check.status, check.message, check.models.len());
            assert_ne!(check.status, CheckStatus::Error, "{}", check.message);
            let answer = complete(&settings, "Answer in one word.", "Reply with exactly: pineapple").await.unwrap();
            println!("{id}: {answer}");
            assert!(answer.to_lowercase().contains("pineapple"), "{answer}");
        }
    }
}
