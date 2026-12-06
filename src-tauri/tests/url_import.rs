//! Import from a URL with the real yt-dlp (D52, D58): downloads the tool from GitHub into a
//! temporary folder, checks it against the release checksums, downloads the audio of a
//! freely licensed video (Big Buck Bunny, Blender Foundation, CC BY) and decodes it.
//!
//! It does not run with a plain `cargo test` because it needs the network and downloads
//! about 70 MB. To run it:
//!
//! ```sh
//! cargo test --test url_import -- --ignored --nocapture
//! ```

use nokoe_lib::audio::import::decode_16k;
use nokoe_lib::ytdlp;

#[test]
#[ignore = "needs the network and downloads about 70 MB"]
fn downloads_the_tool_and_the_audio_of_a_real_video() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let models = std::env::temp_dir().join(format!("mn-url-import-{}", std::process::id()));

    let tool = runtime.block_on(ytdlp::ensure_tool(&models, |_| {})).expect("yt-dlp could not be fetched");
    assert!(tool.is_file());
    let version = runtime.block_on(ytdlp::read_version(&tool)).expect("yt-dlp reports its version");
    assert!(version >= ytdlp::min_version());
    // A second call finds it up to date, without downloading it again.
    let modified = std::fs::metadata(&tool).unwrap().modified().unwrap();
    runtime.block_on(ytdlp::ensure_tool(&models, |_| {})).unwrap();
    assert_eq!(std::fs::metadata(&tool).unwrap().modified().unwrap(), modified);

    let url = ytdlp::validate_url("https://www.youtube.com/watch?v=aqz-KE-bpKQ").unwrap();
    let scratch = ytdlp::ScratchDir::create().unwrap();
    let mut last = 0.0;
    let (audio, info) = runtime
        .block_on(ytdlp::download_audio(&tool, &url, scratch.path(), |p| last = p))
        .expect("the audio could not be downloaded");
    println!("{} · {:?} · progress {last}", audio.display(), info);
    assert!(last > 0.99);
    assert!(info.clean_title().unwrap().contains("Big Buck Bunny"));
    assert!(info.published_at().is_some());

    let samples = decode_16k(&audio).expect("symphonia could not decode what yt-dlp downloaded");
    assert!(samples.len() > 16_000 * 60, "{} samples", samples.len());

    let dir = scratch.path().to_path_buf();
    drop(scratch);
    assert!(!dir.exists());
    std::fs::remove_dir_all(models).ok();
}
