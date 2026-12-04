//! Prueba de extremo a extremo del pipeline de transcripción sin la interfaz:
//! WAV → remuestreo a 16 kHz → VAD Silero + segmentador → Parakeet.
//!
//! Uso:
//!   cargo run --release --example transcribe_wav -- <fichero.wav> [carpeta-de-modelos]
//!
//! Por defecto busca los modelos donde los descarga la app:
//!   ~/Library/Application Support/com.meetingnotes.desktop/models

use std::path::PathBuf;
use std::time::Instant;

use meeting_notes_lib::audio::resample::Resampler;
use meeting_notes_lib::audio::{wav, TARGET_SAMPLE_RATE};
use meeting_notes_lib::transcription::segmenter::{SegmentEvent, Segmenter, SegmenterConfig};
use meeting_notes_lib::transcription::{ParakeetEngine, SpeechEngine};
use transcribe_rs::vad::SileroVad;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let wav_path = PathBuf::from(args.next().expect("falta el fichero WAV"));
    let models = args.next().map(PathBuf::from).unwrap_or_else(|| {
        dirs_home()
            .join("Library/Application Support/com.meetingnotes.desktop/models")
    });

    let (audio, rate) = wav::read_mono(&wav_path)?;
    println!("Audio: {:.1} s a {rate} Hz", audio.len() as f32 / rate as f32);

    let mut resampler = Resampler::new(rate, TARGET_SAMPLE_RATE);
    let audio16 = resampler.process(&audio);

    let t = Instant::now();
    let mut engine = ParakeetEngine::load(&models.join("parakeet-tdt-0.6b-v3-int8"))?;
    println!("Modelo cargado en {} ms", t.elapsed().as_millis());

    let vad = SileroVad::new(models.join("silero_vad_v4.onnx"), 0.5)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let mut segmenter = Segmenter::new(Box::new(vad), SegmenterConfig::default());

    // Simula la llegada de audio en bloques de 100 ms.
    let mut events = Vec::new();
    for chunk in audio16.chunks(1_600) {
        events.extend(segmenter.push(chunk));
    }
    events.extend(segmenter.flush());

    let mut drafts = 0;
    let mut total_audio_ms = 0;
    let t = Instant::now();
    for event in events {
        match event {
            SegmentEvent::Draft { .. } => drafts += 1,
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
            }
        }
    }
    let elapsed = t.elapsed().as_millis().max(1);
    println!(
        "{drafts} borradores generados; {total_audio_ms} ms de voz transcritos en {elapsed} ms ({:.0}× tiempo real)",
        total_audio_ms as f32 / elapsed as f32
    );
    Ok(())
}

fn dirs_home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}
