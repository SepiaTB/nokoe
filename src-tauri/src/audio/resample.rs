//! Streaming resampling to 16 kHz.
//!
//! FIR low-pass filter (Blackman-windowed sinc) at the input rate to avoid aliasing,
//! followed by linear interpolation at the output positions. It is simple, has no
//! dependencies and is more than enough for speech.

/// Number of filter coefficients (odd so it is symmetric).
const TAPS: usize = 127;

pub struct Resampler {
    /// Input samples per output sample.
    step: f64,
    /// `true` if the input is already at the output rate.
    passthrough: bool,
    taps: Vec<f32>,
    /// Last `TAPS - 1` input samples from the previous block.
    history: Vec<f32>,
    /// Already filtered samples waiting to be interpolated.
    filtered: Vec<f32>,
    /// Fractional position of the next output sample within `filtered`.
    pos: f64,
}

impl Resampler {
    pub fn new(input_rate: u32, output_rate: u32) -> Self {
        let passthrough = input_rate == output_rate;
        let step = input_rate as f64 / output_rate as f64;
        // Cutoff at 90% of the output Nyquist frequency (7.2 kHz for 16 kHz).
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

    /// Processes an input block and returns the available output samples.
    pub fn process(&mut self, input: &[f32]) -> Vec<f32> {
        if self.passthrough {
            return input.to_vec();
        }
        if input.is_empty() {
            return Vec::new();
        }

        // 1. Low-pass filter over history + input.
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

        // 2. Linear interpolation at the output positions.
        let mut out = Vec::with_capacity((input.len() as f64 / self.step) as usize + 1);
        while self.pos + 1.0 < self.filtered.len() as f64 {
            let idx = self.pos.floor() as usize;
            let frac = (self.pos - idx as f64) as f32;
            out.push(self.filtered[idx] * (1.0 - frac) + self.filtered[idx + 1] * frac);
            self.pos += self.step;
        }

        // 3. Drops what has already been consumed.
        let consumed = (self.pos.floor() as usize).min(self.filtered.len());
        self.filtered.drain(..consumed);
        self.pos -= consumed as f64;
        out
    }
}

/// Coefficients of a Blackman-windowed sinc low-pass filter, normalized to unity gain.
/// `cutoff` is the cutoff frequency relative to the sample rate (0..0.5).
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
        // Skips the filter warm-up.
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
