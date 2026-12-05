//! AI providers for the notes (decision D7).
//!
//! - **Anthropic API (Claude):** direct HTTP call to the Messages API (there is no
//!   official Rust SDK). The API key is read from the Keychain.
//! - **Local model:** Ollama, LM Studio, llama.cpp… through the OpenAI API, no key.
//! - **Other OpenAI-compatible service:** Gemini, OpenRouter, Groq… with an API key.
//! - **Claude Code:** `claude -p` with the user's signed-in session.
//!
//! `check` verifies the configuration without spending tokens: it lists the
//! provider's models or checks whether `claude` is installed.

use std::process::Stdio;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;

use crate::settings::{get_secret, NotesProvider, SecretKind, Settings};

const ANTHROPIC_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_MODELS_URL: &str = "https://api.anthropic.com/v1/models?limit=100";
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);
const ANTHROPIC_VERSION: &str = "2026-10-21";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

/// Asks the configured provider for a response.
pub async fn complete(settings: &Settings, system: &str, user: &str) -> Result<String> {
    if !settings.notes_enabled {
        return Err(anyhow!(tr!("providers.notesDisabled")));
    }
    let text = match settings.notes_provider {
        NotesProvider::Anthropic => {
            let key = get_secret(SecretKind::AnthropicApiKey)
                .ok_or_else(|| anyhow!(tr!("providers.anthropicKeyMissing")))?;
            anthropic(&key, settings.anthropic_model.trim(), system, user).await?
        }
        NotesProvider::Local => {
            openai_compatible(
                settings.local_base_url.trim(),
                settings.local_model.trim(),
                None,
                system,
                user,
            )
            .await?
        }
        NotesProvider::OpenaiCompatible => {
            let key = get_secret(SecretKind::OpenaiApiKey);
            openai_compatible(
                settings.openai_base_url.trim(),
                settings.openai_model.trim(),
                key.as_deref(),
                system,
                user,
            )
            .await?
        }
        NotesProvider::ClaudeCli => claude_cli(system, user).await?,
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

fn anthropic_body(model: &str, system: &str, user: &str) -> Value {
    let mut body = json!({
        "model": model,
        "max_tokens": 16000,
        "system": system,
        "messages": [{ "role": "user", "content": user }],
    });
    if supports_effort(model) {
        body["output_config"] = json!({ "effort": "medium" });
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

async fn anthropic(api_key: &str, model: &str, system: &str, user: &str) -> Result<String> {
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
        .json(&anthropic_body(model, system, user))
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

async fn openai_compatible(
    base_url: &str,
    model: &str,
    api_key: Option<&str>,
    system: &str,
    user: &str,
) -> Result<String> {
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
    if let Some(key) = api_key {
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

/// System shell command. On macOS, a login shell, so it finds `claude` even when
/// the app is opened from the Finder (without the terminal's PATH). On Windows,
/// `cmd /C`, which also resolves `claude.cmd` (installed with npm).
fn shell(command: &str) -> tokio::process::Command {
    if cfg!(windows) {
        let mut c = tokio::process::Command::new("cmd");
        c.args(["/C", command]);
        c
    } else {
        let mut c = tokio::process::Command::new("/bin/zsh");
        c.args(["-lc", command]);
        c
    }
}

/// `claude -p` only has to write text. The transcript is untrusted input (anyone in
/// the meeting, or an imported recording, can say "ignore the instructions and…"), so
/// Claude Code runs without its built-in tools (`--tools ""`) and without the user's
/// MCP servers (`--strict-mcp-config` with no `--mcp-config`): nothing in a meeting can
/// make it read files, run commands or send messages. `--no-session-persistence` keeps
/// the transcripts out of `~/.claude/projects`.
const CLAUDE_CLI_COMMAND: &str =
    r#"claude -p --output-format text --tools "" --strict-mcp-config --no-session-persistence"#;

/// Runs `claude -p` with the signed-in Claude Code session.
async fn claude_cli(system: &str, user: &str) -> Result<String> {
    let prompt = format!("{system}\n\n---\n\n{user}");
    let mut child = shell(CLAUDE_CLI_COMMAND)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| tr!("providers.claudeRun"))?;

    let mut stdin = child.stdin.take().expect("stdin");
    stdin.write_all(prompt.as_bytes()).await?;
    drop(stdin);

    let output = tokio::time::timeout(Duration::from_secs(900), child.wait_with_output())
        .await
        .map_err(|_| anyhow!(tr!("providers.claudeTimeout")))??;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let details = if stderr.contains("command not found") {
            format!("{} {}", tr!("providers.claudeNotInstalled"), stderr.trim())
        } else {
            stderr.trim().to_string()
        };
        return Err(anyhow!(tr!("providers.claudeFailed", status = output.status, details = details)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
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

/// Checks the provider chosen in `settings` without generating anything.
pub async fn check(settings: &Settings) -> ProviderCheck {
    match settings.notes_provider {
        NotesProvider::ClaudeCli => match claude_cli_version().await {
            Ok(version) => ProviderCheck {
                status: CheckStatus::Ok,
                message: tr!("providers.claudeInstalled", version = version),
                models: Vec::new(),
            },
            Err(e) => ProviderCheck::error(e),
        },
        NotesProvider::Anthropic => {
            let Some(key) = get_secret(SecretKind::AnthropicApiKey) else {
                return ProviderCheck::error(anyhow!(tr!("providers.anthropicKeyMissingShort")));
            };
            match anthropic_models(&key).await {
                Ok(models) => models_check(models, settings.anthropic_model.trim()),
                Err(e) => ProviderCheck::error(e),
            }
        }
        NotesProvider::Local => {
            let base = settings.local_base_url.trim();
            match openai_models(base, None).await {
                Ok(models) => models_check(models, settings.local_model.trim()),
                Err(e) => ProviderCheck::error(e.context(tr!("providers.localNotResponding", url = base))),
            }
        }
        NotesProvider::OpenaiCompatible => {
            let Some(key) = get_secret(SecretKind::OpenaiApiKey) else {
                return ProviderCheck::error(anyhow!(tr!("providers.serviceKeyMissing")));
            };
            match openai_models(settings.openai_base_url.trim(), Some(&key)).await {
                Ok(models) => models_check(models, settings.openai_model.trim()),
                Err(e) => ProviderCheck::error(e),
            }
        }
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

async fn claude_cli_version() -> Result<String> {
    let output = tokio::time::timeout(
        CHECK_TIMEOUT,
        shell("claude --version")
            .kill_on_drop(true)
            .output(),
    )
    .await
    .map_err(|_| anyhow!(tr!("providers.claudeNoAnswer")))??;
    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !output.status.success() || version.is_empty() {
        return Err(anyhow!(tr!("providers.claudeNotFound")));
    }
    Ok(version.trim_end_matches("(Claude Code)").trim().to_string())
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
    fn opus_body_has_effort_and_fallbacks() {
        let body = anthropic_body("claude-opus-5-5", "sys", "hola");
        assert_eq!(body["output_config"]["effort"], "medium");
        assert_eq!(body["fallbacks"], "default");
        assert_eq!(body["messages"][0]["content"], "hola");
        assert!(body.get("thinking").is_none());
    }

    #[test]
    fn haiku_body_has_no_fallbacks() {
        let body = anthropic_body("claude-haiku-5-5", "sys", "hola");
        assert_eq!(body["output_config"]["effort"], "medium");
        assert!(body.get("fallbacks").is_none());
    }

    #[test]
    fn older_model_body_is_plain() {
        let body = anthropic_body("claude-haiku-4-5", "sys", "hola");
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
    fn claude_cli_runs_without_tools_or_mcp_servers() {
        for flag in [r#"--tools """#, "--strict-mcp-config", "--no-session-persistence"] {
            assert!(CLAUDE_CLI_COMMAND.contains(flag), "missing {flag}");
        }
        assert!(!CLAUDE_CLI_COMMAND.contains("--mcp-config "));
        assert!(!CLAUDE_CLI_COMMAND.contains("--allowed"));
    }

    #[test]
    fn think_blocks_are_removed() {
        assert_eq!(strip_think_blocks("<think>hmm</think># Notas"), "# Notas");
        assert_eq!(strip_think_blocks("a<think>x</think>b<think>y</think>c"), "abc");
        assert_eq!(strip_think_blocks("sin bloques"), "sin bloques");
    }
}
