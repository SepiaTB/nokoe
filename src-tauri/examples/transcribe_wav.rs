//! End-to-end test of the transcription pipeline without the UI:
//! WAV → resample to 16 kHz → Silero VAD + segmenter → Parakeet.
//!
//! Usage:
//!   cargo run --release --example transcribe_wav -- <file.wav> [--no-vad] [--drafts] [--notes claude-cli] [--vocabulary "Parakeet, Tauri"]
//!
//! With `--no-vad` (no VAD) it transcribes the whole file at once, without splitting it.
//!
//! With `--notes claude-cli` it also generates the notes with Claude Code (`claude -p`).
//! It looks for the models where the app downloads them:
//!   ~/Library/Application Support/com.meetingnotes.desktop/models

use std::path::PathBuf;
use std::time::Instant;

use chrono::Local;
use meeting_notes_lib::audio::resample::Resampler;
use meeting_notes_lib::audio::{wav, Channel, TARGET_SAMPLE_RATE};
use meeting_notes_lib::meetings::{MeetingMeta, Segment};
use meeting_notes_lib::notes::{prompts, providers};
use meeting_notes_lib::settings::{NotesProvider, Settings};
use meeting_notes_lib::transcription::segmenter::{SegmentEvent, Segmenter, SegmenterConfig};
use meeting_notes_lib::transcription::{ParakeetEngine, SpeechEngine};
use transcribe_rs::vad::SileroVad;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let wav_path = PathBuf::from(args.first().expect("missing WAV file"));
    let notes_provider = args
        .iter()
        .position(|a| a == "--notes")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let models = dirs_home().join("Library/Application Support/com.meetingnotes.desktop/models");

    let (audio, rate) = wav::read_mono(&wav_path)?;
    println!("Audio: {:.1} s at {rate} Hz", audio.len() as f32 / rate as f32);

    let mut resampler = Resampler::new(rate, TARGET_SAMPLE_RATE);
    let audio16 = resampler.process(&audio);

    let t = Instant::now();
    let mut engine = ParakeetEngine::load(&models.join("parakeet-tdt-0.6b-v3-int8"))?;
    println!("Model loaded in {} ms", t.elapsed().as_millis());

    // --no-vad: transcribe the whole file at once (to compare exact chunks).
    if args.iter().any(|a| a == "--no-vad") {
        let t = Instant::now();
        let text = engine.transcribe(&audio16)?;
        println!("[{:.1} s] ({} ms) {text}", audio16.len() as f32 / 16_000.0, t.elapsed().as_millis());
        return Ok(());
    }

    let vad = SileroVad::new(models.join("silero_vad_v4.onnx"), 0.5)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let mut segmenter = Segmenter::new(Box::new(vad), SegmenterConfig::default());

    // Simulate audio arriving in 100 ms blocks.
    let mut events = Vec::new();
    for chunk in audio16.chunks(1_600) {
        events.extend(segmenter.push(chunk));
    }
    events.extend(segmenter.flush());

    let mut drafts = 0;
    let with_drafts = args.iter().any(|a| a == "--drafts");
    let mut draft_ms: u128 = 0;
    let mut draft_audio_ms: u128 = 0;
    let mut total_audio_ms = 0;
    let mut segments: Vec<Segment> = Vec::new();
    let t = Instant::now();
    for event in events {
        match event {
            SegmentEvent::Draft { samples, .. } => {
                drafts += 1;
                // --drafts (drafts): also transcribe the drafts, as in live mode, to
                // measure the real engine load.
                if with_drafts {
                    let t_draft = Instant::now();
                    engine.transcribe(&samples)?;
                    draft_ms += t_draft.elapsed().as_millis();
                    draft_audio_ms += samples.len() as u128 / 16;
                }
            }
            SegmentEvent::Final {
                seq,
                start_ms,
                end_ms,
                samples,
            } => {
                let t_seg = Instant::now();
                let text = engine.transcribe(&samples)?;
                total_audio_ms += end_ms - start_ms;
                println!(
                    "#{seq} [{:>6.1}s – {:>6.1}s] ({} ms) {text}",
                    start_ms as f32 / 1000.0,
                    end_ms as f32 / 1000.0,
                    t_seg.elapsed().as_millis()
                );
                // Alternate speakers to simulate a conversation.
                let channel = if seq % 2 == 0 { Channel::Mic } else { Channel::System };
                segments.push(Segment {
                    id: format!("{}-{seq}", channel.as_str()),
                    channel,
                    start_ms,
                    end_ms,
                    text,
                    echo: false,
                    speaker: None,
                });
            }
        }
    }
    let elapsed = t.elapsed().as_millis().max(1);
    let max_ms = SegmenterConfig::default().max_segment_ms;
    let forced = segments.iter().filter(|s| s.end_ms - s.start_ms + 500 >= max_ms).count();
    let mean_s = segments.iter().map(|s| (s.end_ms - s.start_ms) as f32).sum::<f32>()
        / segments.len().max(1) as f32
        / 1000.0;
    if with_drafts {
        let audio_s = audio16.len() as f64 / 16_000.0;
        // `elapsed` already includes the drafts' time (they are transcribed in the same loop).
        let busy_s = elapsed as f64 / 1000.0;
        println!(
            "Drafts: {:.0} s of audio transcribed in {:.1} s. Engine busy {busy_s:.1} s out of {audio_s:.0} s of recording ({:.0} %)",
            draft_audio_ms as f64 / 1000.0,
            draft_ms as f64 / 1000.0,
            100.0 * busy_s / audio_s
        );
    }
    println!(
        "{} phrases; {forced} reach the {} s maximum; mean duration {mean_s:.1} s",
        segments.len(),
        max_ms / 1000
    );
    println!(
        "{drafts} drafts generated; {total_audio_ms} ms of speech transcribed in {elapsed} ms ({:.0}× real time)",
        total_audio_ms as f32 / elapsed as f32
    );

    if let Some(provider) = notes_provider {
        let settings = Settings {
            notes_enabled: true,
            notes_provider: match provider.as_str() {
                "claude-cli" => NotesProvider::ClaudeCli,
                "anthropic" => NotesProvider::Anthropic,
                "local" => NotesProvider::Local,
                "openai-compatible" => NotesProvider::OpenaiCompatible,
                other => anyhow::bail!("Unknown provider: {other}"),
            },
            ..Default::default()
        };
        let meta = MeetingMeta {
            kind: Default::default(),
            source_meeting_id: None,
            id: "prueba".into(),
            title: "Reunión del 03/12/2026 17:30".into(),
            started_at: Local::now(),
            ended_at: None,
            duration_ms: audio.len() as u64 * 1000 / rate as u64,
            participants: Vec::new(),
            speaker_names: Default::default(),
            speaker_suggestions: Default::default(),
            template_used: None,
            exported_file: None,
            source_url: None,
            template: None,
        };
        let vocabulary = args
            .iter()
            .position(|a| a == "--vocabulary")
            .and_then(|i| args.get(i + 1))
            .cloned()
            .unwrap_or_default();
        // In the system language, like the app with its default settings.
        let language = meeting_notes_lib::i18n::system_language();
        let (system, user) = prompts::final_notes(&meta, &segments, "", &vocabulary, "", "reunion", &[], language);
        let t = Instant::now();
        let notes = tokio::runtime::Runtime::new()?
            .block_on(providers::complete(&settings, &system, &user))?;
        println!("\n--- Notes ({} ms) ---\n{notes}", t.elapsed().as_millis());
        println!("--- Extracted title: {:?}", prompts::extract_title(&notes));
    }
    Ok(())
}

fn dirs_home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}
