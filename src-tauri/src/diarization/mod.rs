//! Voice separation ("diarization") of the system channel, in pure Rust (D31).
//!
//! 1. **Segmentation** (pyannote segmentation-3.0, ONNX) in 10 s windows: for each
//!    ~17 ms frame it says whether there is speech and which of up to three local
//!    speakers in the window it belongs to. Turns are cut where the speaker changes or
//!    there is silence.
//! 2. **Voice embedding** (wespeaker CAM++, ONNX) of each long enough turn, computed
//!    from the Kaldi fbank (`fbank.rs`).
//! 3. Hierarchical **clustering** of the embeddings by cosine similarity (average
//!    linkage): each cluster is one speaker. Short turns take the speaker of the
//!    nearest long turn in time.
//!
//! It runs when the meeting ends, on `system.wav`: this is more accurate than doing it
//! live and does not compete with transcription.

pub mod fbank;

use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use ort::session::builder::GraphOptimizationLevel;
use ort::session::Session;
use ort::value::Tensor;

use crate::meetings::{MeetingStore, Segment};
use fbank::{Fbank, NUM_BINS};

const SAMPLE_RATE: usize = 16_000;
/// Segmentation works on 10 s windows.
const WINDOW: usize = SAMPLE_RATE * 10;
/// Segmentation output frame and position of the first one, in samples (as in
/// `pyannote-rs`).
const SEG_FRAME: usize = 270;
const SEG_FIRST: usize = 721;
/// The voice model only gives reliable embeddings with certain exact input lengths
/// (because of how its internal pooling in blocks of 100 frames was exported): 2 s
/// (198 frames) works; 2.5 or 3 s does not. So each turn is split into windows of
/// exactly 2 s and their embeddings are averaged (D31).
const EMBED_WINDOW: usize = SAMPLE_RATE * 2;
const EMBED_HOP: usize = SAMPLE_RATE;
/// Turns shorter than one window take the speaker of their neighbor.
const MIN_EMBED_MS: u64 = 2_000;
/// For very long turns, a few windows are enough.
const MAX_EMBED_SAMPLES: usize = SAMPLE_RATE * 20;

pub const SEGMENTATION_MODEL: &str = "segmentation-3.0.onnx";
pub const EMBEDDING_MODEL: &str = "wespeaker_en_voxceleb_CAM++.onnx";

/// A speaking turn: a stretch in which one speaker talks (numbered from 0 in order of
/// appearance).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub start_ms: u64,
    pub end_ms: u64,
    pub speaker: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct DiarizeOptions {
    /// Minimum (cosine) similarity to merge two clusters of embeddings into one speaker.
    /// In testing, the same voice gives ~0.85 and two different people ~0.1–0.3.
    pub threshold: f32,
    /// Maximum number of speakers, if known (for example, from the participants). It is a
    /// cap, not an exact number: someone on the list may not speak.
    pub max_speakers: Option<usize>,
}

impl Default for DiarizeOptions {
    fn default() -> Self {
        Self {
            threshold: 0.5,
            max_speakers: None,
        }
    }
}

/// A speaker with less speech than this in the whole meeting is usually noise,
/// laughter or a clustering error: it is merged into the most similar one.
const MIN_SPEAKER_MS: u64 = 4_000;

pub fn models_dir(models_root: &Path) -> PathBuf {
    models_root.join("diarizacion")
}

pub struct Diarizer {
    segmentation: Session,
    embedding: Session,
    fbank: Fbank,
}

fn session(path: &Path) -> Result<Session> {
    let load = || -> std::result::Result<Session, String> {
        Session::builder()
            .map_err(|e| e.to_string())?
            .with_optimization_level(GraphOptimizationLevel::Level3)
            .map_err(|e| e.to_string())?
            .with_intra_threads(2)
            .map_err(|e| e.to_string())?
            .commit_from_file(path)
            .map_err(|e| e.to_string())
    };
    load().map_err(|e| anyhow!("No se pudo cargar {}: {e}", path.display()))
}

impl Diarizer {
    pub fn load(models_root: &Path) -> Result<Self> {
        let dir = models_dir(models_root);
        Ok(Self {
            segmentation: session(&dir.join(SEGMENTATION_MODEL))?,
            embedding: session(&dir.join(EMBEDDING_MODEL))?,
            fbank: Fbank::new(),
        })
    }

    /// Unidentified turns and the embedding of those that are long enough (for
    /// diagnostics; `diarize` runs the whole process).
    pub fn turns_with_embeddings(&mut self, samples: &[f32]) -> Result<(Vec<Turn>, Vec<(usize, Vec<f32>)>)> {
        let raw = self.segment(samples)?;
        let mut embeddings: Vec<(usize, Vec<f32>)> = Vec::new();
        for (i, t) in raw.iter().enumerate() {
            if t.end_ms - t.start_ms < MIN_EMBED_MS {
                continue;
            }
            let a = (t.start_ms as usize * SAMPLE_RATE / 1000).min(samples.len());
            let b = (t.end_ms as usize * SAMPLE_RATE / 1000).min(samples.len()).min(a + MAX_EMBED_SAMPLES);
            if let Some(e) = self.embed(&samples[a..b])? {
                embeddings.push((i, e));
            }
        }
        Ok((raw, embeddings))
    }

    /// Speaking turns of 16 kHz audio.
    pub fn diarize(&mut self, samples: &[f32], options: DiarizeOptions) -> Result<Vec<Turn>> {
        let (raw, embeddings) = self.turns_with_embeddings(samples)?;
        let vectors: Vec<Vec<f32>> = embeddings.iter().map(|(_, e)| e.clone()).collect();
        let durations: Vec<u64> = embeddings.iter().map(|(i, _)| raw[*i].end_ms - raw[*i].start_ms).collect();
        let labels = absorb_small(&vectors, cluster(&vectors, options), &durations);

        // Speaker of each turn: the one from its cluster or, if it is short, the one from
        // the nearest turn in time that has an embedding.
        let mut speaker: Vec<Option<usize>> = vec![None; raw.len()];
        for ((i, _), label) in embeddings.iter().zip(&labels) {
            speaker[*i] = Some(*label);
        }
        let anchored: Vec<usize> = (0..raw.len()).filter(|&i| speaker[i].is_some()).collect();
        if anchored.is_empty() {
            return Ok(Vec::new());
        }
        let mut turns: Vec<Turn> = raw
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let s = speaker[i].unwrap_or_else(|| {
                    let mid = (t.start_ms + t.end_ms) / 2;
                    let nearest = anchored
                        .iter()
                        .min_by_key(|&&j| ((raw[j].start_ms + raw[j].end_ms) / 2).abs_diff(mid))
                        .expect("there are turns with an embedding");
                    speaker[*nearest].expect("turn with an embedding")
                });
                Turn {
                    speaker: s,
                    ..*t
                }
            })
            .collect();
        renumber_by_appearance(&mut turns);
        Ok(merge_adjacent(turns))
    }

    /// Segmentation: turns with the local speaker of each window (not identified yet).
    fn segment(&mut self, samples: &[f32]) -> Result<Vec<Turn>> {
        let mut turns = Vec::new();
        for (w, start) in (0..samples.len()).step_by(WINDOW).enumerate() {
            let mut window = samples[start..(start + WINDOW).min(samples.len())].to_vec();
            window.resize(WINDOW, 0.0);
            let input = Tensor::from_array(([1usize, 1, WINDOW], window.into_boxed_slice()))?;
            let outputs = self.segmentation.run(ort::inputs![input])?;
            let (shape, data) = outputs
                .get("output")
                .ok_or_else(|| anyhow!("La segmentación no devolvió «output»"))?
                .try_extract_tensor::<f32>()?;
            let (frames, classes) = (shape[1] as usize, shape[2] as usize);

            // Local speaker of each frame: 0 no speech, 1..3 one speaker; the overlap
            // classes (4..6) continue the current turn.
            let mut current: Option<(usize, usize)> = None; // (local speaker, first frame)
            let frame_ms = |f: usize| ((start + SEG_FIRST + f * SEG_FRAME) * 1000 / SAMPLE_RATE) as u64;
            let window_end_ms = ((start + WINDOW).min(samples.len()) * 1000 / SAMPLE_RATE) as u64;
            for f in 0..frames {
                let row = &data[f * classes..(f + 1) * classes];
                let class = row
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.total_cmp(b.1))
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                let local = match class {
                    0 => None,
                    1..=3 => Some(class),
                    _ => current.map(|(s, _)| s).or(Some(class)),
                };
                match (current, local) {
                    (Some((s, f0)), Some(l)) if s != l => {
                        turns.push(Turn { start_ms: frame_ms(f0), end_ms: frame_ms(f), speaker: w * 10 + s });
                        current = Some((l, f));
                    }
                    (Some((s, f0)), None) => {
                        turns.push(Turn { start_ms: frame_ms(f0), end_ms: frame_ms(f), speaker: w * 10 + s });
                        current = None;
                    }
                    (None, Some(l)) => current = Some((l, f)),
                    _ => {}
                }
            }
            if let Some((s, f0)) = current {
                let end = frame_ms(frames).min(window_end_ms);
                if end > frame_ms(f0) {
                    turns.push(Turn { start_ms: frame_ms(f0), end_ms: end, speaker: w * 10 + s });
                }
            }
        }
        turns.retain(|t| t.start_ms < t.end_ms);
        Ok(turns)
    }

    /// Voice embedding of a stretch of audio (normalized): the average of the embeddings
    /// of its 2 s windows. `None` if it is shorter than one window.
    pub fn embed(&mut self, samples: &[f32]) -> Result<Option<Vec<f32>>> {
        if samples.len() < EMBED_WINDOW {
            return Ok(None);
        }
        let mut sum: Vec<f32> = Vec::new();
        let last = samples.len() - EMBED_WINDOW;
        let mut starts: Vec<usize> = (0..=last).step_by(EMBED_HOP).collect();
        if starts.last() != Some(&last) {
            starts.push(last);
        }
        for start in starts {
            let e = self.embed_window(&samples[start..start + EMBED_WINDOW])?;
            if sum.is_empty() {
                sum = e;
            } else {
                sum.iter_mut().zip(&e).for_each(|(a, b)| *a += b);
            }
        }
        Ok(Some(normalize(&sum)))
    }

    /// Embedding of a window of exactly 2 s.
    fn embed_window(&mut self, samples: &[f32]) -> Result<Vec<f32>> {
        let feats = self.fbank.compute(samples);
        let flat: Vec<f32> = feats.iter().flatten().copied().collect();
        let input = Tensor::from_array(([1usize, feats.len(), NUM_BINS], flat.into_boxed_slice()))?;
        let outputs = self.embedding.run(ort::inputs!["feats" => input])?;
        let (_, data) = outputs
            .get("embs")
            .ok_or_else(|| anyhow!("El modelo de voz no devolvió «embs»"))?
            .try_extract_tensor::<f32>()?;
        Ok(normalize(data))
    }
}

fn normalize(v: &[f32]) -> Vec<f32> {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
    v.iter().map(|x| x / norm).collect()
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Hierarchical clustering with average linkage over normalized embeddings. Merges the
/// two most similar clusters while their average similarity is above the threshold (or
/// until there are `speakers` clusters, if known). Returns the cluster of each
/// embedding.
pub fn cluster(embeddings: &[Vec<f32>], options: DiarizeOptions) -> Vec<usize> {
    let n = embeddings.len();
    let mut groups: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();
    let sim: Vec<Vec<f32>> = (0..n)
        .map(|i| (0..n).map(|j| cosine(&embeddings[i], &embeddings[j])).collect())
        .collect();
    let average = |a: &[usize], b: &[usize]| {
        let total: f32 = a.iter().flat_map(|&i| b.iter().map(move |&j| (i, j))).map(|(i, j)| sim[i][j]).sum();
        total / (a.len() * b.len()) as f32
    };
    loop {
        if groups.len() <= 1 {
            break;
        }
        let mut best = (0, 0, f32::MIN);
        for i in 0..groups.len() {
            for j in i + 1..groups.len() {
                let s = average(&groups[i], &groups[j]);
                if s > best.2 {
                    best = (i, j, s);
                }
            }
        }
        let over_max = options.max_speakers.is_some_and(|m| groups.len() > m.max(1));
        if best.2 < options.threshold && !over_max {
            break;
        }
        let merged = groups.remove(best.1);
        groups[best.0].extend(merged);
    }
    let mut labels = vec![0; n];
    for (g, members) in groups.iter().enumerate() {
        for &m in members {
            labels[m] = g;
        }
    }
    labels
}

/// Merges speakers with very little speech (less than `MIN_SPEAKER_MS` in total) into
/// the most similar of the others. `durations` is the duration of each embedding.
pub fn absorb_small(embeddings: &[Vec<f32>], mut labels: Vec<usize>, durations: &[u64]) -> Vec<usize> {
    loop {
        let groups: Vec<usize> = {
            let mut g: Vec<usize> = labels.clone();
            g.sort();
            g.dedup();
            g
        };
        if groups.len() <= 1 {
            return labels;
        }
        let total = |g: usize| -> u64 { labels.iter().zip(durations).filter(|(l, _)| **l == g).map(|(_, d)| d).sum() };
        let Some(&small) = groups.iter().filter(|&&g| total(g) < MIN_SPEAKER_MS).min_by_key(|&&g| total(g)) else {
            return labels;
        };
        let centroid = |g: usize| -> Vec<f32> {
            let mut c = vec![0.0f32; embeddings[0].len()];
            for (e, _) in embeddings.iter().zip(&labels).filter(|(_, l)| **l == g) {
                c.iter_mut().zip(e).for_each(|(a, b)| *a += b);
            }
            normalize(&c)
        };
        let me = centroid(small);
        let target = groups
            .iter()
            .filter(|&&g| g != small)
            .max_by(|&&a, &&b| cosine(&me, &centroid(a)).total_cmp(&cosine(&me, &centroid(b))))
            .copied()
            .expect("there is another cluster");
        labels.iter_mut().filter(|l| **l == small).for_each(|l| *l = target);
    }
}

/// Numbers speakers by order of appearance (the first one to speak is 0).
fn renumber_by_appearance(turns: &mut [Turn]) {
    let mut order: Vec<usize> = Vec::new();
    for t in turns.iter() {
        if !order.contains(&t.speaker) {
            order.push(t.speaker);
        }
    }
    for t in turns.iter_mut() {
        t.speaker = order.iter().position(|&s| s == t.speaker).expect("speaker already seen");
    }
}

/// Merges consecutive turns of the same speaker that are less than 1 s apart.
fn merge_adjacent(turns: Vec<Turn>) -> Vec<Turn> {
    let mut out: Vec<Turn> = Vec::new();
    for t in turns {
        match out.last_mut() {
            Some(last) if last.speaker == t.speaker && t.start_ms <= last.end_ms + 1_000 => {
                last.end_ms = last.end_ms.max(t.end_ms);
            }
            _ => out.push(t),
        }
    }
    out
}

/// Separates the voices of a saved meeting (its `system.wav`) and stores the speaker of
/// each system phrase in `transcript.jsonl`. The participants, not counting the app's
/// user (`user_name`), set the maximum number of speakers. Returns how many there are.
pub fn diarize_saved(store: &MeetingStore, models_root: &Path, id: &str, user_name: &str) -> Result<usize> {
    let started = std::time::Instant::now();
    let meta = store.load_meta(id)?;
    let segments = store.load_transcript(id)?;
    let system: Vec<Segment> = segments
        .iter()
        .filter(|s| s.channel == crate::audio::Channel::System && !s.echo)
        .cloned()
        .collect();
    if system.is_empty() {
        return Ok(0);
    }
    let (audio, _) = crate::audio::wav::read_mono(&store.dir(id)?.join("system.wav"))?;
    let others = meta
        .participants
        .iter()
        .filter(|p| !p.eq_ignore_ascii_case(user_name.trim()))
        .count();
    let options = DiarizeOptions {
        max_speakers: (others > 0).then_some(others),
        ..Default::default()
    };
    let turns = Diarizer::load(models_root)?.diarize(&audio, options)?;
    let who = assign(&system, &turns);
    let speakers: Vec<(String, Option<u32>)> = system
        .iter()
        .zip(&who)
        .map(|(s, w)| (s.id.clone(), w.map(|n| n as u32)))
        .collect();
    store.save_speakers(id, &speakers)?;
    let count = turns.iter().map(|t| t.speaker).max().map(|m| m + 1).unwrap_or(0);
    log::info!(
        "Voice separation for {id}: {count} speakers in {:.1} s",
        started.elapsed().as_secs_f64()
    );
    Ok(count)
}

/// Speaker of each phrase: the one who talks the longest during it. `None` if no turn
/// overlaps with it.
pub fn assign(segments: &[Segment], turns: &[Turn]) -> Vec<Option<usize>> {
    segments
        .iter()
        .map(|s| {
            let mut time: Vec<(usize, u64)> = Vec::new();
            for t in turns {
                let overlap = s.end_ms.min(t.end_ms).saturating_sub(s.start_ms.max(t.start_ms));
                if overlap > 0 {
                    match time.iter_mut().find(|(sp, _)| *sp == t.speaker) {
                        Some((_, d)) => *d += overlap,
                        None => time.push((t.speaker, overlap)),
                    }
                }
            }
            time.into_iter().max_by_key(|(_, d)| *d).map(|(sp, _)| sp)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Channel;

    fn unit(v: &[f32]) -> Vec<f32> {
        normalize(v)
    }

    #[test]
    fn clustering_separates_two_voices() {
        let e = vec![
            unit(&[1.0, 0.1, 0.0]),
            unit(&[0.9, 0.2, 0.1]),
            unit(&[0.0, 1.0, 0.1]),
            unit(&[0.1, 0.9, 0.0]),
            unit(&[1.0, 0.0, 0.1]),
        ];
        let labels = cluster(&e, DiarizeOptions::default());
        assert_eq!(labels[0], labels[1]);
        assert_eq!(labels[0], labels[4]);
        assert_eq!(labels[2], labels[3]);
        assert_ne!(labels[0], labels[2]);
    }

    #[test]
    fn max_speakers_caps_the_groups() {
        let e = vec![unit(&[1.0, 0.0]), unit(&[0.95, 0.3]), unit(&[0.9, 0.45])];
        let labels = cluster(&e, DiarizeOptions { threshold: 0.99, max_speakers: Some(1) });
        assert!(labels.iter().all(|&l| l == labels[0]));
        // It is a cap: with two clear voices and a maximum of 4, there are still two.
        let two = vec![unit(&[1.0, 0.0]), unit(&[0.0, 1.0]), unit(&[0.98, 0.1])];
        let labels = cluster(&two, DiarizeOptions { threshold: 0.5, max_speakers: Some(4) });
        assert_eq!(labels[0], labels[2]);
        assert_ne!(labels[0], labels[1]);
    }

    #[test]
    fn speakers_with_almost_no_voice_join_the_closest() {
        let e = vec![unit(&[1.0, 0.0, 0.0]), unit(&[0.0, 1.0, 0.0]), unit(&[0.2, 0.9, 0.4])];
        // The third embedding is its own cluster but only lasts 1.5 s.
        let labels = absorb_small(&e, vec![0, 1, 2], &[10_000, 10_000, 1_500]);
        assert_eq!(labels, vec![0, 1, 1]);
    }

    #[test]
    fn turns_are_renumbered_and_merged() {
        let mut turns = vec![
            Turn { start_ms: 0, end_ms: 1_000, speaker: 7 },
            Turn { start_ms: 1_200, end_ms: 2_000, speaker: 7 },
            Turn { start_ms: 2_500, end_ms: 4_000, speaker: 3 },
        ];
        renumber_by_appearance(&mut turns);
        let merged = merge_adjacent(turns);
        assert_eq!(
            merged,
            vec![
                Turn { start_ms: 0, end_ms: 2_000, speaker: 0 },
                Turn { start_ms: 2_500, end_ms: 4_000, speaker: 1 },
            ]
        );
    }

    #[test]
    fn each_phrase_gets_the_main_speaker() {
        let seg = |s, e| Segment {
            id: format!("system-{s}"),
            channel: Channel::System,
            start_ms: s,
            end_ms: e,
            text: "hola".into(),
            echo: false,
            speaker: None,
        };
        let turns = vec![
            Turn { start_ms: 0, end_ms: 3_000, speaker: 0 },
            Turn { start_ms: 3_000, end_ms: 10_000, speaker: 1 },
        ];
        let got = assign(&[seg(0, 2_000), seg(2_000, 9_000), seg(20_000, 21_000)], &turns);
        assert_eq!(got, vec![Some(0), Some(1), None]);
    }
}
