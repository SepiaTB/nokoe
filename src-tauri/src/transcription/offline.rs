//! Transcripción de un audio ya grabado, sin la captura en vivo: «Importar audio»
//! (D39) y, más adelante, «Volver a transcribir» (D40). Corta las frases igual que en
//! vivo (VAD y segmentador), pero solo pide al motor las frases finales.

use std::path::Path;
use std::time::Duration;

use anyhow::{anyhow, Result};
use transcribe_rs::vad::{SileroVad, Vad};

use super::phantom::phantom_ids;
use super::segmenter::{SegmentEvent, Segmenter, SegmenterConfig};
use super::worker::{EngineHandle, Job, JobKind};
use crate::audio::{Channel, TARGET_SAMPLE_RATE};
use crate::meetings::Segment;

/// Lo máximo que se espera al motor por una frase.
const REPLY_TIMEOUT: Duration = Duration::from_secs(120);

/// Detector de voz Silero, el mismo que en las grabaciones.
pub fn silero_vad(models_dir: &Path) -> Result<Box<dyn Vad>> {
    let vad = SileroVad::new(crate::models::silero_path(models_dir), crate::session::VAD_THRESHOLD)
        .map_err(|e| anyhow!("No se pudo cargar el detector de voz: {e}"))?;
    Ok(Box::new(vad))
}

/// Vuelve a transcribir una reunión guardada (D40) a partir de sus WAV: el sistema
/// como «Otros» y el micro como «Yo», quitándole antes el eco con el audio del sistema
/// (en `mic.wav` se guarda sin procesar, D25). Marca como eco las frases del micro que
/// repiten lo que dijo el sistema. `progress` va de 0 a 1 para toda la reunión.
pub fn transcribe_meeting(
    engine: &EngineHandle,
    models_dir: &Path,
    dir: &Path,
    mut progress: impl FnMut(f32),
) -> Result<Vec<Segment>> {
    let read = |name: &str| -> Result<Option<Vec<f32>>> {
        let path = dir.join(name);
        if !path.exists() {
            return Ok(None);
        }
        let (audio, rate) = crate::audio::wav::read_mono(&path)?;
        Ok(Some(if rate == TARGET_SAMPLE_RATE {
            audio
        } else {
            crate::audio::resample::Resampler::new(rate, TARGET_SAMPLE_RATE).process(&audio)
        }))
    };
    let system = read("system.wav")?;
    let mic = read("mic.wav")?;
    let mic = match (mic, &system) {
        (Some(mut mic), Some(system)) => {
            let frame = crate::audio::aec::FRAME;
            let len = mic.len().max(system.len()).div_ceil(frame) * frame;
            let mut reference = system.clone();
            mic.resize(len, 0.0);
            reference.resize(len, 0.0);
            Some(crate::audio::aec::EchoCanceller::new().process(&mic, &reference))
        }
        (mic, _) => mic,
    };
    let total = system.as_ref().map_or(0, Vec::len) + mic.as_ref().map_or(0, Vec::len);
    if total == 0 {
        return Err(anyhow!("La reunión ya no tiene audio: no se puede volver a transcribir"));
    }

    let mut segments = Vec::new();
    let mut done = 0.0;
    if let Some(system) = &system {
        let weight = system.len() as f32 / total as f32;
        let base = done;
        segments = transcribe(engine, silero_vad(models_dir)?, system, Channel::System, |p| {
            progress(base + p * weight)
        })?;
        done += weight;
    }
    if let Some(mic) = &mic {
        let weight = mic.len() as f32 / total as f32;
        let base = done;
        let mut mine = transcribe(engine, silero_vad(models_dir)?, mic, Channel::Mic, |p| progress(base + p * weight))?;
        for s in &mut mine {
            s.echo = super::echo::is_echo(s, segments.iter().filter(|o| o.channel == Channel::System));
        }
        segments.extend(mine);
    }
    segments.sort_by_key(|s| s.start_ms);
    progress(1.0);
    Ok(segments)
}

/// Transcribe `samples` (mono, 16 kHz) como frases de un canal. `progress` recibe la
/// fracción del audio ya transcrita, de 0 a 1.
pub fn transcribe(
    engine: &EngineHandle,
    vad: Box<dyn Vad>,
    samples: &[f32],
    channel: Channel,
    mut progress: impl FnMut(f32),
) -> Result<Vec<Segment>> {
    let total_ms = (samples.len() as u64 * 1_000 / TARGET_SAMPLE_RATE as u64).max(1);
    let mut segmenter = Segmenter::new(vad, SegmenterConfig::default());
    let (reply, replies) = crossbeam_channel::unbounded();
    let mut pending = 0usize;
    // Las frases se mandan al motor según salen del segmentador, para que trabaje a
    // la vez que el VAD recorre el resto del audio.
    let mut submit = |events: Vec<SegmentEvent>| {
        for event in events {
            if let SegmentEvent::Final { seq, start_ms, end_ms, samples } = event {
                engine.submit(Job {
                    channel,
                    seq,
                    kind: JobKind::Final,
                    start_ms,
                    end_ms,
                    samples,
                    reply: reply.clone(),
                });
                pending += 1;
            }
        }
    };
    for chunk in samples.chunks(1_600) {
        submit(segmenter.push(chunk));
    }
    submit(segmenter.flush());

    let mut segments = Vec::new();
    for _ in 0..pending {
        let done = replies
            .recv_timeout(REPLY_TIMEOUT)
            .map_err(|_| anyhow!("El motor de transcripción no responde"))?;
        progress((done.end_ms as f32 / total_ms as f32).min(1.0));
        if let Some(error) = done.error {
            log::warn!("Frase {} sin transcribir: {error}", done.seq);
            continue;
        }
        let text = done.text.trim();
        if !text.is_empty() {
            segments.push(Segment {
                id: format!("{}-{}", channel.as_str(), done.seq),
                channel,
                start_ms: done.start_ms,
                end_ms: done.end_ms,
                text: text.to_string(),
                echo: false,
                speaker: None,
            });
        }
    }
    segments.sort_by_key(|s| s.start_ms);
    let phantoms = phantom_ids(&segments);
    if !phantoms.is_empty() {
        log::info!("Frases fantasma descartadas: {}", phantoms.len());
        segments.retain(|s| !phantoms.contains(&s.id));
    }
    progress(1.0);
    Ok(segments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcription::segmenter::FRAME_SAMPLES;
    use crate::transcription::worker;
    use crate::transcription::SpeechEngine;
    use transcribe_rs::vad::EnergyVad;

    struct FakeEngine;

    impl SpeechEngine for FakeEngine {
        fn name(&self) -> &'static str {
            "fake"
        }
        fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
            Ok(format!("frase de {} s", samples.len() / 16_000))
        }
    }

    fn tone(ms: usize) -> Vec<f32> {
        (0..ms * 16)
            .map(|i| 0.5 * (2.0 * std::f32::consts::PI * 300.0 * i as f32 / 16_000.0).sin())
            .collect()
    }

    #[test]
    fn two_phrases_become_two_segments_in_order() {
        let (engine, _thread) = worker::spawn(Box::new(FakeEngine));
        let mut audio = vec![0.0; 16_000];
        audio.extend(tone(2_000));
        audio.extend(vec![0.0; 24_000]);
        audio.extend(tone(3_000));
        audio.extend(vec![0.0; 16_000]);
        let mut seen = Vec::new();

        let vad = Box::new(EnergyVad::new(FRAME_SAMPLES, 0.05));
        let segments = transcribe(&engine, vad, &audio, Channel::System, |p| seen.push(p)).unwrap();

        assert_eq!(segments.len(), 2, "{segments:?}");
        assert!(segments[0].start_ms < segments[1].start_ms);
        assert!(segments.iter().all(|s| s.channel == Channel::System && s.id.starts_with("system-")));
        assert!(segments[1].text.starts_with("frase de 3"), "{}", segments[1].text);
        assert_eq!(seen.last(), Some(&1.0));
        assert!(seen.windows(2).all(|w| w[0] <= w[1]), "{seen:?}");
        engine.shutdown();
    }

    #[test]
    fn a_saved_meeting_is_transcribed_from_both_wavs() {
        let dir = std::env::temp_dir().join(format!("mn-retrans-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, audio: &[f32]| {
            let mut w = crate::audio::wav::WavRecorder::create(&dir.join(name), TARGET_SAMPLE_RATE).unwrap();
            w.write(audio).unwrap();
            w.finalize().unwrap();
        };
        let mut system = vec![0.0; 16_000];
        system.extend(tone(2_000));
        system.extend(vec![0.0; 48_000]);
        let mut mic = vec![0.0; 64_000];
        mic.extend(tone(2_000));
        mic.extend(vec![0.0; 16_000]);
        write("system.wav", &system);
        write("mic.wav", &mic);
        // Sin modelos de verdad: el VAD Silero falla y se comprueba solo la lectura.
        let (engine, _thread) = worker::spawn(Box::new(FakeEngine));
        let err = transcribe_meeting(&engine, &dir.join("no-hay-modelos"), &dir, |_| {}).unwrap_err();
        assert!(err.to_string().contains("detector de voz"), "{err}");
        // Una reunión sin audio lo dice claramente.
        let empty = dir.join("vacia");
        std::fs::create_dir_all(&empty).unwrap();
        let err = transcribe_meeting(&engine, &dir, &empty, |_| {}).unwrap_err();
        assert!(err.to_string().contains("ya no tiene audio"), "{err}");
        engine.shutdown();
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn silence_gives_no_segments() {
        let (engine, _thread) = worker::spawn(Box::new(FakeEngine));
        let vad = Box::new(EnergyVad::new(FRAME_SAMPLES, 0.05));
        let segments = transcribe(&engine, vad, &vec![0.0; 48_000], Channel::System, |_| {}).unwrap();
        assert!(segments.is_empty());
        engine.shutdown();
    }
}
