//! Banco de filtros mel al estilo de Kaldi («fbank»), en Rust puro.
//!
//! Es la entrada del modelo de voz (wespeaker CAM++). Reproduce las opciones por
//! defecto de Kaldi que usa `kaldi-native-fbank` en `pyannote-rs`, sin compilar C++:
//! tramas de 25 ms cada 10 ms, sin dither, quitando la media, preénfasis 0,97,
//! ventana de Povey, FFT de 512, 80 bandas mel entre 20 Hz y 8 kHz, logaritmo de la
//! potencia. Al final se resta la media de cada banda (normalización CMN).

use std::f32::consts::PI;
use std::sync::Arc;

use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};

const SAMPLE_RATE: f32 = 16_000.0;
const FRAME_LENGTH: usize = 400; // 25 ms
const FRAME_SHIFT: usize = 160; // 10 ms
const FFT_SIZE: usize = 512;
pub const NUM_BINS: usize = 80;
const LOW_FREQ: f32 = 20.0;
const PREEMPH: f32 = 0.97;

pub struct Fbank {
    window: Vec<f32>,
    /// Para cada banda mel: primer índice de FFT y pesos.
    filters: Vec<(usize, Vec<f32>)>,
    fft: Arc<dyn Fft<f32>>,
}

fn mel(freq: f32) -> f32 {
    1127.0 * (1.0 + freq / 700.0).ln()
}

impl Default for Fbank {
    fn default() -> Self {
        Self::new()
    }
}

impl Fbank {
    pub fn new() -> Self {
        // Ventana de Povey: una Hann elevada a 0,85.
        let window = (0..FRAME_LENGTH)
            .map(|i| (0.5 - 0.5 * (2.0 * PI * i as f32 / (FRAME_LENGTH - 1) as f32).cos()).powf(0.85))
            .collect();

        // Filtros triangulares equiespaciados en la escala mel, como en Kaldi
        // (`MelBanks`): se evalúan en las primeras FFT_SIZE / 2 frecuencias.
        let num_fft_bins = FFT_SIZE / 2;
        let fft_bin_width = SAMPLE_RATE / FFT_SIZE as f32;
        let mel_low = mel(LOW_FREQ);
        let mel_high = mel(SAMPLE_RATE / 2.0);
        let delta = (mel_high - mel_low) / (NUM_BINS + 1) as f32;
        let filters = (0..NUM_BINS)
            .map(|b| {
                let left = mel_low + b as f32 * delta;
                let center = left + delta;
                let right = center + delta;
                let mut first = None;
                let mut weights = Vec::new();
                for k in 0..num_fft_bins {
                    let m = mel(fft_bin_width * k as f32);
                    if m > left && m < right {
                        let w = if m <= center {
                            (m - left) / (center - left)
                        } else {
                            (right - m) / (right - center)
                        };
                        first.get_or_insert(k);
                        weights.push(w);
                    }
                }
                (first.unwrap_or(0), weights)
            })
            .collect();

        let fft = FftPlanner::new().plan_fft_forward(FFT_SIZE);
        Self { window, filters, fft }
    }

    /// Características `[tramas][80]` de audio a 16 kHz en [-1, 1], ya normalizadas
    /// (media de cada banda restada). Vacío si el audio dura menos de una trama.
    pub fn compute(&self, samples: &[f32]) -> Vec<[f32; NUM_BINS]> {
        if samples.len() < FRAME_LENGTH {
            return Vec::new();
        }
        let frames = 1 + (samples.len() - FRAME_LENGTH) / FRAME_SHIFT;
        let mut out = Vec::with_capacity(frames);
        let mut frame = [0.0f32; FRAME_LENGTH];
        let mut spectrum = vec![Complex32::new(0.0, 0.0); FFT_SIZE];

        for f in 0..frames {
            let start = f * FRAME_SHIFT;
            frame.copy_from_slice(&samples[start..start + FRAME_LENGTH]);

            let mean = frame.iter().sum::<f32>() / FRAME_LENGTH as f32;
            frame.iter_mut().for_each(|v| *v -= mean);
            for i in (1..FRAME_LENGTH).rev() {
                frame[i] -= PREEMPH * frame[i - 1];
            }
            frame[0] -= PREEMPH * frame[0];

            for (i, c) in spectrum.iter_mut().enumerate() {
                *c = if i < FRAME_LENGTH {
                    Complex32::new(frame[i] * self.window[i], 0.0)
                } else {
                    Complex32::new(0.0, 0.0)
                };
            }
            self.fft.process(&mut spectrum);

            let mut bins = [0.0f32; NUM_BINS];
            for (b, (first, weights)) in self.filters.iter().enumerate() {
                let energy: f32 = weights
                    .iter()
                    .enumerate()
                    .map(|(j, w)| w * spectrum[first + j].norm_sqr())
                    .sum();
                bins[b] = energy.max(f32::EPSILON).ln();
            }
            out.push(bins);
        }

        // Normalización: se resta la media de cada banda. Así la escala del audio no
        // importa (en el logaritmo es una constante).
        let mut means = [0.0f32; NUM_BINS];
        for row in &out {
            for (m, v) in means.iter_mut().zip(row) {
                *m += v;
            }
        }
        means.iter_mut().for_each(|m| *m /= out.len() as f32);
        for row in &mut out {
            for (v, m) in row.iter_mut().zip(&means) {
                *v -= m;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(freq: f32, seconds: f32) -> Vec<f32> {
        (0..(SAMPLE_RATE * seconds) as usize)
            .map(|i| 0.5 * (2.0 * PI * freq * i as f32 / SAMPLE_RATE).sin())
            .collect()
    }

    #[test]
    fn frame_count_matches_kaldi_snip_edges() {
        let fb = Fbank::new();
        // 1 s: 1 + (16000 - 400) / 160 = 98 tramas.
        assert_eq!(fb.compute(&tone(440.0, 1.0)).len(), 98);
        assert!(fb.compute(&[0.0; 300]).is_empty());
    }

    #[test]
    fn a_tone_lights_up_the_right_band_and_is_normalized() {
        let fb = Fbank::new();
        let low = fb.compute(&tone(300.0, 0.5));
        let high = fb.compute(&tone(3_000.0, 0.5));
        // Tras la normalización, cada banda tiene media cero.
        let mean0: f32 = low.iter().map(|r| r[0]).sum::<f32>() / low.len() as f32;
        assert!(mean0.abs() < 1e-3, "{mean0}");
        // La energía (antes de normalizar) se concentra en bandas distintas: se ve
        // comparando una mezcla con silencio delante, donde la banda del tono sube.
        let mut mixed = vec![0.0; 8_000];
        mixed.extend(tone(300.0, 0.5));
        let feats = fb.compute(&mixed);
        let peak = |row: &[f32; NUM_BINS]| {
            row.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap()
        };
        let last = feats.last().unwrap();
        assert!(peak(last) < 20, "un tono de 300 Hz cae en las bandas bajas: {}", peak(last));
        assert_eq!(high.len(), low.len());
    }

    #[test]
    fn filters_cover_the_spectrum() {
        let fb = Fbank::new();
        assert_eq!(fb.filters.len(), NUM_BINS);
        assert!(fb.filters.iter().all(|(_, w)| !w.is_empty()));
        // Los filtros avanzan en frecuencia.
        assert!(fb.filters.windows(2).all(|p| p[1].0 >= p[0].0));
    }
}
