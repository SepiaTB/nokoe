//! Audio levels for the UI meters.

use std::sync::atomic::{AtomicU32, Ordering};

/// RMS value of a block of samples.
pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

/// Normalized 0..1 level for the meter: logarithmic scale from -60 dBFS to 0 dBFS.
pub fn meter_level(rms: f32) -> f32 {
    if rms <= 1e-6 {
        return 0.0;
    }
    let db = 20.0 * rms.log10();
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

/// Level shared between the audio thread and the one that sends it to the UI.
/// Keeps the maximum since the last read, so short peaks are not lost.
#[derive(Default)]
pub struct SharedLevel(AtomicU32);

impl SharedLevel {
    pub fn update(&self, level: f32) {
        let bits = level.to_bits();
        // For positive values, the bit order matches the f32 order.
        self.0.fetch_max(bits, Ordering::Relaxed);
    }

    pub fn take(&self) -> f32 {
        f32::from_bits(self.0.swap(0, Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_zero() {
        assert_eq!(meter_level(rms(&[0.0; 100])), 0.0);
    }

    #[test]
    fn full_scale_is_one() {
        assert!((meter_level(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn minus_30_db_is_half() {
        let rms = 10f32.powf(-30.0 / 20.0);
        assert!((meter_level(rms) - 0.5).abs() < 1e-3);
    }

    #[test]
    fn shared_level_keeps_peak() {
        let l = SharedLevel::default();
        l.update(0.2);
        l.update(0.7);
        l.update(0.4);
        assert!((l.take() - 0.7).abs() < 1e-6);
        assert_eq!(l.take(), 0.0);
    }
}
