//! Niveles de audio para los medidores de la interfaz.

use std::sync::atomic::{AtomicU32, Ordering};

/// Valor RMS de un bloque de muestras.
pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

/// Nivel normalizado 0..1 para el medidor: escala logarítmica de -60 dBFS a 0 dBFS.
pub fn meter_level(rms: f32) -> f32 {
    if rms <= 1e-6 {
        return 0.0;
    }
    let db = 20.0 * rms.log10();
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

/// Nivel compartido entre el hilo de audio y el que lo envía a la interfaz.
/// Guarda el máximo desde la última lectura, para no perder picos cortos.
#[derive(Default)]
pub struct SharedLevel(AtomicU32);

impl SharedLevel {
    pub fn update(&self, level: f32) {
        let bits = level.to_bits();
        // Para valores positivos, el orden de los bits coincide con el de los f32.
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
