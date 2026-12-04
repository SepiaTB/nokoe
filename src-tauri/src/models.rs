//! Modelos locales: Parakeet TDT v3 (int8, ONNX) y Silero VAD v4, imprescindibles
//! para grabar, y los de separación de voces (D31), opcionales: si faltan, se graba
//! igual y simplemente no se separan las voces.
//!
//! Se descargan la primera vez en `<datos de la app>/models/`. La descarga escribe
//! cada fichero como `.part` y lo renombra al terminar, así que una descarga
//! interrumpida no deja un modelo corrupto.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use serde::Serialize;
use tokio::io::AsyncWriteExt;

pub const PARAKEET_DIR: &str = "parakeet-tdt-0.6b-v3-int8";
pub const SILERO_FILE: &str = "silero_vad_v4.onnx";

const PARAKEET_BASE: &str =
    "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/main";
const SILERO_URL: &str = "https://github.com/snakers4/silero-vad/raw/v4.0/files/silero_vad.onnx";

struct ModelFile {
    /// Ruta relativa dentro de la carpeta de modelos.
    path: String,
    url: String,
    size: u64,
    /// Imprescindible para grabar (transcripción).
    required: bool,
}

const DIARIZATION_BASE: &str = "https://github.com/thewh1teagle/pyannote-rs/releases/download/v0.1.0";

fn files() -> Vec<ModelFile> {
    let parakeet = [
        ("config.json", 97),
        ("vocab.txt", 93_939),
        ("nemo128.onnx", 139_764),
        ("decoder_joint-model.int8.onnx", 18_202_004),
        ("encoder-model.int8.onnx", 652_183_999),
    ];
    let mut out: Vec<ModelFile> = parakeet
        .iter()
        .map(|(name, size)| ModelFile {
            path: format!("{PARAKEET_DIR}/{name}"),
            url: format!("{PARAKEET_BASE}/{name}"),
            size: *size,
            required: true,
        })
        .collect();
    out.push(ModelFile {
        path: SILERO_FILE.to_string(),
        url: SILERO_URL.to_string(),
        size: 1_807_522,
        required: true,
    });
    for (name, url_name, size) in [
        (crate::diarization::SEGMENTATION_MODEL, "segmentation-3.0.onnx", 5_983_836),
        (crate::diarization::EMBEDDING_MODEL, "wespeaker_en_voxceleb_CAM%2B%2B.onnx", 29_292_684),
    ] {
        out.push(ModelFile {
            path: format!("diarizacion/{name}"),
            url: format!("{DIARIZATION_BASE}/{url_name}"),
            size,
            required: false,
        });
    }
    out
}

fn is_present(models_dir: &Path, file: &ModelFile) -> bool {
    std::fs::metadata(models_dir.join(&file.path))
        .map(|m| m.len() == file.size)
        .unwrap_or(false)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    /// Están los modelos imprescindibles para grabar.
    pub ready: bool,
    /// Están los de separación de voces.
    pub diarization_ready: bool,
    pub total_bytes: u64,
    pub missing_bytes: u64,
    pub dir: String,
}

pub fn status(models_dir: &Path) -> ModelStatus {
    let files = files();
    let total_bytes = files.iter().map(|f| f.size).sum();
    let missing_bytes = files
        .iter()
        .filter(|f| !is_present(models_dir, f))
        .map(|f| f.size)
        .sum();
    let present = |required: bool| files.iter().filter(|f| f.required == required).all(|f| is_present(models_dir, f));
    ModelStatus {
        ready: present(true),
        diarization_ready: present(false),
        total_bytes,
        missing_bytes,
        dir: models_dir.to_string_lossy().to_string(),
    }
}

pub fn parakeet_dir(models_dir: &Path) -> PathBuf {
    models_dir.join(PARAKEET_DIR)
}

pub fn silero_path(models_dir: &Path) -> PathBuf {
    models_dir.join(SILERO_FILE)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub file: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

/// Descarga los ficheros que falten. `on_progress` se llama como mucho cada 250 ms.
pub async fn download_missing(
    models_dir: &Path,
    mut on_progress: impl FnMut(DownloadProgress),
) -> Result<()> {
    let files = files();
    let total_bytes: u64 = files.iter().map(|f| f.size).sum();
    let mut done: u64 = files
        .iter()
        .filter(|f| is_present(models_dir, f))
        .map(|f| f.size)
        .sum();

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .build()?;
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    for file in files.iter().filter(|f| !is_present(models_dir, f)) {
        let dest = models_dir.join(&file.path);
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let part = dest.with_extension("part");
        log::info!("Descargando {} ({} bytes)", file.url, file.size);

        let response = client
            .get(&file.url)
            .send()
            .await
            .with_context(|| format!("No se pudo descargar {}", file.path))?;
        if !response.status().is_success() {
            return Err(anyhow!(
                "La descarga de {} falló con estado {}",
                file.path,
                response.status()
            ));
        }

        let mut out = tokio::fs::File::create(&part).await?;
        let mut written: u64 = 0;
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.with_context(|| format!("Se cortó la descarga de {}", file.path))?;
            out.write_all(&chunk).await?;
            written += chunk.len() as u64;
            if last_emit.elapsed() >= Duration::from_millis(250) {
                last_emit = Instant::now();
                on_progress(DownloadProgress {
                    file: file.path.clone(),
                    downloaded_bytes: done + written,
                    total_bytes,
                });
            }
        }
        out.flush().await?;
        drop(out);

        if written != file.size {
            let _ = tokio::fs::remove_file(&part).await;
            return Err(anyhow!(
                "Tamaño inesperado en {}: {} bytes en lugar de {}",
                file.path,
                written,
                file.size
            ));
        }
        tokio::fs::rename(&part, &dest).await?;
        done += file.size;
    }

    on_progress(DownloadProgress {
        file: String::new(),
        downloaded_bytes: total_bytes,
        total_bytes,
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_diarization_models_do_not_block_recording() {
        let dir = std::env::temp_dir().join(format!("mn-models-{}", std::process::id()));
        // Ficheros dispersos del tamaño exacto: no ocupan disco.
        for f in files().iter().filter(|f| f.required) {
            let path = dir.join(&f.path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::File::create(&path).unwrap().set_len(f.size).unwrap();
        }
        let s = status(&dir);
        assert!(s.ready);
        assert!(!s.diarization_ready);
        assert_eq!(s.missing_bytes, 5_983_836 + 29_292_684);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn empty_dir_is_not_ready() {
        let dir = std::env::temp_dir().join("mn-models-empty-does-not-exist");
        let s = status(&dir);
        assert!(!s.ready);
        assert_eq!(s.total_bytes, s.missing_bytes);
        assert!(s.total_bytes > 600_000_000);
    }
}
