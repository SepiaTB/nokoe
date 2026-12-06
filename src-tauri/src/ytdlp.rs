//! Import from a URL (D52, D58): downloads the audio of a video or podcast with
//! yt-dlp, which the app fetches itself the first time, like the models.
//!
//! - The tool is the official standalone executable from the yt-dlp GitHub releases
//!   (`yt-dlp_macos` or `yt-dlp.exe`, no Python), verified against the release's
//!   `SHA2-256SUMS` before it is used, and stored in `<models>/yt-dlp/`.
//! - It is kept up to date by comparing the hash of the installed file with the one
//!   in the latest release's `SHA2-256SUMS`, at most once a week. If the check fails
//!   (no network), the installed one is used. A download older than the installed
//!   version, or than `MIN_VERSION` for a first install, is never installed (S25).
//! - It runs without a shell, with a fixed list of arguments, only the validated URL
//!   after `--`, and writing only into a scratch folder.
//!
//! Everything here that does not touch the network or run the tool is pure, so it is
//! tested without network access.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Local, TimeZone};
use futures_util::StreamExt;
use reqwest::Url;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

use crate::models::DownloadProgress;

/// Folder inside the models folder.
pub const TOOL_DIR: &str = "yt-dlp";
const CHECKSUMS_FILE: &str = "SHA2-256SUMS";
/// The OpenPGP signature of the checksums, by yt-dlp's release signing key.
const SIGNATURE_FILE: &str = "SHA2-256SUMS.sig";
/// yt-dlp's release signing key (`public.key` in its repository): Simon Sawicki
/// (yt-dlp signing key), RSA 4096, created on February 26, 2023.
const SIGNING_KEY: &str = include_str!("ytdlp-signing-key.asc");
const RELEASE_BASE: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download";
/// The installed tool is compared with the latest release at most this often.
const UPDATE_AFTER: Duration = Duration::from_secs(7 * 24 * 3600);
/// The oldest yt-dlp accepted when there is no installed version to compare with: a
/// first install, or one whose version cannot be read (S25). It is the release in
/// `tests/fixtures/ytdlp`. Raise it on purpose, like a model's hash; never lower it.
const MIN_VERSION: &str = "2026.11.23";
/// How long `yt-dlp --version` may take: the macOS build unpacks itself first.
const VERSION_TIMEOUT: Duration = Duration::from_secs(60);
/// A verified download waits under this name while its version is checked. A prefix,
/// so the Windows file still ends in `.exe` and can run.
const CANDIDATE_PREFIX: &str = "new-";
/// Marks the last time the tool was checked (its modification time is what matters).
const STAMP_FILE: &str = "checked";
/// Name of the downloaded file inside the scratch folder (`audio.m4a`).
const OUTPUT_STEM: &str = "audio";
const MAX_URL_LEN: usize = 2048;

/// Format selector: stereo AAC-LC (m4a) or mp3, which `symphonia` decodes. It must not
/// take "the best audio" without this: on YouTube that is 5.1 AAC, which it cannot read,
/// and HE-AAC (`mp4a.40.5`), which it cannot either. `<=?2` also accepts sites that do
/// not say the channels. If there is no audio-only stream, a small mp4 stands in.
///
/// The last option is the smallest mp4 served as a plain file over HTTP, whatever its
/// codecs say. It is for sites whose only audio-only streams are HLS in MPEG-TS, which
/// `symphonia` cannot read, and which do not declare the codecs of the mp4 (TED).
const AUDIO_FORMAT: &str = "ba[acodec=mp4a.40.2][audio_channels<=?2]/ba[acodec=aac][audio_channels<=?2]\
/ba[ext=mp3]/ba[acodec=mp3]/ba[ext=m4a][acodec!^=mp4a.40.5][audio_channels<=?2]\
/b[ext=mp4][height<=480][acodec=mp4a.40.2][audio_channels<=?2]/b[ext=mp3]\
/w[ext=mp4][protocol^=http]";

/// Name of the release asset for this system, as listed in the GitHub releases.
pub fn asset_name() -> Option<&'static str> {
    if cfg!(target_os = "macos") {
        Some("yt-dlp_macos")
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        Some("yt-dlp_arm64.exe")
    } else if cfg!(target_os = "windows") {
        Some("yt-dlp.exe")
    } else {
        None
    }
}

/// Where the tool is stored.
pub fn tool_path(models_dir: &Path) -> Option<PathBuf> {
    asset_name().map(|name| models_dir.join(TOOL_DIR).join(name))
}

// ── URL ─────────────────────────────────────────────────────────────────────

/// Accepts only a plain http(s) URL: no spaces or control characters, no credentials,
/// and a host. What yt-dlp receives is the normalized form, after `--`.
pub fn validate_url(input: &str) -> Result<Url> {
    let input = input.trim();
    if input.is_empty() || input.len() > MAX_URL_LEN || input.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(anyhow!(tr!("errors.urlInvalid")));
    }
    let url = Url::parse(input).map_err(|_| anyhow!(tr!("errors.urlInvalid")))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(anyhow!(tr!("errors.urlScheme")));
    }
    if url.host_str().is_none_or(str::is_empty) || !url.username().is_empty() || url.password().is_some() {
        return Err(anyhow!(tr!("errors.urlInvalid")));
    }
    Ok(url)
}

/// The arguments for yt-dlp. A fixed list: the only user-controlled value is the URL,
/// already validated and placed after `--` so it can never be read as an option.
///
/// - `--ignore-config`, `--no-plugin-dirs`, `--no-exec` and `--no-cache-dir`: nothing
///   is read from the user's configuration or plugins, no command runs after the
///   download and nothing is written outside the scratch folder.
/// - The format is audio that `symphonia` decodes (m4a or mp3), with no post-processing
///   (that would need ffmpeg). If there is no audio-only stream, a small mp4 stands in.
/// - `--write-info-json` leaves the title and the date next to the audio.
pub fn build_args(url: &Url, dir: &Path) -> Vec<OsString> {
    let fixed = [
        "--ignore-config",
        "--no-plugin-dirs",
        "--no-exec",
        "--no-cache-dir",
        "--no-update",
        "--no-playlist",
        "--playlist-items",
        "1",
        "--no-mtime",
        "--no-colors",
        "--max-filesize",
        "2G",
        "--socket-timeout",
        "30",
        "--write-info-json",
        "--quiet",
        "--progress",
        "--newline",
        "--progress-template",
        "download:MN %(progress.downloaded_bytes)s %(progress.total_bytes)s %(progress.total_bytes_estimate)s",
        "-f",
        AUDIO_FORMAT,
        "-o",
        // Fixed template: the file name never comes from the video.
        "audio.%(ext)s",
        "-P",
    ];
    let mut args: Vec<OsString> = fixed.iter().map(OsString::from).collect();
    args.push(dir.as_os_str().to_owned());
    args.push("--".into());
    args.push(url.as_str().into());
    args
}

/// Fraction (0 to 1) from a progress line of the template in `build_args`
/// ("MN <downloaded> <total> <estimated total>", with `NA` for what is unknown).
pub fn parse_progress(line: &str) -> Option<f32> {
    let mut parts = line.split_whitespace();
    if parts.next()? != "MN" {
        return None;
    }
    let mut numbers = parts.map(|p| p.parse::<f64>().ok());
    let downloaded = numbers.next()??;
    let total = numbers.next().flatten().or(numbers.next().flatten())?;
    (total > 0.0).then(|| (downloaded / total).clamp(0.0, 1.0) as f32)
}

// ── What the video says about itself ────────────────────────────────────────

/// The part of the info JSON that is used.
#[derive(Debug, Default, Deserialize)]
pub struct VideoInfo {
    pub title: Option<String>,
    /// Unix time of the upload.
    pub timestamp: Option<i64>,
    /// `YYYYMMDD`.
    pub upload_date: Option<String>,
    /// A link straight to an audio or video file, not to a page about it.
    #[serde(default)]
    pub direct: bool,
}

impl VideoInfo {
    pub fn parse(json: &str) -> Result<Self> {
        Ok(serde_json::from_str(json)?)
    }

    /// Title for the meeting: no control characters and not too long. None for a
    /// direct link, whose "title" is only the file name: the notes give a better one,
    /// as with an imported file.
    pub fn clean_title(&self) -> Option<String> {
        if self.direct {
            return None;
        }
        let title: String = self
            .title
            .as_deref()?
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let title: String = title.chars().take(200).collect();
        (!title.is_empty()).then_some(title)
    }

    /// When it was published: the exact time if known, else the day.
    pub fn published_at(&self) -> Option<DateTime<Local>> {
        if let Some(local) = self.timestamp.and_then(|t| Local.timestamp_opt(t, 0).single()) {
            return Some(local);
        }
        let date = chrono::NaiveDate::parse_from_str(self.upload_date.as_deref()?, "%Y%m%d").ok()?;
        Local.from_local_datetime(&date.and_hms_opt(0, 0, 0)?).earliest()
    }
}

// ── Checksums ───────────────────────────────────────────────────────────────

/// The hash of `asset` in a `SHA2-256SUMS` file: lines of "<64 hex digits>  <name>"
/// (or " *<name>" in binary mode).
pub fn parse_checksum(sums: &str, asset: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, name) = line.split_once(char::is_whitespace)?;
        let name = name.trim_start().trim_start_matches('*');
        let valid = hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit());
        (valid && name == asset).then(|| hash.to_ascii_lowercase())
    })
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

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

// ── Installing and updating the tool ────────────────────────────────────────

fn is_recent(stamp: &Path) -> bool {
    std::fs::metadata(stamp)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < UPDATE_AFTER)
}

fn touch_stamp(dir: &Path) {
    let _ = std::fs::write(dir.join(STAMP_FILE), Local::now().to_rfc3339());
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<()> {
    Ok(())
}

async fn fetch_release_file(client: &reqwest::Client, name: &str) -> Result<Vec<u8>> {
    let url = format!("{RELEASE_BASE}/{name}");
    let response = client.get(&url).send().await.with_context(|| tr!("errors.ytdlpDownload"))?;
    if !response.status().is_success() {
        return Err(anyhow!(tr!("errors.ytdlpStatus", status = response.status())));
    }
    Ok(response.bytes().await?.to_vec())
}

/// The latest release's checksums, once their signature checks out: a compromised
/// release, whose checksums would match a malicious file, is refused.
async fn fetch_checksums(client: &reqwest::Client) -> Result<String> {
    let sums = fetch_release_file(client, CHECKSUMS_FILE).await?;
    let signature = fetch_release_file(client, SIGNATURE_FILE).await?;
    verify_checksums(&sums, &signature)?;
    Ok(String::from_utf8_lossy(&sums).into_owned())
}

/// Checks the detached OpenPGP signature of a `SHA2-256SUMS` file against yt-dlp's
/// release signing key, embedded in the app.
pub fn verify_checksums(sums: &[u8], signature: &[u8]) -> Result<()> {
    let key = crate::openpgp::public_key(SIGNING_KEY).map_err(|e| anyhow!("yt-dlp signing key: {e}"))?;
    crate::openpgp::verify(&key, sums, signature).map_err(|reason| {
        log::warn!("yt-dlp checksums refused: {reason}");
        anyhow!(tr!("errors.ytdlpSignature"))
    })
}

/// A yt-dlp version: the date of its release (`2026.11.30`), sometimes with a fourth
/// number for another release on the same day (`2026.11.30.1`). Compared number by
/// number; a missing fourth number is 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct YtDlpVersion([u32; 4]);

impl YtDlpVersion {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split('.');
        let year = parts.next()?;
        if year.len() != 4 {
            return None;
        }
        let parse_part = |part: &str| {
            if part.is_empty() || part.len() > 9 || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            part.parse::<u32>().ok()
        };
        let year = parse_part(year)?;
        let month = parse_part(parts.next()?)?;
        let day = parse_part(parts.next()?)?;
        let revision = match parts.next() {
            Some(part) => parse_part(part)?,
            None => 0,
        };
        if parts.next().is_some() {
            return None;
        }
        Some(Self([year, month, day, revision]))
    }
}

impl std::fmt::Display for YtDlpVersion {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [year, month, day, revision] = self.0;
        write!(formatter, "{year:04}.{month:02}.{day:02}")?;
        if revision != 0 {
            write!(formatter, ".{revision}")?;
        }
        Ok(())
    }
}

pub fn min_version() -> YtDlpVersion {
    YtDlpVersion::parse(MIN_VERSION).expect("MIN_VERSION is a valid version")
}

/// What to do with a download that matched the signed checksums (S25).
#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Install it.
    Accept,
    /// It is older than `floor`: the installed version, or `MIN_VERSION` when there
    /// is no installed version to compare with. Do not install it.
    Older { version: YtDlpVersion, floor: YtDlpVersion },
    /// Its version could not be read. Do not install it.
    Unknown,
}

pub fn judge(candidate: Option<YtDlpVersion>, installed: Option<YtDlpVersion>) -> Verdict {
    let Some(version) = candidate else { return Verdict::Unknown };
    let floor = installed.unwrap_or_else(min_version);
    if version < floor {
        Verdict::Older { version, floor }
    } else {
        Verdict::Accept
    }
}

/// The version a yt-dlp executable says it is (`--ignore-config --version`), or None
/// if it does not run, takes longer than `VERSION_TIMEOUT`, fails, or prints something
/// else. Only the first word of the first non-empty line of its output counts.
pub async fn read_version(bin: &Path) -> Option<YtDlpVersion> {
    let mut command = tokio::process::Command::new(bin);
    command
        .args(["--ignore-config", "--version"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    let output = tokio::time::timeout(VERSION_TIMEOUT, command.output()).await.ok()?.ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout.lines().find(|line| !line.trim().is_empty())?;
    YtDlpVersion::parse(line.split_whitespace().next()?)
}

/// Installs a download that matched the signed checksums, unless it is older than the
/// installed version, or than `MIN_VERSION` when there is none to compare with (S25).
/// Keeping the installed one is not an error: the reason is logged and the week's check
/// counts as done.
async fn adopt(dir: &Path, candidate: &Path, bin: &Path, present: bool) -> Result<()> {
    let new = read_version(candidate).await;
    let old = if present { read_version(bin).await } else { None };
    // `judge` accepts only a candidate with a version. Matching on the pair takes that
    // version without an `expect` (a panic aborts the release build); an `Accept`
    // without one cannot happen, and would install nothing.
    match (judge(new, old), new) {
        (Verdict::Accept, Some(version)) => {
            tokio::fs::rename(candidate, bin).await?;
            touch_stamp(dir);
            if present {
                let old = old.map_or_else(|| "unknown".to_owned(), |version| version.to_string());
                log::info!("yt-dlp updated from {old} to {version}");
            } else {
                log::info!("yt-dlp {version} installed");
            }
        }
        (Verdict::Older { version, floor }, _) => {
            let _ = tokio::fs::remove_file(candidate).await;
            if !present {
                return Err(anyhow!(tr!("errors.ytdlpOlder", version = version, minimum = floor)));
            }
            log::warn!("yt-dlp {version} from the latest release is older than {floor}: the installed one is kept");
            touch_stamp(dir);
        }
        (Verdict::Unknown | Verdict::Accept, _) => {
            let _ = tokio::fs::remove_file(candidate).await;
            return Err(anyhow!(tr!("errors.ytdlpVersionUnknown")));
        }
    }
    Ok(())
}

/// Returns the path of the tool, downloading it if it is missing and updating it if
/// it has not been checked for a week. `on_progress` reports the download.
pub async fn ensure_tool(models_dir: &Path, mut on_progress: impl FnMut(DownloadProgress)) -> Result<PathBuf> {
    let asset = asset_name().ok_or_else(|| anyhow!(tr!("errors.ytdlpUnsupported")))?;
    let dir = models_dir.join(TOOL_DIR);
    let bin = dir.join(asset);
    let present = bin.is_file();
    if present && is_recent(&dir.join(STAMP_FILE)) {
        return Ok(bin);
    }

    match install_or_update(&dir, &bin, asset, present, &mut on_progress).await {
        Ok(()) => Ok(bin),
        // Offline or GitHub down: what is installed still works.
        Err(e) if present => {
            log::warn!("yt-dlp could not be updated, the installed one is used: {e:#}");
            Ok(bin)
        }
        Err(e) => Err(e),
    }
}

async fn install_or_update(
    dir: &Path,
    bin: &Path,
    asset: &str,
    present: bool,
    on_progress: &mut impl FnMut(DownloadProgress),
) -> Result<()> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(600))
        .build()?;
    let sums = fetch_checksums(&client).await?;
    let expected = parse_checksum(&sums, asset).ok_or_else(|| anyhow!(tr!("errors.ytdlpChecksumMissing", file = asset)))?;

    tokio::fs::create_dir_all(dir).await?;
    let candidate = dir.join(format!("{CANDIDATE_PREFIX}{asset}"));
    let _ = tokio::fs::remove_file(&candidate).await;
    if present && sha256_file(bin).is_ok_and(|h| h == expected) {
        log::info!("yt-dlp is up to date");
        touch_stamp(dir);
        return Ok(());
    }

    let url = format!("{RELEASE_BASE}/{asset}");
    log::info!("Downloading {url}");
    let response = client.get(&url).send().await.with_context(|| tr!("errors.ytdlpDownload"))?;
    if !response.status().is_success() {
        return Err(anyhow!(tr!("errors.ytdlpStatus", status = response.status())));
    }
    let total = response.content_length().unwrap_or(0);
    let part = dir.join(format!("{asset}.part"));
    let mut out = tokio::fs::File::create(&part).await?;
    let mut hasher = Sha256::new();
    let mut written: u64 = 0;
    let mut last_emit = std::time::Instant::now() - Duration::from_secs(1);
    let mut stream = response.bytes_stream();
    let result: Result<()> = async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.with_context(|| tr!("errors.ytdlpDownload"))?;
            hasher.update(&chunk);
            out.write_all(&chunk).await?;
            written += chunk.len() as u64;
            if last_emit.elapsed() >= Duration::from_millis(250) {
                last_emit = std::time::Instant::now();
                on_progress(DownloadProgress { file: asset.to_string(), downloaded_bytes: written, total_bytes: total });
            }
        }
        out.flush().await?;
        Ok(())
    }
    .await;
    drop(out);
    if let Err(e) = result {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(e);
    }
    // Never run what does not match the release's checksum.
    if hex(&hasher.finalize()) != expected {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(anyhow!(tr!("errors.ytdlpChecksum")));
    }
    make_executable(&part)?;
    tokio::fs::rename(&part, &candidate).await?;
    adopt(dir, &candidate, bin, present).await?;
    on_progress(DownloadProgress { file: asset.to_string(), downloaded_bytes: written, total_bytes: written });
    Ok(())
}

// ── Downloading the audio ───────────────────────────────────────────────────

/// A scratch folder that is removed, with whatever is in it, when it goes out of scope.
pub struct ScratchDir(PathBuf);

impl ScratchDir {
    pub fn create() -> Result<Self> {
        // The counter keeps two folders created at the same time by one process apart
        // (the tests run in parallel), like `EmptyDir` in `notes/providers.rs`.
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let n = COUNT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("nokoe-url-{}-{nanos}-{n}", std::process::id()));
        std::fs::create_dir(&path)?;
        Ok(Self(path))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The audio file yt-dlp left in `dir` (the largest `audio.*` that can be decoded).
pub fn find_audio(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            name.strip_prefix(&format!("{OUTPUT_STEM}."))
                .is_some_and(|ext| crate::audio::import::EXTENSIONS.contains(&ext))
        })
        .max_by_key(|e| e.metadata().map(|m| m.len()).unwrap_or(0))
        .map(|e| e.path())
}

/// Downloads the audio of `url` into `dir`. `on_progress` receives a fraction from 0
/// to 1. Returns the audio file and what the video says about itself.
pub async fn download_audio(
    tool: &Path,
    url: &Url,
    dir: &Path,
    mut on_progress: impl FnMut(f32),
) -> Result<(PathBuf, VideoInfo)> {
    let mut command = tokio::process::Command::new(tool);
    command
        .args(build_args(url, dir))
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let mut child = command.spawn().with_context(|| tr!("errors.ytdlpStart"))?;

    let mut stderr = child.stderr.take().expect("piped");
    let stderr_task = tokio::spawn(async move {
        let mut text = String::new();
        // Enough to find the error, without keeping a runaway output in memory.
        let _ = (&mut stderr).take(64 * 1024).read_to_string(&mut text).await;
        text
    });
    let mut lines = BufReader::new(child.stdout.take().expect("piped")).lines();
    while let Some(line) = lines.next_line().await? {
        if let Some(p) = parse_progress(&line) {
            on_progress(p);
        }
    }
    let status = child.wait().await?;
    let stderr = stderr_task.await.unwrap_or_default();
    if !status.success() {
        return Err(anyhow!(tr!("errors.ytdlpFailed", detail = error_detail(&stderr))));
    }

    let audio = find_audio(dir).ok_or_else(|| anyhow!(tr!("errors.urlNoAudio")))?;
    let info = std::fs::read_to_string(dir.join(format!("{OUTPUT_STEM}.info.json")))
        .ok()
        .and_then(|json| VideoInfo::parse(&json).ok())
        .unwrap_or_default();
    Ok((audio, info))
}

/// The reason yt-dlp gives: its last "ERROR:" line, or the last line.
fn error_detail(stderr: &str) -> String {
    let line = stderr
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with("ERROR:"))
        .or_else(|| stderr.lines().rev().find(|l| !l.trim().is_empty()))
        .unwrap_or("");
    let line = line.trim().trim_start_matches("ERROR:").trim();
    line.chars().take(300).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_yt_dlp_versions() {
        assert_eq!(YtDlpVersion::parse("  2026.11.30\n"), Some(YtDlpVersion([2026, 11, 30, 0])));
        assert_eq!(YtDlpVersion::parse("2026.11.30.1"), Some(YtDlpVersion([2026, 11, 30, 1])));
        assert_eq!(YtDlpVersion::parse("2024.07.09.232843"), Some(YtDlpVersion([2024, 7, 9, 232843])));
        for invalid in ["v2026.11.30", "2026.11", "2026.11.30.1.2", "2026.11.x", "", "2026..30", "2026.1.0000000000"] {
            assert_eq!(YtDlpVersion::parse(invalid), None, "{invalid}");
        }
        assert_eq!(YtDlpVersion::parse("2026.1.5").unwrap().to_string(), "2026.01.05");
        assert_eq!(YtDlpVersion::parse("2026.11.30.1").unwrap().to_string(), "2026.11.30.1");
    }

    #[test]
    fn versions_compare_as_numbers() {
        let version = |text| YtDlpVersion::parse(text).unwrap();
        assert!(version("2026.11.30") > version("2026.11.23"));
        assert!(version("2026.11.30.1") > version("2026.11.30"));
        assert!(version("2027.01.02") > version("2026.12.31"));
        assert!(version("2026.2.1") < version("2026.10.1"));
        assert_eq!(version("2026.11.30"), version("2026.11.30.0"));
    }

    #[test]
    fn the_minimum_is_a_valid_version() {
        assert_eq!(min_version().to_string(), MIN_VERSION);
    }

    #[test]
    fn judges_a_download_against_the_installed_version() {
        let older = YtDlpVersion::parse("2026.10.01").unwrap();
        let intermediate = YtDlpVersion::parse("2026.11.01");
        let minimum = min_version();
        let newer = YtDlpVersion::parse("2026.11.30");
        assert_eq!(judge(Some(older), Some(minimum)), Verdict::Older { version: older, floor: minimum });
        // Above the minimum but older than what is installed: the floor is the installed one.
        let installed = YtDlpVersion::parse("2026.11.30").unwrap();
        let between = YtDlpVersion::parse("2026.11.25").unwrap();
        assert_eq!(judge(Some(between), Some(installed)), Verdict::Older { version: between, floor: installed });
        assert_eq!(judge(Some(minimum), Some(minimum)), Verdict::Accept);
        assert_eq!(judge(newer, Some(minimum)), Verdict::Accept);
        assert_eq!(judge(Some(older), None), Verdict::Older { version: older, floor: minimum });
        assert_eq!(judge(Some(minimum), None), Verdict::Accept);
        assert_eq!(judge(newer, None), Verdict::Accept);
        assert_eq!(judge(intermediate, Some(older)), Verdict::Accept);
        assert_eq!(judge(None, Some(minimum)), Verdict::Unknown);
        assert_eq!(judge(None, None), Verdict::Unknown);
    }

    #[cfg(unix)]
    fn fake_tool(path: &Path, command: &str) {
        std::fs::write(path, format!("#!/bin/sh\n{command}\n")).unwrap();
        make_executable(path).unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn reads_the_version_a_tool_prints() {
        let scratch = ScratchDir::create().unwrap();
        let tool = scratch.path().join("tool");
        assert_eq!(read_version(&tool).await, None);
        fake_tool(&tool, "echo 2026.11.30");
        assert_eq!(read_version(&tool).await, YtDlpVersion::parse("2026.11.30"));
        fake_tool(&tool, "echo hello");
        assert_eq!(read_version(&tool).await, None);
        fake_tool(&tool, "echo 2026.11.30; exit 3");
        assert_eq!(read_version(&tool).await, None);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_older_download_keeps_the_installed_tool() {
        let scratch = ScratchDir::create().unwrap();
        let dir = scratch.path();
        let bin = dir.join("tool");
        let candidate = dir.join("new-tool");
        fake_tool(&bin, "echo 2026.11.30");
        fake_tool(&candidate, "echo 2026.11.23");
        adopt(dir, &candidate, &bin, true).await.unwrap();
        assert_eq!(std::fs::read_to_string(bin).unwrap(), "#!/bin/sh\necho 2026.11.30\n");
        assert!(!candidate.exists());
        assert!(dir.join(STAMP_FILE).is_file());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_newer_download_replaces_the_installed_tool() {
        let scratch = ScratchDir::create().unwrap();
        let dir = scratch.path();
        let bin = dir.join("tool");
        let candidate = dir.join("new-tool");
        fake_tool(&bin, "echo 2026.11.23");
        fake_tool(&candidate, "echo 2026.11.30");
        adopt(dir, &candidate, &bin, true).await.unwrap();
        assert_eq!(std::fs::read_to_string(bin).unwrap(), "#!/bin/sh\necho 2026.11.30\n");
        assert!(!candidate.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_first_install_needs_the_minimum() {
        let scratch = ScratchDir::create().unwrap();
        let dir = scratch.path();
        let bin = dir.join("tool");
        let candidate = dir.join("new-tool");
        fake_tool(&candidate, "echo 2026.01.02");
        let err = adopt(dir, &candidate, &bin, false).await.unwrap_err();
        assert!(err.to_string().contains("older than 2026.11.23"), "{err}");
        assert!(!bin.exists());
        assert!(!candidate.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_download_without_a_version_is_not_installed() {
        let scratch = ScratchDir::create().unwrap();
        let dir = scratch.path();
        let bin = dir.join("tool");
        let candidate = dir.join("new-tool");
        fake_tool(&bin, "echo 2026.11.30");
        fake_tool(&candidate, "echo hello");
        assert!(adopt(dir, &candidate, &bin, true).await.is_err());
        assert_eq!(std::fs::read_to_string(&bin).unwrap(), "#!/bin/sh\necho 2026.11.30\n");
        assert!(!candidate.exists());
        assert!(!dir.join(STAMP_FILE).exists());

        std::fs::remove_file(&bin).unwrap();
        fake_tool(&candidate, "echo hello");
        assert!(adopt(dir, &candidate, &bin, false).await.is_err());
        assert!(!bin.exists());
        assert!(!candidate.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_unreadable_installed_tool_is_compared_with_the_minimum() {
        let scratch = ScratchDir::create().unwrap();
        let dir = scratch.path();
        let bin = dir.join("tool");
        let candidate = dir.join("new-tool");
        fake_tool(&bin, "echo hello");
        fake_tool(&candidate, "echo 2026.11.30");
        adopt(dir, &candidate, &bin, true).await.unwrap();
        assert_eq!(std::fs::read_to_string(bin).unwrap(), "#!/bin/sh\necho 2026.11.30\n");
    }

    #[test]
    fn accepts_http_and_https_urls() {
        for ok in [
            "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
            "  http://example.com/podcast/ep1.mp3  ",
            "https://vimeo.com/76979871#t=30s",
        ] {
            assert!(validate_url(ok).is_ok(), "{ok}");
        }
        assert_eq!(validate_url(" https://EXAMPLE.com ").unwrap().as_str(), "https://example.com/");
    }

    #[test]
    fn rejects_everything_else() {
        for bad in [
            "",
            "   ",
            "youtube.com/watch?v=1",
            "file:///etc/passwd",
            "ftp://example.com/a.mp3",
            "javascript:alert(1)",
            "-o /tmp/x",
            "--exec rm -rf ~ https://example.com",
            "https://example.com/a b",
            "https://example.com/\nsecond",
            "https://user:pass@example.com/",
            "https://",
            "http://",
        ] {
            assert!(validate_url(bad).is_err(), "{bad:?}");
        }
        let long = format!("https://example.com/{}", "a".repeat(MAX_URL_LEN));
        assert!(validate_url(&long).is_err());
    }

    #[test]
    fn the_url_goes_last_after_the_separator_and_never_as_an_option() {
        let url = validate_url("https://example.com/watch?v=1&list=--exec").unwrap();
        let args = build_args(&url, Path::new("/tmp/scratch"));
        let n = args.len();
        assert_eq!(args[n - 2], "--");
        assert_eq!(args[n - 1], "https://example.com/watch?v=1&list=--exec");
        assert_eq!(args.iter().filter(|a| *a == "https://example.com/watch?v=1&list=--exec").count(), 1);
    }

    #[test]
    fn the_arguments_ignore_the_user_config_and_write_only_to_the_scratch_folder() {
        let url = validate_url("https://example.com/").unwrap();
        let args: Vec<String> =
            build_args(&url, Path::new("/tmp/scratch")).iter().map(|a| a.to_string_lossy().into_owned()).collect();
        for flag in ["--ignore-config", "--no-exec", "--no-plugin-dirs", "--no-cache-dir", "--no-playlist"] {
            assert!(args.iter().any(|a| a == flag), "{flag}");
        }
        // Nothing that needs ffmpeg and no shell-like options.
        for forbidden in ["-x", "--extract-audio", "--audio-format", "--exec", "--merge-output-format", "--embed-thumbnail"] {
            assert!(!args.iter().any(|a| a == forbidden), "{forbidden}");
        }
        let at = |flag: &str| args.iter().position(|a| a == flag).unwrap();
        assert_eq!(args[at("-P") + 1], "/tmp/scratch");
        assert_eq!(args[at("-o") + 1], "audio.%(ext)s");
        // Stereo AAC-LC first: the 5.1 and HE-AAC streams cannot be decoded.
        assert!(args[at("-f") + 1].starts_with("ba[acodec=mp4a.40.2][audio_channels<=?2]/"));
        assert!(!args[at("-f") + 1].contains(' '));
    }

    #[test]
    fn the_format_never_merges_streams_and_ends_with_a_plain_mp4() {
        // Merging (`+`) would need ffmpeg. The last resort is an mp4 file over HTTP,
        // never HLS: its MPEG-TS segments cannot be decoded (TED, found in a real test).
        assert!(!AUDIO_FORMAT.contains('+'));
        assert!(AUDIO_FORMAT.ends_with("/w[ext=mp4][protocol^=http]"));
    }

    const SUMS: &[u8] = include_bytes!("../tests/fixtures/ytdlp/SHA2-256SUMS");
    const SUMS_SIG: &[u8] = include_bytes!("../tests/fixtures/ytdlp/SHA2-256SUMS.sig");

    #[test]
    fn the_embedded_key_is_yt_dlps() {
        // `public.key` from yt-dlp's repository, whose fingerprint is
        // AC0C BBE6 848D 6A87 3464 AF4E 57CF 6593 3B5A 7581 (checked with gpg). Pinned
        // here so that a changed key file does not go unnoticed.
        let hash: String = Sha256::digest(SIGNING_KEY.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hash, "45d6b415928b5f3e228b461fa9e6d7eb56a824931c785ece00279a06c7a6d6e5");
    }

    #[test]
    fn a_release_signed_by_yt_dlp_is_accepted() {
        // Release 2026.11.23, as published.
        verify_checksums(SUMS, SUMS_SIG).unwrap();
        assert!(parse_checksum(&String::from_utf8_lossy(SUMS), "yt-dlp_macos").is_some());
    }

    #[test]
    fn altered_checksums_or_a_bad_signature_are_refused() {
        // One hash changed: what an attacker would need to point at another file.
        let mut altered = SUMS.to_vec();
        let pos = altered.iter().position(|b| b.is_ascii_hexdigit()).unwrap();
        altered[pos] = if altered[pos] == b'0' { b'1' } else { b'0' };
        assert!(verify_checksums(&altered, SUMS_SIG).is_err());
        // A broken or missing signature.
        let mut broken = SUMS_SIG.to_vec();
        let last = broken.len() - 1;
        broken[last] ^= 0xff;
        assert!(verify_checksums(SUMS, &broken).is_err());
        assert!(verify_checksums(SUMS, b"").is_err());
        assert!(verify_checksums(SUMS, b"<html>Not Found</html>").is_err());
    }

    #[test]
    fn finds_the_hash_in_the_release_checksums() {
        let sums = "\
e8665ed64d6b9172773e812f891fb707a0cb1ee8d9ef4fc1acb00cabee4c5256  yt-dlp
622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c  yt-dlp.exe
57654854886d0398a798895aadf5173e2749fbb5e249b9f3728022ab376e11fb  yt-dlp_macos
43fc87fc581f64b48c366ce20b9cacb9c2949cc1ac4b9eca56fe25ac52dbb63b  yt-dlp_macos.zip
";
        assert_eq!(
            parse_checksum(sums, "yt-dlp_macos").as_deref(),
            Some("57654854886d0398a798895aadf5173e2749fbb5e249b9f3728022ab376e11fb")
        );
        assert_eq!(
            parse_checksum(sums, "yt-dlp.exe").as_deref(),
            Some("622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c")
        );
        assert_eq!(parse_checksum(sums, "yt-dlp_linux"), None);
        assert_eq!(parse_checksum("not a checksum  yt-dlp_macos", "yt-dlp_macos"), None);
    }

    #[test]
    fn computes_and_compares_sha256() {
        // Known value: SHA-256 of "abc".
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(sha256_hex(b"abc"), abc);
        let path = std::env::temp_dir().join(format!("mn-ytdlp-sha-{}", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        assert_eq!(sha256_file(&path).unwrap(), abc);
        std::fs::write(&path, b"abd").unwrap();
        assert_ne!(sha256_file(&path).unwrap(), abc);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn reads_the_progress_lines() {
        assert_eq!(parse_progress("MN 50 100 NA"), Some(0.5));
        assert_eq!(parse_progress("MN 50 NA 200"), Some(0.25));
        assert_eq!(parse_progress("MN 300 100 NA"), Some(1.0));
        assert_eq!(parse_progress("MN 10 NA NA"), None);
        assert_eq!(parse_progress("[download] 50%"), None);
        assert_eq!(parse_progress(""), None);
    }

    #[test]
    fn takes_title_and_date_from_the_info() {
        let info = VideoInfo::parse(
            r#"{"title": "  Big Buck\u0000 Bunny\n 60fps ", "timestamp": 1415628355, "upload_date": "20141110", "other": 1}"#,
        )
        .unwrap();
        assert_eq!(info.clean_title().as_deref(), Some("Big Buck Bunny 60fps"));
        assert_eq!(info.published_at().unwrap().timestamp(), 1415628355);

        let only_day = VideoInfo::parse(r#"{"title": "x", "upload_date": "20141110"}"#).unwrap();
        assert_eq!(only_day.published_at().unwrap().format("%Y-%m-%d").to_string(), "2014-11-10");

        let nothing = VideoInfo::parse(r#"{"title": "   "}"#).unwrap();
        assert_eq!(nothing.clean_title(), None);
        assert!(nothing.published_at().is_none());
        let long = VideoInfo { title: Some("a".repeat(500)), ..Default::default() };
        assert_eq!(long.clean_title().unwrap().chars().count(), 200);
    }

    #[test]
    fn a_direct_link_leaves_the_title_to_the_notes() {
        // As yt-dlp describes a link straight to an mp3 (real test with archive.org).
        let info = VideoInfo::parse(
            r#"{"title": "narraciones_02_various_64kb", "extractor": "generic", "direct": true}"#,
        )
        .unwrap();
        assert_eq!(info.clean_title(), None);
    }

    #[test]
    fn the_error_is_the_last_error_line() {
        let stderr = "WARNING: something\nERROR: [youtube] abc: Video unavailable\n";
        assert_eq!(error_detail(stderr), "[youtube] abc: Video unavailable");
        assert_eq!(error_detail("just text\n"), "just text");
        assert_eq!(error_detail(""), "");
    }

    #[test]
    fn finds_the_audio_and_the_scratch_folder_cleans_up_after_itself() {
        let scratch = ScratchDir::create().unwrap();
        let dir = scratch.path().to_path_buf();
        std::fs::write(dir.join("audio.info.json"), b"{}").unwrap();
        std::fs::write(dir.join("audio.m4a.part"), b"partial").unwrap();
        assert_eq!(find_audio(&dir), None);
        std::fs::write(dir.join("audio.m4a"), b"data").unwrap();
        assert_eq!(find_audio(&dir), Some(dir.join("audio.m4a")));
        drop(scratch);
        assert!(!dir.exists());
    }
}
