//! Proveedores de IA para las notas (decisión D7).
//!
//! - **API de Anthropic (Claude):** llamada HTTP directa a la Messages API (no hay SDK
//!   oficial de Rust). La API key se lee del Llavero.
//! - **Modelo local:** Ollama, LM Studio, llama.cpp… con la API de OpenAI y sin clave.
//! - **Otro servicio compatible con OpenAI:** Gemini, OpenRouter, Groq… con API key.
//! - **Claude Code:** `claude -p` con la sesión iniciada del usuario.
//!
//! `check` comprueba la configuración sin gastar tokens: lista los modelos del
//! proveedor o mira si `claude` está instalado.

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

/// Pide una respuesta al proveedor configurado.
pub async fn complete(settings: &Settings, system: &str, user: &str) -> Result<String> {
    if !settings.notes_enabled {
        return Err(anyhow!("Las notas con IA están desactivadas. Actívalas en Ajustes."));
    }
    let text = match settings.notes_provider {
        NotesProvider::Anthropic => {
            let key = get_secret(SecretKind::AnthropicApiKey)
                .ok_or_else(|| anyhow!("Falta la API key de Anthropic. Añádela en Ajustes."))?;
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
        return Err(anyhow!("El proveedor de IA devolvió una respuesta vacía"));
    }
    Ok(text)
}

/// Modelos que aceptan `output_config.effort`.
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

/// Modelos que aceptan el reintento automático en otro modelo si el primero se niega.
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
        return Err(anyhow!("Claude no ha podido generar las notas para esta transcripción"));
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
        return Err(anyhow!("La respuesta de Claude no contiene texto"));
    }
    if value["stop_reason"] == "max_tokens" {
        log::warn!("Las notas se cortaron por longitud máxima");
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
        .context("No se pudo conectar con la API de Anthropic")?;

    let status = response.status();
    let value: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        let message = value["error"]["message"].as_str().unwrap_or("error desconocido");
        return Err(anyhow!("La API de Anthropic respondió {status}: {message}"));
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
        return Err(anyhow!("Configura la URL y el modelo del servidor en Ajustes"));
    }
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        // Los modelos locales pueden ser lentos con transcripciones largas.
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
        .with_context(|| format!("No se pudo conectar con {url}"))?;
    let status = response.status();
    let value: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        let message = value["error"]["message"]
            .as_str()
            .or_else(|| value["error"].as_str())
            .unwrap_or("error desconocido");
        return Err(anyhow!("El servidor respondió {status}: {message}"));
    }
    value["choices"][0]["message"]["content"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| anyhow!("Respuesta inesperada del servidor"))
}

/// Comando de la shell del sistema. En macOS, una shell de login, para que encuentre
/// `claude` aunque la app se abra desde el Finder (sin el PATH de la terminal). En
/// Windows, `cmd /C`, que también resuelve `claude.cmd` (instalado con npm).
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

/// Ejecuta `claude -p` con la sesión iniciada de Claude Code.
async fn claude_cli(system: &str, user: &str) -> Result<String> {
    let prompt = format!("{system}\n\n---\n\n{user}");
    let mut child = shell("claude -p --output-format text")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .context("No se pudo ejecutar Claude Code (`claude`)")?;

    let mut stdin = child.stdin.take().expect("stdin");
    stdin.write_all(prompt.as_bytes()).await?;
    drop(stdin);

    let output = tokio::time::timeout(Duration::from_secs(900), child.wait_with_output())
        .await
        .map_err(|_| anyhow!("Claude Code tardó demasiado en responder"))??;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let hint = if stderr.contains("command not found") {
            " ¿Está instalado Claude Code?"
        } else {
            ""
        };
        return Err(anyhow!(
            "Claude Code terminó con error ({}).{hint} {}",
            output.status,
            stderr.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

// ── Comprobación de la configuración ────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Ok,
    Warning,
    Error,
}

/// Resultado de «Probar conexión».
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCheck {
    pub status: CheckStatus,
    pub message: String,
    /// Modelos disponibles, para elegir en la interfaz (vacío si no aplica).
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

/// Comprueba el proveedor elegido en `settings` sin generar nada.
pub async fn check(settings: &Settings) -> ProviderCheck {
    match settings.notes_provider {
        NotesProvider::ClaudeCli => match claude_cli_version().await {
            Ok(version) => ProviderCheck {
                status: CheckStatus::Ok,
                message: format!("Claude Code {version} instalado. Usará la sesión que tengas iniciada."),
                models: Vec::new(),
            },
            Err(e) => ProviderCheck::error(e),
        },
        NotesProvider::Anthropic => {
            let Some(key) = get_secret(SecretKind::AnthropicApiKey) else {
                return ProviderCheck::error(anyhow!("Falta la API key de Anthropic."));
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
                Err(e) => ProviderCheck::error(e.context(format!(
                    "No responde {base}. ¿Está abierto Ollama o LM Studio?"
                ))),
            }
        }
        NotesProvider::OpenaiCompatible => {
            let Some(key) = get_secret(SecretKind::OpenaiApiKey) else {
                return ProviderCheck::error(anyhow!("Falta la API key del servicio."));
            };
            match openai_models(settings.openai_base_url.trim(), Some(&key)).await {
                Ok(models) => models_check(models, settings.openai_model.trim()),
                Err(e) => ProviderCheck::error(e),
            }
        }
    }
}

/// Conexión correcta: avisa si el modelo elegido no está entre los disponibles.
fn models_check(models: Vec<String>, model: &str) -> ProviderCheck {
    let count = match models.len() {
        1 => "1 modelo disponible".to_string(),
        n => format!("{n} modelos disponibles"),
    };
    let (status, message) = if model.is_empty() {
        (CheckStatus::Warning, format!("Conectado ({count}). Elige un modelo."))
    } else if !models.is_empty() && !models.iter().any(|m| m == model) {
        (
            CheckStatus::Warning,
            format!("Conectado ({count}), pero «{model}» no está en la lista."),
        )
    } else {
        (CheckStatus::Ok, format!("Conectado ({count})."))
    };
    ProviderCheck {
        status,
        message,
        models,
    }
}

/// Identificadores de modelo de una respuesta de `/models` (formato de OpenAI y de
/// Anthropic: `{ "data": [{ "id": … }] }`), ordenados. Gemini antepone `models/`.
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
        .with_context(|| format!("No se pudo conectar con {what}"))?;
    let status = response.status();
    let value: Value = response.json().await.unwrap_or(Value::Null);
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(anyhow!("{what} rechaza la API key ({status})"));
    }
    if !status.is_success() {
        let message = value["error"]["message"]
            .as_str()
            .or_else(|| value["error"].as_str())
            .unwrap_or("error desconocido");
        return Err(anyhow!("{what} respondió {status}: {message}"));
    }
    Ok(value)
}

async fn anthropic_models(api_key: &str) -> Result<Vec<String>> {
    let request = reqwest::Client::new()
        .get(ANTHROPIC_MODELS_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", ANTHROPIC_VERSION);
    Ok(parse_model_ids(&get_json(request, "La API de Anthropic").await?))
}

async fn openai_models(base_url: &str, api_key: Option<&str>) -> Result<Vec<String>> {
    if base_url.is_empty() {
        return Err(anyhow!("Falta la URL del servidor"));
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
    .map_err(|_| anyhow!("Claude Code no respondió"))??;
    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !output.status.success() || version.is_empty() {
        return Err(anyhow!(
            "No se encuentra Claude Code. Instálalo desde claude.com/claude-code y abre `claude` una vez para iniciar sesión."
        ));
    }
    Ok(version.trim_end_matches("(Claude Code)").trim().to_string())
}

/// Quita los bloques `<think>…</think>` que devuelven algunos modelos locales.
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
        assert!(unknown.message.contains("«c»"));
        // Si el servidor no lista modelos, no se puede saber: se da por bueno.
        assert_eq!(models_check(Vec::new(), "c").status, CheckStatus::Ok);
    }

    #[tokio::test]
    async fn disabled_notes_are_an_error() {
        let settings = Settings::default();
        let err = complete(&settings, "sys", "hola").await.unwrap_err();
        assert!(err.to_string().contains("desactivadas"));
    }

    #[test]
    fn think_blocks_are_removed() {
        assert_eq!(strip_think_blocks("<think>hmm</think># Notas"), "# Notas");
        assert_eq!(strip_think_blocks("a<think>x</think>b<think>y</think>c"), "abc");
        assert_eq!(strip_think_blocks("sin bloques"), "sin bloques");
    }
}
