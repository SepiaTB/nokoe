//! Grabación de seguridad en WAV (mono, 16 bits).
//!
//! Se actualiza la cabecera cada pocos segundos, así que si la app se cierra de golpe
//! el fichero sigue siendo legible hasta el último volcado.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use anyhow::{Context, Result};
use hound::{SampleFormat, WavSpec, WavWriter};

pub struct WavRecorder {
    writer: WavWriter<BufWriter<File>>,
    since_flush: usize,
    flush_every: usize,
}

impl WavRecorder {
    pub fn create(path: &Path, sample_rate: u32) -> Result<Self> {
        let spec = WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let writer = WavWriter::create(path, spec)
            .with_context(|| format!("No se pudo crear {}", path.display()))?;
        Ok(Self {
            writer,
            since_flush: 0,
            // Volcado cada ~5 segundos.
            flush_every: sample_rate as usize * 5,
        })
    }

    pub fn write(&mut self, samples: &[f32]) -> Result<()> {
        for &s in samples {
            let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
            self.writer.write_sample(v)?;
        }
        self.since_flush += samples.len();
        if self.since_flush >= self.flush_every {
            self.writer.flush()?;
            self.since_flush = 0;
        }
        Ok(())
    }

    pub fn finalize(self) -> Result<()> {
        self.writer.finalize()?;
        Ok(())
    }
}

/// Lee un WAV mono y lo devuelve como `f32` en [-1, 1] junto con su frecuencia.
pub fn read_mono(path: &Path) -> Result<(Vec<f32>, u32)> {
    let mut reader =
        hound::WavReader::open(path).with_context(|| format!("No se pudo abrir {}", path.display()))?;
    let spec = reader.spec();
    let channels = spec.channels as usize;
    let interleaved: Vec<f32> = match spec.sample_format {
        SampleFormat::Float => reader.samples::<f32>().collect::<Result<_, _>>()?,
        SampleFormat::Int => {
            let max = (1i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| v as f32 / max))
                .collect::<Result<_, _>>()?
        }
    };
    let mono = if channels <= 1 {
        interleaved
    } else {
        interleaved
            .chunks_exact(channels)
            .map(|f| f.iter().sum::<f32>() / channels as f32)
            .collect()
    };
    Ok((mono, spec.sample_rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let dir = std::env::temp_dir().join(format!("mn-wav-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.wav");
        let samples: Vec<f32> = (0..16_000).map(|i| ((i as f32) * 0.01).sin() * 0.5).collect();

        let mut rec = WavRecorder::create(&path, 16_000).unwrap();
        rec.write(&samples[..8_000]).unwrap();
        rec.write(&samples[8_000..]).unwrap();
        rec.finalize().unwrap();

        let (read, rate) = read_mono(&path).unwrap();
        assert_eq!(rate, 16_000);
        assert_eq!(read.len(), samples.len());
        assert!(read.iter().zip(&samples).all(|(a, b)| (a - b).abs() < 1e-3));
        std::fs::remove_dir_all(&dir).ok();
    }
}
