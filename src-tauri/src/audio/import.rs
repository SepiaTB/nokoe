//! Reads audio files for Import audio ("Importar audio", D39): m4a (AAC or ALAC), mp3,
//! wav, aiff, caf, flac and ogg (Vorbis), with `symphonia`, which is pure Rust. The audio
//! is mixed down to mono and resampled to 16 kHz, like live capture.
//! Imports longer than 6 hours are refused (S26, D78).

use std::path::Path;

use anyhow::{anyhow, Context, Result};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CodecParameters, Decoder, DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as DecodeError;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use super::resample::Resampler;
use super::TARGET_SAMPLE_RATE;

/// Extensions offered when picking the file.
pub const EXTENSIONS: &[&str] = &["m4a", "mp3", "wav", "aac", "flac", "ogg", "mp4", "aiff", "aif", "caf"];

/// The longest audio that can be imported (S26, D78): 6 hours. Longer files are refused
/// before they are decoded whole into memory.
pub const MAX_IMPORT_SECONDS: u64 = 6 * 3600;

/// The highest sample rate that can be imported (S26, D78): 192 kHz. The limit while
/// decoding counts samples (`MAX_IMPORT_SECONDS` at the file's rate), and a header can
/// declare up to 655,350 Hz (FLAC) with no length, so a higher rate is refused before
/// anything is decoded.
pub const MAX_IMPORT_SAMPLE_RATE: u32 = 192_000;

fn too_long() -> anyhow::Error {
    anyhow!(tr!("errors.importTooLong", hours = MAX_IMPORT_SECONDS / 3600))
}

/// How long the file says it is, in whole seconds, from its header: `n_frames` in the
/// track's time base (or at its sample rate if it has none). None if the header does not
/// say. For MP3 without a Xing header and raw AAC, symphonia estimates it from the bitrate.
fn declared_seconds(params: &CodecParameters) -> Option<u64> {
    let frames = u128::from(params.n_frames?);
    let (numer, denom) = match params.time_base {
        Some(tb) => (u128::from(tb.numer), u128::from(tb.denom)),
        None => (1, u128::from(params.sample_rate?)),
    };
    if numer == 0 || denom == 0 {
        return None;
    }
    Some(u64::try_from(frames * numer / denom).unwrap_or(u64::MAX))
}

/// An audio file opened for decoding: its first audio track and a decoder for it.
struct Opened {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    rate: u32,
    /// How long the header says it is (`declared_seconds`).
    declared_seconds: Option<u64>,
}

/// Probes the file and prepares the decoder (today's first half of `decode_mono`,
/// with the same errors).
fn open(path: &Path) -> Result<Opened> {
    let file = std::fs::File::open(path).with_context(|| tr!("errors.openFile", path = path.display()))?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(&hint, stream, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| anyhow!(tr!("errors.unknownAudioFormat", error = e)))?;
    let format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| anyhow!(tr!("errors.noAudioInFile")))?;
    let track_id = track.id;
    let rate = track
        .codec_params
        .sample_rate
        .ok_or_else(|| anyhow!(tr!("errors.noSampleRate")))?;
    if rate > MAX_IMPORT_SAMPLE_RATE {
        return Err(anyhow!(tr!("errors.importSampleRate", rate = rate)));
    }
    let declared_seconds = declared_seconds(&track.codec_params);
    let decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| anyhow!(tr!("errors.unreadableAudio", error = e)))?;

    Ok(Opened {
        format,
        decoder,
        track_id,
        rate,
        declared_seconds,
    })
}

/// Decodes every packet as mono (today's loop). Stops with `errors.importTooLong` as soon
/// as more than `max_seconds` have been decoded, whatever the header said.
fn decode_packets(opened: &mut Opened, max_seconds: u64) -> Result<Vec<f32>> {
    let max_samples = max_seconds.saturating_mul(u64::from(opened.rate));
    let mut mono = Vec::new();
    let mut buffer: Option<SampleBuffer<f32>> = None;
    loop {
        let packet = match opened.format.next_packet() {
            Ok(packet) => packet,
            Err(DecodeError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(DecodeError::ResetRequired) => break,
            Err(e) => return Err(anyhow!(tr!("errors.readAudio", error = e))),
        };
        if packet.track_id() != opened.track_id {
            continue;
        }
        let decoded = match opened.decoder.decode(&packet) {
            Ok(decoded) => decoded,
            // A damaged packet does not stop the rest from being read.
            Err(DecodeError::DecodeError(_)) => continue,
            Err(e) => return Err(anyhow!(tr!("errors.decodeAudio", error = e))),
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
        if mono.len() as u64 > max_samples {
            return Err(too_long());
        }
    }
    Ok(mono)
}

/// Decodes the file and returns it as mono, along with its sample rate. Refuses audio
/// longer than `MAX_IMPORT_SECONDS` (S26, D78).
pub fn decode_mono(path: &Path) -> Result<(Vec<f32>, u32)> {
    decode_mono_within(path, MAX_IMPORT_SECONDS)
}

/// `decode_mono` with the limit as a parameter, so the tests can use a short one.
fn decode_mono_within(path: &Path, max_seconds: u64) -> Result<(Vec<f32>, u32)> {
    let mut opened = open(path)?;
    // Before decoding anything: the header already says it is too long.
    if opened.declared_seconds.is_some_and(|s| s > max_seconds) {
        return Err(too_long());
    }
    let mono = decode_packets(&mut opened, max_seconds)?;
    if mono.is_empty() {
        return Err(anyhow!(tr!("errors.noAudioInFile")));
    }
    Ok((mono, opened.rate))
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
    fn declared_length_comes_from_the_header() {
        use symphonia::core::units::TimeBase;

        let mut params = CodecParameters::new();
        assert_eq!(declared_seconds(&params), None);

        params.n_frames = Some(7 * 3600 * 8_000);
        params.time_base = Some(TimeBase::new(1, 8_000));
        assert_eq!(declared_seconds(&params), Some(25_200));

        params.sample_rate = Some(44_100);
        params.time_base = Some(TimeBase::new(1, 1_000));
        params.n_frames = Some(3_600_000);
        assert_eq!(declared_seconds(&params), Some(3_600));

        params.time_base = None;
        params.sample_rate = Some(16_000);
        params.n_frames = Some(32_000);
        assert_eq!(declared_seconds(&params), Some(2));

        params.sample_rate = None;
        assert_eq!(declared_seconds(&params), None);

        params.time_base = Some(TimeBase { numer: 1, denom: 0 });
        assert_eq!(declared_seconds(&params), None);
    }

    fn wav_claiming(path: &Path, rate: u32, claimed_seconds: u32, real_seconds: u32) {
        let data_len = claimed_seconds * rate * 2;
        let mut wav = Vec::new();
        wav.extend(b"RIFF");
        wav.extend((36 + data_len).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes()); // PCM
        wav.extend(1u16.to_le_bytes()); // Mono
        wav.extend(rate.to_le_bytes());
        wav.extend((rate * 2).to_le_bytes()); // Bytes per second
        wav.extend(2u16.to_le_bytes()); // Bytes per frame
        wav.extend(16u16.to_le_bytes()); // Bits per sample
        wav.extend(b"data");
        wav.extend(data_len.to_le_bytes());
        wav.resize(wav.len() + (real_seconds * rate * 2) as usize, 0);
        std::fs::write(path, wav).unwrap();
    }

    #[test]
    fn a_header_over_six_hours_is_refused_before_decoding() {
        let path = temp("long-header.wav");
        wav_claiming(&path, 8_000, 7 * 3600, 1);
        assert_eq!(decode_packets(&mut open(&path).unwrap(), 1).unwrap().len(), 8_000);
        assert!(decode_mono(&path).unwrap_err().to_string().contains("longer than 6 hours"));
        assert!(decode_16k(&path).unwrap_err().to_string().contains("longer than 6 hours"));
        std::fs::remove_file(path).ok();
    }

    fn three_second_wav(path: &Path) {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(path, spec).unwrap();
        for _ in 0..24_000 {
            writer.write_sample(0i16).unwrap();
        }
        writer.finalize().unwrap();
    }

    #[test]
    fn the_limit_is_also_checked_while_decoding() {
        let path = temp("packet-limit.wav");
        three_second_wav(&path);
        let err = decode_packets(&mut open(&path).unwrap(), 2).unwrap_err();
        assert!(err.to_string().contains("longer than 6 hours"), "{err}");
        assert_eq!(decode_packets(&mut open(&path).unwrap(), 3).unwrap().len(), 24_000);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn a_file_at_the_limit_is_accepted_and_one_over_it_is_not() {
        let path = temp("duration-limit.wav");
        three_second_wav(&path);
        let (mono, rate) = decode_mono_within(&path, 3).unwrap();
        assert_eq!((mono.len(), rate), (24_000, 8_000));
        let err = decode_mono_within(&path, 2).unwrap_err();
        assert!(err.to_string().contains("longer than 6 hours"), "{err}");
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn a_sample_rate_over_192_khz_is_refused_before_decoding() {
        let path = temp("high-rate.wav");
        wav_claiming(&path, 384_000, 1, 1);
        // `open` reads only the header: it fails before a decoder is made.
        let err = open(&path).err().expect("a 384 kHz file is refused when it is opened");
        assert!(err.to_string().contains("sample rate (384000 Hz)"), "{err}");
        let err = decode_16k(&path).unwrap_err();
        assert!(err.to_string().contains("sample rate (384000 Hz)"), "{err}");

        wav_claiming(&path, MAX_IMPORT_SAMPLE_RATE, 1, 1);
        let (mono, rate) = decode_mono(&path).unwrap();
        assert_eq!((mono.len(), rate), (192_000, 192_000));
        std::fs::remove_file(path).ok();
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
        assert!(err.contains("not recognized"), "{err}");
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
