//! Local models: Parakeet TDT v3 (int8, ONNX) and Silero VAD v4, required for
//! recording, and the voice separation models (D31), which are optional: if they
//! are missing, recording still works and voices are simply not separated.
//!
//! Also the catalog of transcription models (D40): Parakeet, the default, and
//! several Whisper models for Catalan and other languages, downloaded from the
//! Models section.
//!
//! They are downloaded the first time into `<app data>/models/`. Each file is
//! written as `.part` and renamed when it finishes, so an interrupted download
//! never leaves a corrupt model behind.
//!
//! Every file comes from a fixed revision (a commit of the Hugging Face
//! repository, a commit of the Silero repository or a release tag) and has its
//! SHA-256 in the catalog (S7). The hash is computed while the `.part` is
//! written and the file is renamed only if it matches; otherwise it is deleted.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

pub const PARAKEET_DIR: &str = "parakeet-tdt-0.6b-v3-int8";
pub const SILERO_FILE: &str = "silero_vad_v4.onnx";

/// Commit of `istupakov/parakeet-tdt-0.6b-v3-onnx` the files are downloaded from.
pub const PARAKEET_REVISION: &str = "8f23f0c03c8761650bdb5b40aaf3e40d2c15f1ce";
const PARAKEET_BASE: &str =
    "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/8f23f0c03c8761650bdb5b40aaf3e40d2c15f1ce";
/// Commit the `v4.0` tag of `snakers4/silero-vad` points to.
pub const SILERO_REVISION: &str = "915dd3d639b8333a52e001af095f87c5b7f1e0ac";
const SILERO_URL: &str =
    "https://github.com/snakers4/silero-vad/raw/915dd3d639b8333a52e001af095f87c5b7f1e0ac/files/silero_vad.onnx";

struct ModelFile {
    /// Relative path inside the models folder.
    path: String,
    url: String,
    size: u64,
    /// Expected SHA-256, in lowercase hexadecimal.
    sha256: &'static str,
    /// Required for recording (transcription).
    required: bool,
}

const DIARIZATION_BASE: &str = "https://github.com/thewh1teagle/pyannote-rs/releases/download/v0.1.0";

fn files() -> Vec<ModelFile> {
    files_base()
}

fn files_base() -> Vec<ModelFile> {
    let parakeet = [
        ("config.json", 97, "666903c76b9798caf2c210afd4f6cd60b08a8dbf9800ec8d7a3bc0d2148ac466"),
        ("vocab.txt", 93_939, "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d"),
        ("nemo128.onnx", 139_764, "a9fde1486ebfcc08f328d75ad4610c67835fea58c73ba57e3209a6f6cf019e9f"),
        (
            "decoder_joint-model.int8.onnx",
            18_202_004,
            "eea7483ee3d1a30375daedc8ed83e3960c91b098812127a0d99d1c8977667a70",
        ),
        (
            "encoder-model.int8.onnx",
            652_183_999,
            "6139d2fa7e1b086097b277c7149725edbab89cc7c7ae64b23c741be4055aff09",
        ),
    ];
    let mut out: Vec<ModelFile> = parakeet
        .iter()
        .map(|(name, size, sha256)| ModelFile {
            path: format!("{PARAKEET_DIR}/{name}"),
            url: format!("{PARAKEET_BASE}/{name}"),
            size: *size,
            sha256,
            required: true,
        })
        .collect();
    out.push(ModelFile {
        path: SILERO_FILE.to_string(),
        url: SILERO_URL.to_string(),
        size: 1_807_522,
        sha256: "a35ebf52fd3ce5f1469b2a36158dba761bc47b973ea3382b3186ca15b1f5af28",
        required: true,
    });
    for (name, url_name, size, sha256) in [
        (
            crate::diarization::SEGMENTATION_MODEL,
            "segmentation-3.0.onnx",
            5_983_836,
            "b78fc48113bb46fd247ae6a9aea737079550c647638db961df7e0e1e9f4ba62e",
        ),
        (
            crate::diarization::EMBEDDING_MODEL,
            "wespeaker_en_voxceleb_CAM%2B%2B.onnx",
            29_292_684,
            "c46fad10b5f81e1aa4a60c162714208577093655076c5450f8c469e522ec54ef",
        ),
    ] {
        out.push(ModelFile {
            path: format!("diarizacion/{name}"),
            url: format!("{DIARIZATION_BASE}/{url_name}"),
            size,
            sha256,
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
    /// The models required for recording are present.
    pub ready: bool,
    /// The voice separation models are present.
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

/// `status`, with `ready` for the transcription model in the settings: the voice
/// detector and that model are on disk, or Parakeet, which `ensure_engine` falls
/// back to (D84).
pub fn status_for(models_dir: &Path, speech_model: &str) -> ModelStatus {
    let mut status = status(models_dir);
    status.ready = silero_path(models_dir).exists()
        && (speech_model_downloaded(models_dir, speech_model)
            || speech_model_downloaded(models_dir, DEFAULT_SPEECH_MODEL));
    status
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

/// Downloads the missing base files (Parakeet, Silero and voice separation).
pub async fn download_missing(models_dir: &Path, on_progress: impl FnMut(DownloadProgress)) -> Result<()> {
    download_files(models_dir, files(), READ_TIMEOUT, on_progress).await
}

/// Downloads a transcription model from the catalog, plus the voice detector if missing.
pub async fn download_speech_model(
    models_dir: &Path,
    id: &str,
    on_progress: impl FnMut(DownloadProgress),
) -> Result<()> {
    let spec = speech_model(id).ok_or_else(|| anyhow!(tr!("errors.unknownModel", model = id)))?;
    let mut files = spec_files(spec);
    files.extend(files_base().into_iter().filter(|f| f.path == SILERO_FILE));
    download_files(models_dir, files, READ_TIMEOUT, on_progress).await
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Fails with a translated error if the hash of the downloaded file is not the
/// one in the catalog.
fn check_hash(file: &ModelFile, actual: &str) -> Result<()> {
    if actual.eq_ignore_ascii_case(file.sha256) {
        Ok(())
    } else {
        Err(anyhow!(tr!("errors.downloadHash", file = file.path)))
    }
}

/// SHA-256 of a file on disk, in lowercase hexadecimal.
#[cfg(test)]
fn sha256_file(path: &Path) -> Result<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex(&hasher.finalize()))
}

/// Longest silence from the server, before it answers or between two pieces of a file.
/// Without it, a connection that stalls never ends, and no other model can be downloaded
/// until Nokoe quits. It does not limit the whole download, which can take hours.
const READ_TIMEOUT: Duration = Duration::from_secs(60);

/// Downloads the missing files. `on_progress` is called at most every 250 ms.
async fn download_files(
    models_dir: &Path,
    files: Vec<ModelFile>,
    read_timeout: Duration,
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
        .read_timeout(read_timeout)
        .build()?;
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    for file in files.iter().filter(|f| !is_present(models_dir, f)) {
        let dest = models_dir.join(&file.path);
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let part = dest.with_extension("part");
        log::info!("Downloading {} ({} bytes)", file.url, file.size);

        let response = client
            .get(&file.url)
            .send()
            .await
            .with_context(|| tr!("errors.downloadFailed", file = file.path))?;
        if !response.status().is_success() {
            return Err(anyhow!(tr!("errors.downloadStatus", file = file.path, status = response.status())));
        }

        let received = receive(response, file, &part, |written| {
            if last_emit.elapsed() >= Duration::from_millis(250) {
                last_emit = Instant::now();
                on_progress(DownloadProgress {
                    file: file.path.clone(),
                    downloaded_bytes: done + written,
                    total_bytes,
                });
            }
        })
        .await;
        if let Err(err) = received {
            // A retry starts from zero, so what arrived is of no use.
            let _ = tokio::fs::remove_file(&part).await;
            return Err(err);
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

/// Writes the body of `response` to `part` and checks its size and its hash. `on_written`
/// gets the bytes written so far. If it fails, `part` stays for the caller to delete.
async fn receive(
    response: reqwest::Response,
    file: &ModelFile,
    part: &Path,
    mut on_written: impl FnMut(u64),
) -> Result<()> {
    let mut out = tokio::fs::File::create(part).await?;
    let mut hasher = Sha256::new();
    let mut written: u64 = 0;
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.with_context(|| tr!("errors.downloadCut", file = file.path))?;
        out.write_all(&chunk).await?;
        hasher.update(&chunk);
        written += chunk.len() as u64;
        on_written(written);
    }
    out.flush().await?;

    if written != file.size {
        return Err(anyhow!(tr!("errors.downloadSize", file = file.path, written = written, size = file.size)));
    }
    check_hash(file, &hex(&hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_diarization_models_do_not_block_recording() {
        let dir = std::env::temp_dir().join(format!("mn-models-{}", std::process::id()));
        // Sparse files of the exact size: they take no disk space.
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
    fn every_file_has_a_sha256_and_a_pinned_url() {
        let mut all = files_base();
        all.extend(SPEECH_MODELS.iter().flat_map(spec_files));
        assert!(all.len() >= 9);
        for f in &all {
            assert_eq!(f.sha256.len(), 64, "{}", f.path);
            assert!(f.sha256.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')), "{}", f.path);
            assert!(f.url.starts_with("https://"), "{}", f.url);
            assert!(!f.url.contains("resolve/main"), "moving branch: {}", f.url);
            let pinned = f.url.contains(PARAKEET_REVISION)
                || f.url.contains(SILERO_REVISION)
                || f.url.contains(WHISPER_REVISION)
                || f.url.contains("/releases/download/v");
            assert!(pinned, "not pinned: {}", f.url);
        }
    }

    #[test]
    fn hash_of_a_known_content_matches_and_a_corrupt_one_is_rejected() {
        let dir = std::env::temp_dir().join(format!("mn-hash-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("x.bin");
        std::fs::write(&path, b"abc").unwrap();
        let actual = sha256_file(&path).unwrap();
        assert_eq!(actual, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let mut file = files_base().remove(0);
        file.sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(check_hash(&file, &actual).is_ok());
        std::fs::write(&path, b"abd").unwrap();
        let corrupt = sha256_file(&path).unwrap();
        assert!(check_hash(&file, &corrupt).is_err());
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

    /// What the local server of the tests below sends.
    const BODY: &[u8] = b"0123456789";

    /// Serves `BODY` on this computer, one connection per entry of `replies`: how many of
    /// its bytes to send, one every `pause`, or `None` to never answer. After an incomplete
    /// reply it stays connected and silent until the client hangs up.
    fn serve(pause: Duration, replies: Vec<Option<usize>>) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/model.bin", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for reply in replies {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut byte = [0u8];
                while !request.ends_with(b"\r\n\r\n") {
                    stream.read_exact(&mut byte).unwrap();
                    request.push(byte[0]);
                }
                if let Some(sent) = reply {
                    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", BODY.len());
                    stream.write_all(head.as_bytes()).unwrap();
                    for piece in BODY[..sent].chunks(1) {
                        std::thread::sleep(pause);
                        stream.write_all(piece).unwrap();
                    }
                }
                if reply != Some(BODY.len()) {
                    let _ = stream.read(&mut byte);
                }
            }
        });
        url
    }

    /// `BODY` at `url`, as a file of the catalog.
    fn body_file(url: &str) -> ModelFile {
        ModelFile {
            path: "test/model.bin".into(),
            url: url.into(),
            size: BODY.len() as u64,
            sha256: hex(&Sha256::digest(BODY)).leak(),
            required: false,
        }
    }

    /// Downloads `file` as a model of the catalog would be. A download that never ends fails
    /// the test instead of hanging it.
    async fn download(file: ModelFile, dir: &Path, read_timeout: Duration) -> Result<()> {
        tokio::time::timeout(Duration::from_secs(20), download_files(dir, vec![file], read_timeout, |_| {}))
            .await
            .expect("the download never ended")
    }

    #[tokio::test]
    async fn a_download_that_stalls_is_cut_and_can_be_retried() {
        let dir = std::env::temp_dir().join(format!("nokoe-stall-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // Silent halfway through the file, then before answering, then well.
        let url = serve(Duration::ZERO, vec![Some(4), None, Some(BODY.len())]);
        let read_timeout = Duration::from_millis(500);

        let err = download(body_file(&url), &dir, read_timeout).await.unwrap_err();
        assert_eq!(err.to_string(), "The download of test/model.bin was cut off");
        assert!(!dir.join("test/model.part").exists());
        assert!(!dir.join("test/model.bin").exists());

        let err = download(body_file(&url), &dir, read_timeout).await.unwrap_err();
        assert_eq!(err.to_string(), "Could not download test/model.bin");

        download(body_file(&url), &dir, READ_TIMEOUT).await.unwrap();
        assert_eq!(std::fs::read(dir.join("test/model.bin")).unwrap(), BODY);
        assert!(!dir.join("test/model.part").exists());
        std::fs::remove_dir_all(dir).ok();
    }

    #[tokio::test]
    async fn a_slow_download_can_take_longer_than_the_read_timeout() {
        let dir = std::env::temp_dir().join(format!("nokoe-slow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let url = serve(Duration::from_millis(150), vec![Some(BODY.len())]);
        let read_timeout = Duration::from_secs(1);

        let start = Instant::now();
        download(body_file(&url), &dir, read_timeout).await.unwrap();
        assert!(start.elapsed() > read_timeout, "{:?}", start.elapsed());
        assert_eq!(std::fs::read(dir.join("test/model.bin")).unwrap(), BODY);
        std::fs::remove_dir_all(dir).ok();
    }

    #[tokio::test]
    async fn a_download_with_the_wrong_size_or_hash_leaves_no_file() {
        let dir = std::env::temp_dir().join(format!("nokoe-wrong-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let url = serve(Duration::ZERO, vec![Some(BODY.len()); 2]);
        let larger = ModelFile { size: BODY.len() as u64 + 1, ..body_file(&url) };
        let other = ModelFile { sha256: hex(&Sha256::digest(b"other")).leak(), ..body_file(&url) };

        for (file, message) in [
            (larger, "Unexpected size for test/model.bin: 10 bytes instead of 11"),
            (other, "The downloaded test/model.bin does not match the expected checksum and was discarded"),
        ] {
            let err = download(file, &dir, READ_TIMEOUT).await.unwrap_err();
            assert_eq!(err.to_string(), message);
            assert!(!dir.join("test/model.part").exists());
            assert!(!dir.join("test/model.bin").exists());
        }
        std::fs::remove_dir_all(dir).ok();
    }

    /// Real download of the smallest file (Silero, 1.8 MB) through the new code.
    /// Run with `cargo test --lib models::tests::downloads_silero -- --ignored`.
    #[tokio::test]
    #[ignore = "needs network"]
    async fn downloads_silero_and_verifies_it() {
        let dir = std::env::temp_dir().join(format!("mn-real-dl-{}", std::process::id()));
        let silero: Vec<_> = files_base().into_iter().filter(|f| f.path == SILERO_FILE).collect();
        download_files(&dir, silero, READ_TIMEOUT, |_| {}).await.unwrap();
        let path = silero_path(&dir);
        assert_eq!(
            sha256_file(&path).unwrap(),
            "a35ebf52fd3ce5f1469b2a36158dba761bc47b973ea3382b3186ca15b1f5af28"
        );
        assert!(!path.with_extension("part").exists());
        std::fs::remove_dir_all(dir).ok();
    }

    /// A catalog entry with a wrong hash must leave no file behind.
    #[tokio::test]
    #[ignore = "needs network"]
    async fn download_with_wrong_hash_is_deleted() {
        let dir = std::env::temp_dir().join(format!("mn-real-bad-{}", std::process::id()));
        let mut silero: Vec<_> = files_base().into_iter().filter(|f| f.path == SILERO_FILE).collect();
        silero[0].sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        assert!(download_files(&dir, silero, READ_TIMEOUT, |_| {}).await.is_err());
        assert!(!silero_path(&dir).exists());
        assert!(!silero_path(&dir).with_extension("part").exists());
        std::fs::remove_dir_all(dir).ok();
    }
}

// ── Transcription model catalog (D40) ───────────────────────────────────────

/// Default model: fast and accurate in Spanish and English.
pub const DEFAULT_SPEECH_MODEL: &str = "parakeet-v3";

/// Commit of `ggerganov/whisper.cpp` the ggml files are downloaded from.
pub const WHISPER_REVISION: &str = "5359861c739e955e79d9a303bcbc70fb988958b1";
const WHISPER_BASE: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EngineKind {
    Parakeet,
    Whisper,
}

/// Languages offered as preferred languages, with their names.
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

/// A transcription language as the window sends it: empty (detect it) or a code of two
/// or three lowercase letters. Whisper turns it into a C string and aborts on a
/// zero byte, so anything else is refused before it gets there.
pub fn is_language_code(code: &str) -> bool {
    code.is_empty() || ((2..=3).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase()))
}

/// Parakeet v3 languages (25 European ones) among those offered.
const PARAKEET_LANGUAGES: &[&str] = &["es", "en", "fr", "de", "it", "pt"];

struct SpeechModelSpec {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    engine: EngineKind,
    /// Rough grade for Spanish, English and Catalan, like Handy's.
    grades: &'static [(&'static str, &'static str)],
    /// From 1 (slow) to 4 (very fast) on an Apple Silicon Mac.
    speed: u8,
    /// Whisper `ggml` file (Parakeet has several fixed files).
    whisper_file: Option<(&'static str, u64, &'static str)>,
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
        whisper_file: Some(("ggml-large-v3-turbo-q5_0.bin", 574_041_195, "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2")),
        tag: Some("Recomendado"),
    },
    SpeechModelSpec {
        id: "whisper-small",
        name: "Whisper Small",
        description: "Ligero y con muchos idiomas, pero menos preciso",
        engine: EngineKind::Whisper,
        grades: &[("es", "B+"), ("en", "B"), ("ca", "C")],
        speed: 3,
        whisper_file: Some(("ggml-small-q8_0.bin", 264_464_607, "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f")),
        tag: None,
    },
    SpeechModelSpec {
        id: "whisper-large-v3",
        name: "Whisper Large v3",
        description: "El más preciso en catalán y otros idiomas, pero más lento",
        engine: EngineKind::Whisper,
        grades: &[("es", "A+"), ("en", "A-"), ("ca", "A-")],
        speed: 1,
        whisper_file: Some(("ggml-large-v3-q5_0.bin", 1_081_140_203, "d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1")),
        tag: Some("Más preciso"),
    },
];

/// A transcription model for the Models section.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechModelInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub engine: EngineKind,
    pub grades: Vec<LanguageGrade>,
    /// Languages it supports among those offered as preferred.
    pub languages: Vec<&'static str>,
    pub speed: u8,
    pub size_bytes: u64,
    pub downloaded: bool,
    /// Usable on this system (Whisper needs macOS or Windows).
    pub available: bool,
    /// Runs on the CPU only on this system (Whisper on Windows): slow, above all live.
    pub cpu_only: bool,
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

/// Engine of a catalog model.
pub fn speech_model_engine(id: &str) -> Option<EngineKind> {
    speech_model(id).map(|m| m.engine)
}

/// File of a Whisper model from the catalog.
pub fn whisper_model_path(models_dir: &Path, id: &str) -> Option<PathBuf> {
    let (file, _, _) = speech_model(id)?.whisper_file?;
    Some(models_dir.join("whisper").join(file))
}

fn spec_files(spec: &SpeechModelSpec) -> Vec<ModelFile> {
    match spec.whisper_file {
        Some((file, size, sha256)) => vec![ModelFile {
            path: format!("whisper/{file}"),
            url: format!("{WHISPER_BASE}/{file}"),
            size,
            sha256,
            required: false,
        }],
        None => files_base().into_iter().filter(|f| f.path.starts_with(PARAKEET_DIR)).collect(),
    }
}

/// Whether all the model's files are present.
pub fn speech_model_downloaded(models_dir: &Path, id: &str) -> bool {
    speech_model(id).is_some_and(|spec| spec_files(spec).iter().all(|f| is_present(models_dir, f)))
}

/// Catalog, with what has been downloaded.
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
            available: spec.engine == EngineKind::Parakeet || cfg!(any(target_os = "macos", target_os = "windows")),
            cpu_only: spec.engine == EngineKind::Whisper && cfg!(target_os = "windows"),
            tag: spec.tag,
        })
        .collect()
}

/// Deletes the files of a Whisper model (Parakeet cannot be deleted: it is the
/// default).
pub fn delete_speech_model(models_dir: &Path, id: &str) -> Result<()> {
    let spec = speech_model(id).ok_or_else(|| anyhow!(tr!("errors.unknownModel", model = id)))?;
    if spec.engine == EngineKind::Parakeet {
        return Err(anyhow!(tr!("errors.parakeetIsDefault")));
    }
    for file in spec_files(spec) {
        let path = models_dir.join(&file.path);
        if path.exists() {
            std::fs::remove_file(&path).with_context(|| tr!("errors.deleteFile", path = path.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod catalog_tests {
    use super::*;

    #[test]
    fn catalog_has_parakeet_first_and_whisper_for_catalan() {
        let dir = std::env::temp_dir().join(format!("mn-catalog-{}", std::process::id()));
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
    fn whisper_is_available_on_mac_and_windows_and_only_warns_on_windows() {
        let dir = std::env::temp_dir().join(format!("mn-avail-{}", std::process::id()));
        let supported = cfg!(any(target_os = "macos", target_os = "windows"));
        for m in speech_models(&dir) {
            match m.engine {
                // Parakeet works everywhere and never gets the CPU warning.
                EngineKind::Parakeet => assert!(m.available && !m.cpu_only, "{}", m.id),
                EngineKind::Whisper => {
                    assert_eq!(m.available, supported, "{}", m.id);
                    assert_eq!(m.cpu_only, cfg!(target_os = "windows"), "{}", m.id);
                }
            }
        }
    }

    #[test]
    fn whisper_files_live_in_their_folder_and_parakeet_cannot_be_deleted() {
        let dir = Path::new("/models");
        assert_eq!(
            whisper_model_path(dir, "whisper-small"),
            Some(PathBuf::from("/models/whisper/ggml-small-q8_0.bin"))
        );
        assert_eq!(whisper_model_path(dir, DEFAULT_SPEECH_MODEL), None);
        assert!(delete_speech_model(dir, DEFAULT_SPEECH_MODEL).is_err());
        assert_eq!(speech_model_engine("whisper-large-v3"), Some(EngineKind::Whisper));
    }

    #[test]
    fn status_for_counts_the_chosen_model_or_parakeet() {
        let root = std::env::temp_dir().join(format!("nokoe-status-for-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let touch = |path: &Path, size: u64| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::File::create(path).unwrap().set_len(size).unwrap();
        };

        assert!(!status_for(&root, "whisper-small").ready);

        // Whisper without Silero is not ready.
        let whisper_size = speech_models(&root)
            .into_iter()
            .find(|m| m.id == "whisper-small")
            .unwrap()
            .size_bytes;
        let whisper_path = whisper_model_path(&root, "whisper-small").unwrap();
        touch(&whisper_path, whisper_size);
        assert!(!status_for(&root, "whisper-small").ready);

        // Silero + Whisper: ready for Whisper, not ready for Parakeet-only status().
        let silero_size = files().into_iter().find(|f| f.path == SILERO_FILE).unwrap().size;
        touch(&silero_path(&root), silero_size);
        assert!(status_for(&root, "whisper-small").ready);
        assert!(!status(&root).ready);

        // Silero + Parakeet fallback: ready even when speech_model is a missing Whisper model.
        std::fs::remove_file(&whisper_path).unwrap();
        for f in files().into_iter().filter(|f| f.path.starts_with(PARAKEET_DIR)) {
            touch(&root.join(&f.path), f.size);
        }
        assert!(status_for(&root, "whisper-small").ready);

        let _ = std::fs::remove_dir_all(&root);
    }
}
