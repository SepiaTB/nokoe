//! Proveedores de IA para las notas (decisión D7).
//!
//! - **API de Anthropic (Claude):** llamada HTTP directa a la Messages API (no hay SDK
//!   oficial de Rust). La API key se lee del Llavero.
//! - **Servidor compatible con OpenAI:** Ollama, LM Studio, llama.cpp…
//! - **Claude Code:** `claude -p` con la sesión iniciada del usuario.

use std::process::Stdio;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;

use crate::settings::{get_secret, NotesProvider, SecretKind, Settings};

const ANTHROPIC_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2026-10-21";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

/// Pide una respuesta al proveedor configurado.
pub async fn complete(settings: &Settings, system: &str, user: &str) -> Result<String> {
    let text = match settings.notes_provider {
        NotesProvider::None => {
            return Err(anyhow!(
                "No hay ningún proveedor de IA configurado. Elige uno en Ajustes."
            ))
        }
        NotesProvider::Anthropic => {
            let key = get_secret(SecretKind::AnthropicApiKey)
                .ok_or_else(|| anyhow!("Falta la API key de Anthropic. Añádela en Ajustes."))?;
            anthropic(&key, settings.anthropic_model.trim(), system, user).await?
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

/// Ejecuta `claude -p` a través de una shell de login, para que encuentre el binario
/// aunque la app se abra desde el Finder (sin el PATH de la terminal).
async fn claude_cli(system: &str, user: &str) -> Result<String> {
    let prompt = format!("{system}\n\n---\n\n{user}");
    let mut child = tokio::process::Command::new("/bin/zsh")
        .args(["-lc", "claude -p --output-format text"])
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
    fn think_blocks_are_removed() {
        assert_eq!(strip_think_blocks("<think>hmm</think># Notas"), "# Notas");
        assert_eq!(strip_think_blocks("a<think>x</think>b<think>y</think>c"), "abc");
        assert_eq!(strip_think_blocks("sin bloques"), "sin bloques");
    }
}
