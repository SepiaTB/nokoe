//! Remuestreo en streaming a 16 kHz.
//!
//! Filtro paso bajo FIR (sinc con ventana Blackman) a la frecuencia de entrada para
//! evitar aliasing, seguido de interpolación lineal en las posiciones de salida.
//! Es sencillo, sin dependencias y de sobra para voz.

/// Número de coeficientes del filtro (impar para que sea simétrico).
const TAPS: usize = 127;

pub struct Resampler {
    /// Muestras de entrada por cada muestra de salida.
    step: f64,
    /// `true` si la entrada ya está a la frecuencia de salida.
    passthrough: bool,
    taps: Vec<f32>,
    /// Últimas `TAPS - 1` muestras de entrada del bloque anterior.
    history: Vec<f32>,
    /// Muestras ya filtradas pendientes de interpolar.
    filtered: Vec<f32>,
    /// Posición fraccionaria de la siguiente muestra de salida dentro de `filtered`.
    pos: f64,
}

impl Resampler {
    pub fn new(input_rate: u32, output_rate: u32) -> Self {
        let passthrough = input_rate == output_rate;
        let step = input_rate as f64 / output_rate as f64;
        // Corte al 90 % del Nyquist de salida (7,2 kHz para 16 kHz).
        let cutoff = 0.45 * output_rate.min(input_rate) as f64 / input_rate as f64;
        Self {
            step,
            passthrough,
            taps: lowpass_taps(TAPS, cutoff),
            history: vec![0.0; TAPS - 1],
            filtered: Vec::new(),
            pos: 0.0,
        }
    }

    /// Procesa un bloque de entrada y devuelve las muestras de salida disponibles.
    pub fn process(&mut self, input: &[f32]) -> Vec<f32> {
        if self.passthrough {
            return input.to_vec();
        }
        if input.is_empty() {
            return Vec::new();
        }

        // 1. Filtro paso bajo sobre historial + entrada.
        let mut x = Vec::with_capacity(self.history.len() + input.len());
        x.extend_from_slice(&self.history);
        x.extend_from_slice(input);
        self.filtered.reserve(input.len());
        for i in 0..input.len() {
            let window = &x[i..i + TAPS];
            let y: f32 = window.iter().zip(&self.taps).map(|(a, b)| a * b).sum();
            self.filtered.push(y);
        }
        self.history.copy_from_slice(&x[x.len() - (TAPS - 1)..]);

        // 2. Interpolación lineal en las posiciones de salida.
        let mut out = Vec::with_capacity((input.len() as f64 / self.step) as usize + 1);
        while self.pos + 1.0 < self.filtered.len() as f64 {
            let idx = self.pos.floor() as usize;
            let frac = (self.pos - idx as f64) as f32;
            out.push(self.filtered[idx] * (1.0 - frac) + self.filtered[idx + 1] * frac);
            self.pos += self.step;
        }

        // 3. Descarta lo ya consumido.
        let consumed = (self.pos.floor() as usize).min(self.filtered.len());
        self.filtered.drain(..consumed);
        self.pos -= consumed as f64;
        out
    }
}

/// Coeficientes de un filtro paso bajo sinc con ventana Blackman, normalizados a ganancia 1.
/// `cutoff` es la frecuencia de corte relativa a la frecuencia de muestreo (0..0,5).
fn lowpass_taps(n: usize, cutoff: f64) -> Vec<f32> {
    let m = (n - 1) as f64;
    let mut taps: Vec<f64> = (0..n)
        .map(|i| {
            let x = i as f64 - m / 2.0;
            let sinc = if x == 0.0 {
                2.0 * cutoff
            } else {
                (2.0 * std::f64::consts::PI * cutoff * x).sin() / (std::f64::consts::PI * x)
            };
            let w = 0.42 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / m).cos()
                + 0.08 * (4.0 * std::f64::consts::PI * i as f64 / m).cos();
            sinc * w
        })
        .collect();
    let sum: f64 = taps.iter().sum();
    taps.iter_mut().for_each(|t| *t /= sum);
    taps.into_iter().map(|t| t as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(freq: f32, rate: u32, seconds: f32) -> Vec<f32> {
        let n = (rate as f32 * seconds) as usize;
        (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / rate as f32).sin())
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    fn resample_in_blocks(input: &[f32], from: u32, to: u32, block: usize) -> Vec<f32> {
        let mut r = Resampler::new(from, to);
        input.chunks(block).flat_map(|c| r.process(c)).collect()
    }

    #[test]
    fn output_length_matches_ratio() {
        let input = sine(440.0, 48_000, 2.0);
        let out = resample_in_blocks(&input, 48_000, 16_000, 512);
        let expected = input.len() / 3;
        assert!(
            (out.len() as i64 - expected as i64).abs() <= 2,
            "{} vs {}",
            out.len(),
            expected
        );
    }

    #[test]
    fn non_integer_ratio_length() {
        let input = sine(440.0, 44_100, 1.0);
        let out = resample_in_blocks(&input, 44_100, 16_000, 441);
        assert!((out.len() as i64 - 16_000).abs() <= 2, "{}", out.len());
    }

    #[test]
    fn passband_is_preserved() {
        let input = sine(1_000.0, 48_000, 1.0);
        let out = resample_in_blocks(&input, 48_000, 16_000, 480);
        // Ignora el arranque del filtro.
        let level = rms(&out[1_000..]);
        assert!((level - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.03, "{level}");
    }

    #[test]
    fn aliasing_frequencies_are_attenuated() {
        let input = sine(12_000.0, 48_000, 1.0);
        let out = resample_in_blocks(&input, 48_000, 16_000, 480);
        let level = rms(&out[1_000..]);
        assert!(level < 0.02, "{level}");
    }

    #[test]
    fn passthrough_when_rates_match() {
        let input = sine(440.0, 16_000, 0.1);
        let out = resample_in_blocks(&input, 16_000, 16_000, 100);
        assert_eq!(out, input);
    }
}
