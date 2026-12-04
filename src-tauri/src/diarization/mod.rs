//! Separación de voces («diarización») del canal del sistema, en Rust puro (D31).
//!
//! 1. **Segmentación** (pyannote segmentation-3.0, ONNX) en ventanas de 10 s: para
//!    cada trama de ~17 ms dice si hay voz y de cuál de hasta tres personas locales
//!    de la ventana. Se cortan turnos donde cambia la persona o hay silencio.
//! 2. **Huella de voz** (wespeaker CAM++, ONNX) de cada turno suficientemente largo,
//!    a partir del fbank de Kaldi (`fbank.rs`).
//! 3. **Agrupamiento** jerárquico de las huellas por similitud coseno (enlace medio):
//!    cada grupo es una persona. Los turnos cortos toman la persona del turno largo
//!    más cercano en el tiempo.
//!
//! Se hace al terminar la reunión, sobre `system.wav`: es más preciso que en vivo y
//! no compite con la transcripción.

pub mod fbank;

use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use ort::session::builder::GraphOptimizationLevel;
use ort::session::Session;
use ort::value::Tensor;

use crate::meetings::{MeetingStore, Segment};
use fbank::{Fbank, NUM_BINS};

const SAMPLE_RATE: usize = 16_000;
/// La segmentación trabaja en ventanas de 10 s.
const WINDOW: usize = SAMPLE_RATE * 10;
/// Trama de salida de la segmentación y posición de la primera, en muestras (como
/// en `pyannote-rs`).
const SEG_FRAME: usize = 270;
const SEG_FIRST: usize = 721;
/// El modelo de voz solo da huellas fiables con ciertas longitudes exactas de
/// entrada (por cómo se exportó su agrupamiento interno en bloques de 100 tramas):
/// con 2 s (198 tramas) sí; con 2,5 o 3 s, no. Así que cada turno se trocea en
/// ventanas de exactamente 2 s y se promedian sus huellas (D31).
const EMBED_WINDOW: usize = SAMPLE_RATE * 2;
const EMBED_HOP: usize = SAMPLE_RATE;
/// Turnos más cortos que una ventana toman la persona de su vecino.
const MIN_EMBED_MS: u64 = 2_000;
/// De turnos muy largos basta con unas cuantas ventanas.
const MAX_EMBED_SAMPLES: usize = SAMPLE_RATE * 20;

pub const SEGMENTATION_MODEL: &str = "segmentation-3.0.onnx";
pub const EMBEDDING_MODEL: &str = "wespeaker_en_voxceleb_CAM++.onnx";

/// Un turno de palabra: un tramo en el que habla una persona (numeradas desde 0 en
/// orden de aparición).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub start_ms: u64,
    pub end_ms: u64,
    pub speaker: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct DiarizeOptions {
    /// Similitud mínima (coseno) para unir dos grupos de huellas en una persona. Con
    /// las pruebas: la misma voz da ~0,85 y dos personas distintas, ~0,1–0,3.
    pub threshold: f32,
    /// Máximo de personas, si se sabe (por ejemplo, por los participantes). Es un
    /// tope, no un número exacto: alguien de la lista puede no hablar.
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

/// Una persona con menos voz que esto en toda la reunión suele ser ruido, risas o
/// un error del agrupamiento: se une a la más parecida.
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

    /// Turnos sin identificar y la huella de los que son suficientemente largos (para
    /// diagnóstico; `diarize` hace todo el proceso).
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

    /// Turnos de palabra de un audio a 16 kHz.
    pub fn diarize(&mut self, samples: &[f32], options: DiarizeOptions) -> Result<Vec<Turn>> {
        let (raw, embeddings) = self.turns_with_embeddings(samples)?;
        let vectors: Vec<Vec<f32>> = embeddings.iter().map(|(_, e)| e.clone()).collect();
        let durations: Vec<u64> = embeddings.iter().map(|(i, _)| raw[*i].end_ms - raw[*i].start_ms).collect();
        let labels = absorb_small(&vectors, cluster(&vectors, options), &durations);

        // Persona de cada turno: la de su grupo o, si es corto, la del turno con huella
        // más cercano en el tiempo.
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
                        .expect("hay turnos con huella");
                    speaker[*nearest].expect("turno con huella")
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

    /// Segmentación: turnos con la persona local de cada ventana (sin identificar aún).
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

            // Persona local de cada trama: 0 sin voz, 1..3 una persona; las clases de
            // solapamiento (4..6) continúan el turno en curso.
            let mut current: Option<(usize, usize)> = None; // (persona local, trama inicial)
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

    /// Huella de voz de un tramo de audio (normalizada): media de las huellas de sus
    /// ventanas de 2 s. `None` si dura menos de una ventana.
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

    /// Huella de una ventana de exactamente 2 s.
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

/// Agrupamiento jerárquico con enlace medio sobre huellas normalizadas. Une los dos
/// grupos más parecidos mientras su similitud media supere el umbral (o hasta quedar
/// en `speakers` grupos, si se conoce). Devuelve el grupo de cada huella.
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

/// Une las personas con muy poca voz (menos de `MIN_SPEAKER_MS` en total) a la más
/// parecida de las demás. `durations` es la duración de cada huella.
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
            .expect("hay otro grupo");
        labels.iter_mut().filter(|l| **l == small).for_each(|l| *l = target);
    }
}

/// Numera a las personas por orden de aparición (la primera que habla es la 0).
fn renumber_by_appearance(turns: &mut [Turn]) {
    let mut order: Vec<usize> = Vec::new();
    for t in turns.iter() {
        if !order.contains(&t.speaker) {
            order.push(t.speaker);
        }
    }
    for t in turns.iter_mut() {
        t.speaker = order.iter().position(|&s| s == t.speaker).expect("persona vista");
    }
}

/// Une turnos seguidos de la misma persona separados por menos de 1 s.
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

/// Separa las voces de una reunión guardada (su `system.wav`) y guarda la persona de
/// cada frase del sistema en `transcript.jsonl`. Los participantes, sin contar a
/// quien usa la app (`user_name`), son el tope de personas. Devuelve cuántas hay.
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
        "Separación de voces de {id}: {count} personas en {:.1} s",
        started.elapsed().as_secs_f64()
    );
    Ok(count)
}

/// Persona de cada frase: la que más tiempo habla durante la frase. `None` si ningún
/// turno se solapa con ella.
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
        // Es un tope: con dos voces claras y un máximo de 4, siguen siendo dos.
        let two = vec![unit(&[1.0, 0.0]), unit(&[0.0, 1.0]), unit(&[0.98, 0.1])];
        let labels = cluster(&two, DiarizeOptions { threshold: 0.5, max_speakers: Some(4) });
        assert_eq!(labels[0], labels[2]);
        assert_ne!(labels[0], labels[1]);
    }

    #[test]
    fn speakers_with_almost_no_voice_join_the_closest() {
        let e = vec![unit(&[1.0, 0.0, 0.0]), unit(&[0.0, 1.0, 0.0]), unit(&[0.2, 0.9, 0.4])];
        // La tercera huella es su propio grupo pero solo dura 1,5 s.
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
