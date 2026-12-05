//! Echo cancellation (WebRTC AEC3, `sonora` crate) on the WAV files of a meeting:
//! uses `system.wav` as the reference for what was playing through the speakers and
//! writes the mic without echo. Useful to measure cancellation on real recordings.
//!
//! ```sh
//! cargo run --release --example aec_wav -- <meeting folder> [output.wav]
//! ```
//!
//! By default it writes `mic-aec.wav` in the same folder.

use std::path::PathBuf;

use meeting_notes_lib::audio::wav::{self, WavRecorder};
use sonora::config::EchoCanceller;
use sonora::{AudioProcessing, Config, StreamConfig};

const RATE: u32 = 16_000;
const FRAME: usize = (RATE / 100) as usize; // 10 ms

fn db(x: &[f32]) -> f32 {
    if x.is_empty() {
        return -99.0;
    }
    let p = x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32;
    10.0 * (p + 1e-12).log10()
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = PathBuf::from(args.first().expect("missing meeting folder"));
    let out = args.get(1).map(PathBuf::from).unwrap_or_else(|| dir.join("mic-aec.wav"));

    let (mic, r1) = wav::read_mono(&dir.join("mic.wav"))?;
    let (sys, r2) = wav::read_mono(&dir.join("system.wav"))?;
    anyhow::ensure!(r1 == RATE && r2 == RATE, "expected 16 kHz WAV files");

    let stream = StreamConfig::new(RATE, 1);
    let mut apm = AudioProcessing::builder()
        .config(Config {
            echo_canceller: Some(EchoCanceller::default()),
            ..Default::default()
        })
        .capture_config(stream)
        .render_config(stream)
        .build();

    let frames = mic.len().min(sys.len()) / FRAME;
    let mut clean = vec![0.0f32; frames * FRAME];
    let mut render_out = vec![0.0f32; FRAME];
    let t = std::time::Instant::now();
    for i in 0..frames {
        let range = i * FRAME..(i + 1) * FRAME;
        apm.process_render_f32(&[&sys[range.clone()]], &mut [&mut render_out])
            .map_err(|e| anyhow::anyhow!("{e:?}"))?;
        apm.process_capture_f32(&[&mic[range.clone()]], &mut [&mut clean[range]])
            .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    }
    let elapsed = t.elapsed();

    let mut writer = WavRecorder::create(&out, RATE)?;
    writer.write(&clean)?;
    writer.finalize()?;

    let stats = apm.statistics();
    println!(
        "{:.0} s processed in {} ms · estimated delay {:?} ms · ERLE {:?} dB",
        frames as f32 / 100.0,
        elapsed.as_millis(),
        stats.delay_median_ms,
        stats.echo_return_loss_enhancement.map(|v| v.round()),
    );
    println!(" sec  system     mic  no_echo");
    let secs = frames / 100;
    let step = (secs / 40).max(1);
    for s in (0..secs).step_by(step) {
        let r = s * RATE as usize..(s + 1) * RATE as usize;
        println!(
            "{s:4}  {:6.1}  {:6.1}  {:6.1}",
            db(&sys[r.clone()]),
            db(&mic[r.clone()]),
            db(&clean[r])
        );
    }
    println!("Wrote {}", out.display());
    Ok(())
}
