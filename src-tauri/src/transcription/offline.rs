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
    fn silence_gives_no_segments() {
        let (engine, _thread) = worker::spawn(Box::new(FakeEngine));
        let vad = Box::new(EnergyVad::new(FRAME_SAMPLES, 0.05));
        let segments = transcribe(&engine, vad, &vec![0.0; 48_000], Channel::System, |_| {}).unwrap();
        assert!(segments.is_empty());
        engine.shutdown();
    }
}
