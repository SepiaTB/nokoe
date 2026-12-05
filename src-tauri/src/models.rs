//! Modelos locales: Parakeet TDT v3 (int8, ONNX) y Silero VAD v4, imprescindibles
//! para grabar, y los de separación de voces (D31), opcionales: si faltan, se graba
//! igual y simplemente no se separan las voces.
//!
//! Además, el catálogo de modelos de transcripción (D40): Parakeet, que viene por
//! defecto, y varios Whisper para catalán y otros idiomas, que se descargan desde la
//! sección Modelos.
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
    files_base()
}

fn files_base() -> Vec<ModelFile> {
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

/// Descarga los ficheros básicos que falten (Parakeet, Silero y voces).
pub async fn download_missing(models_dir: &Path, on_progress: impl FnMut(DownloadProgress)) -> Result<()> {
    download_files(models_dir, files(), on_progress).await
}

/// Descarga un modelo de transcripción del catálogo, con el detector de voz si falta.
pub async fn download_speech_model(
    models_dir: &Path,
    id: &str,
    on_progress: impl FnMut(DownloadProgress),
) -> Result<()> {
    let spec = speech_model(id).ok_or_else(|| anyhow!("Modelo desconocido: {id}"))?;
    let mut files = spec_files(spec);
    files.extend(files_base().into_iter().filter(|f| f.path == SILERO_FILE));
    download_files(models_dir, files, on_progress).await
}

/// Descarga los ficheros que falten. `on_progress` se llama como mucho cada 250 ms.
async fn download_files(
    models_dir: &Path,
    files: Vec<ModelFile>,
    mut on_progress: impl FnMut(DownloadProgress),
) -> Result<()> {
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

// ── Catálogo de modelos de transcripción (D40) ──────────────────────────────

/// Modelo por defecto: rápido y preciso en castellano e inglés.
pub const DEFAULT_SPEECH_MODEL: &str = "parakeet-v3";

const WHISPER_BASE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EngineKind {
    Parakeet,
    Whisper,
}

/// Idiomas que se ofrecen como preferidos, con su nombre.
pub const LANGUAGES: &[(&str, &str)] = &[
    ("es", "Español"),
    ("en", "English"),
    ("ca", "Català"),
    ("eu", "Euskara"),
    ("gl", "Galego"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("pt", "Português"),
];

/// Idiomas de Parakeet v3 (25 europeos) entre los que se ofrecen.
const PARAKEET_LANGUAGES: &[&str] = &["es", "en", "fr", "de", "it", "pt"];

struct SpeechModelSpec {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    engine: EngineKind,
    /// Nota orientativa en castellano, inglés y catalán, como las de Handy.
    grades: &'static [(&'static str, &'static str)],
    /// De 1 (lento) a 4 (muy rápido) en un Mac con Apple Silicon.
    speed: u8,
    /// Fichero `ggml` de Whisper (los de Parakeet son varios y fijos).
    whisper_file: Option<(&'static str, u64)>,
    tag: Option<&'static str>,
}

const SPEECH_MODELS: &[SpeechModelSpec] = &[
    SpeechModelSpec {
        id: DEFAULT_SPEECH_MODEL,
        name: "Parakeet v3",
        description: "El más rápido y preciso en 25 idiomas europeos. No sabe catalán",
        engine: EngineKind::Parakeet,
        grades: &[("es", "A+"), ("en", "A-"), ("ca", "—")],
        speed: 4,
        whisper_file: None,
        tag: None,
    },
    SpeechModelSpec {
        id: "whisper-large-v3-turbo",
        name: "Whisper Large v3 Turbo",
        description: "Casi 100 idiomas, también catalán, euskera y gallego, con buena precisión",
        engine: EngineKind::Whisper,
        grades: &[("es", "A+"), ("en", "A-"), ("ca", "B+")],
        speed: 3,
        whisper_file: Some(("ggml-large-v3-turbo-q5_0.bin", 574_041_195)),
        tag: Some("Recomendado"),
    },
    SpeechModelSpec {
        id: "whisper-small",
        name: "Whisper Small",
        description: "Ligero y con muchos idiomas, pero menos preciso",
        engine: EngineKind::Whisper,
        grades: &[("es", "B+"), ("en", "B"), ("ca", "C")],
        speed: 3,
        whisper_file: Some(("ggml-small-q8_0.bin", 264_464_607)),
        tag: None,
    },
    SpeechModelSpec {
        id: "whisper-large-v3",
        name: "Whisper Large v3",
        description: "El más preciso en catalán y otros idiomas, pero más lento",
        engine: EngineKind::Whisper,
        grades: &[("es", "A+"), ("en", "A-"), ("ca", "A-")],
        speed: 1,
        whisper_file: Some(("ggml-large-v3-q5_0.bin", 1_081_140_203)),
        tag: Some("Más preciso"),
    },
];

/// Un modelo de transcripción para la sección Modelos.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechModelInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub engine: EngineKind,
    pub grades: Vec<LanguageGrade>,
    /// Idiomas que sabe entre los que se ofrecen como preferidos.
    pub languages: Vec<&'static str>,
    pub speed: u8,
    pub size_bytes: u64,
    pub downloaded: bool,
    /// Se puede usar en este sistema (Whisper, de momento, solo en macOS).
    pub available: bool,
    pub tag: Option<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageGrade {
    pub language: &'static str,
    pub grade: &'static str,
}

fn speech_model(id: &str) -> Option<&'static SpeechModelSpec> {
    SPEECH_MODELS.iter().find(|m| m.id == id)
}

/// Motor de un modelo del catálogo.
pub fn speech_model_engine(id: &str) -> Option<EngineKind> {
    speech_model(id).map(|m| m.engine)
}

/// Fichero de un modelo Whisper del catálogo.
pub fn whisper_model_path(models_dir: &Path, id: &str) -> Option<PathBuf> {
    let (file, _) = speech_model(id)?.whisper_file?;
    Some(models_dir.join("whisper").join(file))
}

fn spec_files(spec: &SpeechModelSpec) -> Vec<ModelFile> {
    match spec.whisper_file {
        Some((file, size)) => vec![ModelFile {
            path: format!("whisper/{file}"),
            url: format!("{WHISPER_BASE}/{file}"),
            size,
            required: false,
        }],
        None => files_base().into_iter().filter(|f| f.path.starts_with(PARAKEET_DIR)).collect(),
    }
}

/// Si están todos los ficheros del modelo.
pub fn speech_model_downloaded(models_dir: &Path, id: &str) -> bool {
    speech_model(id).is_some_and(|spec| spec_files(spec).iter().all(|f| is_present(models_dir, f)))
}

/// Catálogo con lo que hay descargado.
pub fn speech_models(models_dir: &Path) -> Vec<SpeechModelInfo> {
    SPEECH_MODELS
        .iter()
        .map(|spec| SpeechModelInfo {
            id: spec.id,
            name: spec.name,
            description: spec.description,
            engine: spec.engine,
            grades: spec.grades.iter().map(|&(language, grade)| LanguageGrade { language, grade }).collect(),
            languages: match spec.engine {
                EngineKind::Parakeet => PARAKEET_LANGUAGES.to_vec(),
                EngineKind::Whisper => LANGUAGES.iter().map(|(code, _)| *code).collect(),
            },
            speed: spec.speed,
            size_bytes: spec_files(spec).iter().map(|f| f.size).sum(),
            downloaded: speech_model_downloaded(models_dir, spec.id),
            available: spec.engine == EngineKind::Parakeet || cfg!(target_os = "macos"),
            tag: spec.tag,
        })
        .collect()
}

/// Borra los ficheros de un modelo Whisper (Parakeet no se borra: es el de por
/// defecto).
pub fn delete_speech_model(models_dir: &Path, id: &str) -> Result<()> {
    let spec = speech_model(id).ok_or_else(|| anyhow!("Modelo desconocido: {id}"))?;
    if spec.engine == EngineKind::Parakeet {
        return Err(anyhow!("Parakeet es el modelo por defecto y no se puede borrar"));
    }
    for file in spec_files(spec) {
        let path = models_dir.join(&file.path);
        if path.exists() {
            std::fs::remove_file(&path).with_context(|| format!("No se pudo borrar {}", path.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod catalog_tests {
    use super::*;

    #[test]
    fn catalog_has_parakeet_first_and_whisper_for_catalan() {
        let dir = std::env::temp_dir().join(format!("mn-modelos-{}", std::process::id()));
        let models = speech_models(&dir);
        assert_eq!(models[0].id, DEFAULT_SPEECH_MODEL);
        assert!(!models[0].languages.contains(&"ca"));
        let catalan: Vec<_> = models.iter().filter(|m| m.languages.contains(&"ca")).collect();
        assert!(catalan.len() >= 2 && catalan.iter().all(|m| m.engine == EngineKind::Whisper));
        assert!(models.iter().all(|m| !m.downloaded && m.size_bytes > 100_000_000));
        let mut ids: Vec<_> = models.iter().map(|m| m.id).collect();
        ids.dedup();
        assert_eq!(ids.len(), SPEECH_MODELS.len());
    }

    #[test]
    fn whisper_files_live_in_their_folder_and_parakeet_cannot_be_deleted() {
        let dir = Path::new("/modelos");
        assert_eq!(
            whisper_model_path(dir, "whisper-small"),
            Some(PathBuf::from("/modelos/whisper/ggml-small-q8_0.bin"))
        );
        assert_eq!(whisper_model_path(dir, DEFAULT_SPEECH_MODEL), None);
        assert!(delete_speech_model(dir, DEFAULT_SPEECH_MODEL).is_err());
        assert_eq!(speech_model_engine("whisper-large-v3"), Some(EngineKind::Whisper));
    }
}
