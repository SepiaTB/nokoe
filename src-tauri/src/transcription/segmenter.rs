//! Phrase segmentation with VAD ("level 2.5", decision D5).
//!
//! Takes 16 kHz audio in blocks of any size, splits it into 30 ms frames and uses a
//! smoothed VAD (onset, hangover and prefill) to detect phrases:
//!
//! - While a phrase lasts, it emits `Draft` every `draft_interval_ms` with the audio
//!   so far, to show a live draft.
//! - When the VAD detects the end, it emits `Final`.
//!
//! Smart cutting (D26), for conversations with few long pauses:
//!
//! - From `long_segment_ms` on, a short pause (`short_pause_frames`) marks a possible
//!   cut. The phrase is only cut there if speech then goes on for at least
//!   `min_tail_ms`: that way there are no very short trailing pieces, which Parakeet
//!   transcribes badly without context. If the phrase ends sooner, it stays whole.
//! - If it reaches `max_segment_ms`, it is cut at the last marked pause or, if there
//!   is none, at the quietest frame of the last `cut_search_ms`. What comes after
//!   starts the next phrase: no word is split and no audio is lost.
//!
//! The real VAD is Silero (`transcribe_rs::vad::SileroVad`); tests use an energy VAD
//! so they are deterministic.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use transcribe_rs::vad::{SmoothedVad, Vad};
use transcribe_rs::TranscribeError;

use crate::audio::TARGET_SAMPLE_RATE;

/// Silero frame size: 30 ms at 16 kHz.
pub const FRAME_SAMPLES: usize = 480;

#[derive(Debug, Clone)]
pub struct SegmenterConfig {
    /// Consecutive voiced frames needed to start a phrase.
    pub onset_frames: usize,
    /// Silent frames to wait for before closing the phrase.
    pub hangover_frames: usize,
    /// Frames before the onset that are added to the start of the phrase.
    pub prefill_frames: usize,
    /// Shorter phrases are dropped (noises, knocks).
    pub min_segment_ms: u64,
    /// From this duration on, a short pause marks a possible cut.
    pub long_segment_ms: u64,
    /// Silent frames that count as a short pause.
    pub short_pause_frames: usize,
    /// Speech needed after a short pause to cut there.
    pub min_tail_ms: u64,
    /// If someone speaks without pausing, the phrase is cut here and continues as a new
    /// one.
    pub max_segment_ms: u64,
    /// When the maximum is reached, the cut is placed at the quietest frame within this
    /// last stretch.
    pub cut_search_ms: u64,
    /// How often a draft of the current phrase is emitted.
    pub draft_interval_ms: u64,
    /// From this duration on, drafts are spaced further apart: each one transcribes the
    /// whole phrase again, and in long phrases drafts are most of the engine's work (D29).
    pub slow_draft_after_ms: u64,
    pub slow_draft_interval_ms: u64,
    /// No drafts are emitted for phrases shorter than this.
    pub min_draft_ms: u64,
}

impl Default for SegmenterConfig {
    fn default() -> Self {
        Self {
            onset_frames: 3,     // 90 ms
            hangover_frames: 20, // 600 ms
            prefill_frames: 10,  // 300 ms
            min_segment_ms: 400,
            long_segment_ms: 10_000,
            short_pause_frames: 7, // 210 ms
            min_tail_ms: 2_000,
            max_segment_ms: 20_000,
            cut_search_ms: 3_000,
            draft_interval_ms: 700,
            slow_draft_after_ms: 5_000,
            slow_draft_interval_ms: 1_500,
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

/// Context frames added when a phrase starts without the VAD prefill (after a cut at
/// a short pause, the VAD is still in "speech" and doesn't provide it).
const CONTEXT_FRAMES: usize = 3;

struct Current {
    seq: u64,
    start_sample: u64,
    /// Always a whole number of frames.
    samples: Vec<f32>,
    /// Energy and unsmoothed VAD decision of each frame, to choose where to cut.
    energy: Vec<f32>,
    voiced: Vec<bool>,
    /// Consecutive unvoiced frames at the end (unsmoothed VAD).
    silence_run: usize,
    /// Frame in the middle of the last short pause, if the phrase was already long.
    pause: Option<usize>,
    last_draft_len: usize,
}

impl Current {
    fn new(seq: u64, start_sample: u64) -> Self {
        Self {
            seq,
            start_sample,
            samples: Vec::new(),
            energy: Vec::new(),
            voiced: Vec::new(),
            silence_run: 0,
            pause: None,
            last_draft_len: 0,
        }
    }

    fn push_frame(&mut self, frame: &[f32], voiced: bool) {
        self.samples.extend_from_slice(frame);
        self.energy.push(frame.iter().map(|v| v * v).sum::<f32>() / frame.len() as f32);
        self.voiced.push(voiced);
        self.silence_run = if voiced { 0 } else { self.silence_run + 1 };
    }
}

/// Wraps the VAD to also know its unsmoothed decision.
struct RawTap {
    inner: Box<dyn Vad>,
    last: Arc<AtomicBool>,
}

impl Vad for RawTap {
    fn frame_size(&self) -> usize {
        self.inner.frame_size()
    }

    fn is_speech(&mut self, frame: &[f32]) -> Result<bool, TranscribeError> {
        let v = self.inner.is_speech(frame)?;
        self.last.store(v, Ordering::Relaxed);
        Ok(v)
    }

    fn reset(&mut self) {
        self.inner.reset();
    }
}

pub struct Segmenter {
    vad: SmoothedVad,
    raw: Arc<AtomicBool>,
    cfg: SegmenterConfig,
    pending: Vec<f32>,
    processed_samples: u64,
    current: Option<Current>,
    /// Last processed frames, to give context when starting without prefill.
    recent: VecDeque<Vec<f32>>,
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
        let raw = Arc::new(AtomicBool::new(false));
        let tap = RawTap {
            inner,
            last: raw.clone(),
        };
        let vad = SmoothedVad::new(Box::new(tap), cfg.prefill_frames, cfg.hangover_frames, cfg.onset_frames);
        Self {
            vad,
            raw,
            cfg,
            pending: Vec::new(),
            processed_samples: 0,
            current: None,
            recent: VecDeque::new(),
            next_seq: 0,
        }
    }

    /// Duration of the audio processed so far, in milliseconds.
    pub fn elapsed_ms(&self) -> u64 {
        samples_to_ms(self.processed_samples)
    }

    /// Adds 16 kHz audio and returns the events produced.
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

    /// Closes the current phrase (end of the recording).
    pub fn flush(&mut self) -> Vec<SegmentEvent> {
        let mut events = Vec::new();
        if let Some(mut cur) = self.current.take() {
            cur.samples.extend_from_slice(&self.pending);
            self.processed_samples += self.pending.len() as u64;
            self.pending.clear();
            let trim = self.cfg.hangover_frames.saturating_sub(5).min(cur.silence_run);
            self.finish(cur, trim, &mut events);
        }
        events
    }

    fn process_frame(&mut self, frame: Vec<f32>, events: &mut Vec<SegmentEvent>) {
        let frame_start = self.processed_samples;
        self.processed_samples += FRAME_SAMPLES as u64;

        let speech = match self.vad.is_speech(&frame) {
            Ok(v) => v,
            Err(e) => {
                log::warn!("VAD error: {e}");
                false
            }
        };
        let voiced = speech && self.raw.load(Ordering::Relaxed);

        match self.current.as_mut() {
            None => {
                // Starting needs real speech: after a cut at a short pause, the smoothed
                // VAD stays in "speech" during the silence.
                if voiced {
                    let mut prefill = self.vad.drain_prefill();
                    if prefill.is_empty() {
                        prefill = self.recent.iter().flatten().copied().collect();
                    }
                    let start_sample = frame_start.saturating_sub(prefill.len() as u64);
                    let mut cur = Current::new(self.next_seq, start_sample);
                    for f in prefill.chunks_exact(FRAME_SAMPLES) {
                        cur.push_frame(f, false);
                    }
                    cur.push_frame(&frame, true);
                    self.current = Some(cur);
                    self.next_seq += 1;
                }
            }
            Some(cur) => {
                cur.push_frame(&frame, voiced);
                let len_ms = samples_to_ms(cur.samples.len() as u64);

                let frames = cur.energy.len();
                if len_ms >= self.cfg.long_segment_ms && cur.silence_run == self.cfg.short_pause_frames {
                    cur.pause = Some(frames - cur.silence_run / 2);
                }
                let tail_ms = cur
                    .pause
                    .map(|p| samples_to_ms(((frames - p) * FRAME_SAMPLES) as u64))
                    .unwrap_or(0);

                if !speech {
                    let cur = self.current.take().expect("phrase in progress");
                    let trim = self.cfg.hangover_frames.saturating_sub(5);
                    self.finish(cur, trim, events);
                } else if cur.pause.is_some() && voiced && tail_ms >= self.cfg.min_tail_ms {
                    // Speech goes on after the pause: cut there.
                    let cur = self.current.take().expect("phrase in progress");
                    let at = cur.pause.expect("marked pause");
                    self.split_at(cur, at, events);
                } else if len_ms >= self.cfg.max_segment_ms {
                    let cur = self.current.take().expect("phrase in progress");
                    self.split(cur, events);
                } else if len_ms >= self.cfg.min_draft_ms
                    && cur.samples.len() - cur.last_draft_len
                        >= ms_to_samples(if len_ms >= self.cfg.slow_draft_after_ms {
                            self.cfg.slow_draft_interval_ms
                        } else {
                            self.cfg.draft_interval_ms
                        })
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

        self.recent.push_back(frame);
        while self.recent.len() > CONTEXT_FRAMES {
            self.recent.pop_front();
        }
    }

    /// Phrase that reaches the maximum: cut at the last marked pause or, if there is
    /// none, at the quietest frame of the last stretch (preferably one the VAD considers
    /// silence).
    fn split(&mut self, cur: Current, events: &mut Vec<SegmentEvent>) {
        let frames = cur.energy.len();
        if let Some(at) = cur.pause {
            self.split_at(cur, at, events);
            return;
        }
        let window = (self.cfg.cut_search_ms as usize * TARGET_SAMPLE_RATE as usize / 1000)
            .div_ceil(FRAME_SAMPLES)
            .clamp(1, frames.saturating_sub(1).max(1));
        let first = frames - window;
        let quietest = |only_silence: bool| {
            (first..frames)
                .filter(|&i| i > 0 && (!only_silence || !cur.voiced[i]))
                .min_by(|&a, &b| cur.energy[a].total_cmp(&cur.energy[b]))
        };
        let cut = quietest(true).or_else(|| quietest(false)).unwrap_or(frames);
        self.split_at(cur, cut, events);
    }

    /// Emits the phrase up to frame `cut` and keeps the rest as the next phrase.
    fn split_at(&mut self, cur: Current, cut: usize, events: &mut Vec<SegmentEvent>) {
        let cut_sample = cut * FRAME_SAMPLES;

        let mut next = Current::new(self.next_seq, cur.start_sample + cut_sample as u64);
        self.next_seq += 1;
        for (i, f) in cur.samples[cut_sample..].chunks_exact(FRAME_SAMPLES).enumerate() {
            next.push_frame(f, cur.voiced[cut + i]);
        }

        let mut head = cur;
        head.samples.truncate(cut_sample);
        head.energy.truncate(cut);
        head.voiced.truncate(cut);
        self.finish(head, 0, events);
        self.current = Some(next);
    }

    /// Emits the phrase, removing `trim_frames` silent frames from the end.
    fn finish(&mut self, cur: Current, trim_frames: usize, events: &mut Vec<SegmentEvent>) {
        let mut samples = cur.samples;
        let trailing = trim_frames * FRAME_SAMPLES;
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
        // Starts just before the tone (prefill) and ends just after it.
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
        // No large gaps between consecutive pieces.
        for pair in f.windows(2) {
            assert!(pair[1].1 <= pair[0].2 + 600, "{pair:?}");
        }
    }

    /// Tone with a volume dip that the VAD still considers speech.
    fn tone_with_dip(before_ms: u64, dip_ms: u64, after_ms: u64) -> Vec<f32> {
        let dip: Vec<f32> = tone(dip_ms).iter().map(|v| v * 0.25).collect();
        [tone(before_ms), dip, tone(after_ms)].concat()
    }

    #[test]
    fn long_phrase_is_cut_at_a_short_pause() {
        let mut s = segmenter(SegmenterConfig::default());
        let mut events = s.push(&tone(11_000));
        events.extend(s.push(&silence(300)));
        events.extend(s.push(&tone(3_000)));
        events.extend(s.push(&silence(1_500)));
        let f = finals(&events);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!((10_900..=11_400).contains(&f[0].2), "the first one ends at the pause: {f:?}");
        assert_eq!(f[1].1, f[0].2, "no gaps: {f:?}");
    }

    #[test]
    fn short_tail_after_a_pause_stays_in_the_phrase() {
        let mut s = segmenter(SegmenterConfig::default());
        let mut events = s.push(&tone(11_000));
        events.extend(s.push(&silence(300)));
        events.extend(s.push(&tone(800)));
        events.extend(s.push(&silence(1_500)));
        let f = finals(&events);
        assert_eq!(f.len(), 1, "a short trailing piece is not split off: {f:?}");
    }

    #[test]
    fn short_phrase_keeps_short_pauses() {
        let mut s = segmenter(SegmenterConfig::default());
        let mut events = s.push(&tone(3_000));
        events.extend(s.push(&silence(300)));
        events.extend(s.push(&tone(2_000)));
        events.extend(s.push(&silence(1_500)));
        assert_eq!(finals(&events).len(), 1, "a short pause does not cut a short phrase");
    }

    #[test]
    fn forced_cut_lands_on_the_quietest_frame() {
        let cfg = SegmenterConfig {
            max_segment_ms: 3_000,
            long_segment_ms: 60_000,
            cut_search_ms: 1_500,
            ..Default::default()
        };
        let mut s = segmenter(cfg);
        let mut events = s.push(&silence(300));
        events.extend(s.push(&tone_with_dip(2_000, 150, 4_000)));
        events.extend(s.push(&silence(1_500)));
        let f = finals(&events);
        assert!(f.len() >= 2, "{f:?}");
        // The dip is between 2.3 and 2.45 s: the cut lands there, not at 3 s.
        assert!((2_250..=2_500).contains(&f[0].2), "cut at {f:?}");
    }

    #[test]
    fn forced_cut_keeps_all_audio() {
        let cfg = SegmenterConfig {
            max_segment_ms: 3_000,
            long_segment_ms: 60_000,
            ..Default::default()
        };
        let mut s = segmenter(cfg);
        let mut events = s.push(&tone(10_000));
        events.extend(s.flush());
        let f = finals(&events);
        assert!(f.len() >= 3, "{f:?}");
        for pair in f.windows(2) {
            assert_eq!(pair[1].1, pair[0].2, "no gaps or overlaps: {pair:?}");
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
    fn drafts_slow_down_in_long_phrases() {
        let cfg = SegmenterConfig {
            long_segment_ms: 60_000,
            max_segment_ms: 60_000,
            ..Default::default()
        };
        let mut s = segmenter(cfg);
        let events = s.push(&tone(15_000));
        let ends: Vec<u64> = events
            .iter()
            .filter_map(|e| match e {
                SegmentEvent::Draft { end_ms, .. } => Some(*end_ms),
                _ => None,
            })
            .collect();
        let gaps: Vec<u64> = ends.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.iter().take(3).all(|&g| g <= 750), "at first, every 0.7 s: {gaps:?}");
        assert!(gaps.iter().rev().take(3).all(|&g| g >= 1_450), "in long phrases, every 1.5 s: {gaps:?}");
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
