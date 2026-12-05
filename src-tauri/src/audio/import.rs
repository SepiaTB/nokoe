//! Reads audio files for Import audio ("Importar audio", D39): m4a (AAC or ALAC), mp3,
//! wav, aiff, caf, flac and ogg (Vorbis), with `symphonia`, which is pure Rust. The audio
//! is mixed down to mono and resampled to 16 kHz, like live capture.

use std::path::Path;

use anyhow::{anyhow, Context, Result};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as DecodeError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use super::resample::Resampler;
use super::TARGET_SAMPLE_RATE;

/// Extensions offered when picking the file.
pub const EXTENSIONS: &[&str] = &["m4a", "mp3", "wav", "aac", "flac", "ogg", "mp4", "aiff", "aif", "caf"];

/// Decodes the file and returns it as mono, along with its sample rate.
pub fn decode_mono(path: &Path) -> Result<(Vec<f32>, u32)> {
    let file = std::fs::File::open(path).with_context(|| format!("No se pudo abrir {}", path.display()))?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(&hint, stream, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| anyhow!("Formato de audio no reconocido: {e}"))?;
    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| anyhow!("El fichero no tiene audio"))?;
    let track_id = track.id;
    let rate = track
        .codec_params
        .sample_rate
        .ok_or_else(|| anyhow!("El fichero no indica su frecuencia de muestreo"))?;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| anyhow!("Este tipo de audio no se puede leer: {e}"))?;

    let mut mono = Vec::new();
    let mut buffer: Option<SampleBuffer<f32>> = None;
    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(DecodeError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(DecodeError::ResetRequired) => break,
            Err(e) => return Err(anyhow!("Error al leer el audio: {e}")),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            // A damaged packet does not stop the rest from being read.
            Err(DecodeError::DecodeError(_)) => continue,
            Err(e) => return Err(anyhow!("Error al decodificar el audio: {e}")),
        };
        let spec = *decoded.spec();
        let channels = spec.channels.count().max(1);
        let frames = decoded.capacity() as u64;
        if buffer.as_ref().is_none_or(|b| (b.capacity() as u64) < frames * channels as u64) {
            buffer = Some(SampleBuffer::new(frames, spec));
        }
        let buffer = buffer.as_mut().expect("just created");
        buffer.copy_interleaved_ref(decoded);
        mono.extend(
            buffer
                .samples()
                .chunks(channels)
                .map(|frame| frame.iter().sum::<f32>() / channels as f32),
        );
    }
    if mono.is_empty() {
        return Err(anyhow!("El fichero no tiene audio"));
    }
    Ok((mono, rate))
}

/// Decodes the file as mono at 16 kHz, ready for the VAD and the engine.
pub fn decode_16k(path: &Path) -> Result<Vec<f32>> {
    let (mono, rate) = decode_mono(path)?;
    if rate == TARGET_SAMPLE_RATE {
        return Ok(mono);
    }
    let mut resampler = Resampler::new(rate, TARGET_SAMPLE_RATE);
    Ok(resampler.process(&mono))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("mn-import-{}-{name}", std::process::id()))
    }

    #[test]
    fn wav_stereo_44k_becomes_mono_16k() {
        let path = temp("stereo.wav");
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 44_100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for i in 0..44_100 {
            let s = (0.3 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 44_100.0).sin() * i16::MAX as f32) as i16;
            writer.write_sample(s).unwrap();
            writer.write_sample(0i16).unwrap();
        }
        writer.finalize().unwrap();

        let (mono, rate) = decode_mono(&path).unwrap();
        assert_eq!((mono.len(), rate), (44_100, 44_100));
        // One channel with a tone and the other silent: the mix ends up at half level.
        let peak = mono.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!((0.13..0.17).contains(&peak), "{peak}");

        let audio = decode_16k(&path).unwrap();
        assert!((15_800..=16_200).contains(&audio.len()), "{}", audio.len());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn not_audio_is_a_clear_error() {
        let path = temp("text.m4a");
        std::fs::write(&path, b"this is not audio").unwrap();
        let err = decode_mono(&path).unwrap_err().to_string();
        assert!(err.contains("no reconocido"), "{err}");
        std::fs::remove_file(path).ok();
    }

    /// AIFF, the format produced by `say` on macOS.
    #[cfg(target_os = "macos")]
    #[test]
    fn aiff_from_macos_is_decoded() {
        let aiff = temp("voice2.aiff");
        let ok = std::process::Command::new("say").args(["-o"]).arg(&aiff).arg("Hola").status();
        if !ok.map(|s| s.success()).unwrap_or(false) {
            return;
        }
        let audio = decode_16k(&aiff).unwrap();
        assert!(audio.len() > 4_000 && audio.iter().any(|s| s.abs() > 0.01));
        std::fs::remove_file(aiff).ok();
    }

    /// A voice memo like the iPhone ones (AAC in m4a), created with the macOS tools.
    #[cfg(target_os = "macos")]
    #[test]
    fn m4a_from_macos_is_decoded() {
        let aiff = temp("voice.aiff");
        let m4a = temp("voice.m4a");
        let say = std::process::Command::new("say").args(["-o"]).arg(&aiff).arg("Hola a todos").status();
        if !say.map(|s| s.success()).unwrap_or(false) {
            return;
        }
        let ok = std::process::Command::new("afconvert")
            .args(["-f", "m4af", "-d", "aac"])
            .arg(&aiff)
            .arg(&m4a)
            .status()
            .unwrap()
            .success();
        assert!(ok);
        let audio = decode_16k(&m4a).unwrap();
        assert!(audio.len() > 8_000, "{}", audio.len());
        assert!(audio.iter().any(|s| s.abs() > 0.01));
        std::fs::remove_file(aiff).ok();
        std::fs::remove_file(m4a).ok();
    }
}
