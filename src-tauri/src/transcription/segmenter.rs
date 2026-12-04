//! Segmentación por frases con VAD («nivel 2,5», decisión D5).
//!
//! Recibe audio a 16 kHz en bloques de cualquier tamaño, lo trocea en tramas de 30 ms
//! y usa un VAD suavizado (arranque, cola y prellenado) para detectar frases:
//!
//! - Mientras dura una frase emite `Draft` cada `draft_interval_ms` con el audio
//!   acumulado, para mostrar un borrador en vivo.
//! - Cuando el VAD detecta el final (o la frase supera `max_segment_ms`) emite `Final`.
//!
//! El VAD real es Silero (`transcribe_rs::vad::SileroVad`); en los tests se usa uno
//! de energía para que sean deterministas.

use transcribe_rs::vad::{SmoothedVad, Vad};

use crate::audio::TARGET_SAMPLE_RATE;

/// Tamaño de trama de Silero: 30 ms a 16 kHz.
pub const FRAME_SAMPLES: usize = 480;

#[derive(Debug, Clone)]
pub struct SegmenterConfig {
    /// Tramas de voz seguidas necesarias para empezar una frase.
    pub onset_frames: usize,
    /// Tramas de silencio que se esperan antes de cerrar la frase.
    pub hangover_frames: usize,
    /// Tramas previas al arranque que se añaden al principio de la frase.
    pub prefill_frames: usize,
    /// Las frases más cortas se descartan (ruidos, golpes).
    pub min_segment_ms: u64,
    /// Si alguien habla sin pausa, se corta aquí y se sigue en otra frase.
    pub max_segment_ms: u64,
    /// Cada cuánto se emite un borrador de la frase en curso.
    pub draft_interval_ms: u64,
    /// No se emiten borradores de frases más cortas que esto.
    pub min_draft_ms: u64,
}

impl Default for SegmenterConfig {
    fn default() -> Self {
        Self {
            onset_frames: 3,     // 90 ms
            hangover_frames: 20, // 600 ms
            prefill_frames: 10,  // 300 ms
            min_segment_ms: 400,
            max_segment_ms: 20_000,
            draft_interval_ms: 700,
            min_draft_ms: 900,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SegmentEvent {
    Draft {
        seq: u64,
        start_ms: u64,
        end_ms: u64,
        samples: Vec<f32>,
    },
    Final {
        seq: u64,
        start_ms: u64,
        end_ms: u64,
        samples: Vec<f32>,
    },
}

struct Current {
    seq: u64,
    start_sample: u64,
    samples: Vec<f32>,
    last_draft_len: usize,
}

pub struct Segmenter {
    vad: SmoothedVad,
    cfg: SegmenterConfig,
    pending: Vec<f32>,
    processed_samples: u64,
    current: Option<Current>,
    next_seq: u64,
}

fn samples_to_ms(samples: u64) -> u64 {
    samples * 1000 / TARGET_SAMPLE_RATE as u64
}

fn ms_to_samples(ms: u64) -> usize {
    (ms * TARGET_SAMPLE_RATE as u64 / 1000) as usize
}

impl Segmenter {
    pub fn new(inner: Box<dyn Vad>, cfg: SegmenterConfig) -> Self {
        let vad = SmoothedVad::new(inner, cfg.prefill_frames, cfg.hangover_frames, cfg.onset_frames);
        Self {
            vad,
            cfg,
            pending: Vec::new(),
            processed_samples: 0,
            current: None,
            next_seq: 0,
        }
    }

    /// Duración de audio procesado hasta ahora, en milisegundos.
    pub fn elapsed_ms(&self) -> u64 {
        samples_to_ms(self.processed_samples)
    }

    /// Añade audio a 16 kHz y devuelve los eventos que se hayan producido.
    pub fn push(&mut self, samples: &[f32]) -> Vec<SegmentEvent> {
        self.pending.extend_from_slice(samples);
        let mut events = Vec::new();
        let mut offset = 0;
        while self.pending.len() - offset >= FRAME_SAMPLES {
            let frame = self.pending[offset..offset + FRAME_SAMPLES].to_vec();
            offset += FRAME_SAMPLES;
            self.process_frame(frame, &mut events);
        }
        self.pending.drain(..offset);
        events
    }

    /// Cierra la frase en curso (fin de la grabación).
    pub fn flush(&mut self) -> Vec<SegmentEvent> {
        let mut events = Vec::new();
        if let Some(mut cur) = self.current.take() {
            cur.samples.extend_from_slice(&self.pending);
            self.processed_samples += self.pending.len() as u64;
            self.pending.clear();
            self.finish(cur, &mut events);
        }
        events
    }

    fn process_frame(&mut self, frame: Vec<f32>, events: &mut Vec<SegmentEvent>) {
        let frame_start = self.processed_samples;
        self.processed_samples += FRAME_SAMPLES as u64;

        let speech = match self.vad.is_speech(&frame) {
            Ok(v) => v,
            Err(e) => {
                log::warn!("Error del VAD: {e}");
                false
            }
        };

        match self.current.as_mut() {
            None => {
                if speech {
                    let prefill = self.vad.drain_prefill();
                    let start_sample = frame_start.saturating_sub(prefill.len() as u64);
                    let mut samples = prefill;
                    samples.extend_from_slice(&frame);
                    self.current = Some(Current {
                        seq: self.next_seq,
                        start_sample,
                        samples,
                        last_draft_len: 0,
                    });
                    self.next_seq += 1;
                }
            }
            Some(cur) => {
                cur.samples.extend_from_slice(&frame);
                let len_ms = samples_to_ms(cur.samples.len() as u64);

                if !speech {
                    let cur = self.current.take().expect("frase en curso");
                    self.finish(cur, events);
                } else if len_ms >= self.cfg.max_segment_ms {
                    // Frase demasiado larga: se cierra y se sigue en otra sin prellenado.
                    let cur = self.current.take().expect("frase en curso");
                    self.finish(cur, events);
                    self.current = Some(Current {
                        seq: self.next_seq,
                        start_sample: self.processed_samples,
                        samples: Vec::new(),
                        last_draft_len: 0,
                    });
                    self.next_seq += 1;
                } else if len_ms >= self.cfg.min_draft_ms
                    && cur.samples.len() - cur.last_draft_len
                        >= ms_to_samples(self.cfg.draft_interval_ms)
                {
                    cur.last_draft_len = cur.samples.len();
                    let end_sample = cur.start_sample + cur.samples.len() as u64;
                    events.push(SegmentEvent::Draft {
                        seq: cur.seq,
                        start_ms: samples_to_ms(cur.start_sample),
                        end_ms: samples_to_ms(end_sample),
                        samples: cur.samples.clone(),
                    });
                }
            }
        }
    }

    fn finish(&mut self, cur: Current, events: &mut Vec<SegmentEvent>) {
        // Recorta la cola de silencio que añadió el hangover, dejando un pequeño margen.
        let mut samples = cur.samples;
        let trailing = self.cfg.hangover_frames.saturating_sub(5) * FRAME_SAMPLES;
        if samples.len() > trailing + FRAME_SAMPLES {
            samples.truncate(samples.len() - trailing);
        }
        let len_ms = samples_to_ms(samples.len() as u64);
        if len_ms < self.cfg.min_segment_ms {
            return;
        }
        let start_ms = samples_to_ms(cur.start_sample);
        events.push(SegmentEvent::Final {
            seq: cur.seq,
            start_ms,
            end_ms: start_ms + len_ms,
            samples,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use transcribe_rs::vad::EnergyVad;

    fn segmenter(cfg: SegmenterConfig) -> Segmenter {
        Segmenter::new(Box::new(EnergyVad::new(FRAME_SAMPLES, 0.05)), cfg)
    }

    fn tone(ms: u64) -> Vec<f32> {
        (0..ms_to_samples(ms))
            .map(|i| 0.5 * (i as f32 * 0.2).sin())
            .collect()
    }

    fn silence(ms: u64) -> Vec<f32> {
        vec![0.0; ms_to_samples(ms)]
    }

    fn finals(events: &[SegmentEvent]) -> Vec<(u64, u64, u64)> {
        events
            .iter()
            .filter_map(|e| match e {
                SegmentEvent::Final {
                    seq,
                    start_ms,
                    end_ms,
                    ..
                } => Some((*seq, *start_ms, *end_ms)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn detects_one_phrase() {
        let mut s = segmenter(SegmenterConfig::default());
        let mut events = s.push(&silence(1_000));
        events.extend(s.push(&tone(2_000)));
        events.extend(s.push(&silence(1_500)));
        let f = finals(&events);
        assert_eq!(f.len(), 1, "{f:?}");
        let (_, start, end) = f[0];
        // Empieza poco antes del tono (prellenado) y termina poco después.
        assert!((600..=1_000).contains(&start), "start {start}");
        assert!((2_900..=3_400).contains(&end), "end {end}");
    }

    #[test]
    fn two_phrases_get_increasing_seq() {
        let mut s = segmenter(SegmenterConfig::default());
        let mut events = Vec::new();
        for _ in 0..2 {
            events.extend(s.push(&tone(1_000)));
            events.extend(s.push(&silence(1_500)));
        }
        let f = finals(&events);
        assert_eq!(f.iter().map(|x| x.0).collect::<Vec<_>>(), vec![0, 1]);
    }

    #[test]
    fn short_noise_is_ignored() {
        let mut s = segmenter(SegmenterConfig::default());
        let mut events = s.push(&tone(120));
        events.extend(s.push(&silence(1_500)));
        assert!(finals(&events).is_empty());
    }

    #[test]
    fn long_speech_is_split() {
        let cfg = SegmenterConfig {
            max_segment_ms: 3_000,
            ..Default::default()
        };
        let mut s = segmenter(cfg);
        let mut events = s.push(&tone(7_000));
        events.extend(s.push(&silence(1_500)));
        let f = finals(&events);
        assert!(f.len() >= 3, "{f:?}");
        // Sin huecos grandes entre trozos consecutivos.
        for pair in f.windows(2) {
            assert!(pair[1].1 <= pair[0].2 + 600, "{pair:?}");
        }
    }

    #[test]
    fn drafts_are_emitted_while_speaking() {
        let mut s = segmenter(SegmenterConfig::default());
        let events = s.push(&tone(3_000));
        let drafts = events
            .iter()
            .filter(|e| matches!(e, SegmentEvent::Draft { .. }))
            .count();
        assert!(drafts >= 2, "{drafts}");
    }

    #[test]
    fn flush_closes_open_phrase() {
        let mut s = segmenter(SegmenterConfig::default());
        let mut events = s.push(&tone(1_500));
        assert!(finals(&events).is_empty());
        events.extend(s.flush());
        assert_eq!(finals(&events).len(), 1);
    }

    #[test]
    fn odd_block_sizes_work() {
        let mut s = segmenter(SegmenterConfig::default());
        let audio: Vec<f32> = [silence(500), tone(1_500), silence(1_500)].concat();
        let events: Vec<_> = audio.chunks(333).flat_map(|c| s.push(c)).collect();
        assert_eq!(finals(&events).len(), 1);
    }
}
