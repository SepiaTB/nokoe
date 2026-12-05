//! Audio capture with `cpal`.
//!
//! - Microphone: input stream on the default input device.
//! - System: input stream on the default *output* device. On macOS (14.6+), cpal handles
//!   this by creating a Core Audio process tap and a private aggregate device, so we
//!   receive whatever plays through the speakers. It requires the "System Audio
//!   Recording" permission; if it is denied, silent buffers arrive with no error.
//!
//! Each callback converts to mono `f32` and sends the chunk over a channel. The heavy
//! processing happens on other threads.

use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_channel::Sender;
use serde::Serialize;

use super::Channel;

/// Mono audio chunk at the device's native sample rate.
pub type RawChunk = Vec<f32>;

/// Details of an open source, to show in the UI and to configure resampling.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceInfo {
    pub channel: Channel,
    pub sample_rate: u32,
    pub device_name: String,
}

/// An audio source that is capturing. Dropping it (`drop`) stops the capture.
pub struct OpenedSource {
    pub info: SourceInfo,
    _stream: Stream,
}

fn name_of(device: &cpal::Device) -> String {
    device.description().map(|d| d.name().to_string()).unwrap_or_else(|_| "desconocido".to_string())
}

/// A microphone the user can choose in Settings.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Microphone {
    pub name: String,
    /// The system's default input right now.
    pub is_default: bool,
}

/// The input devices, by name, with the system's default marked.
pub fn microphones() -> Vec<Microphone> {
    let host = cpal::default_host();
    let default = host.default_input_device().map(|d| name_of(&d));
    let mut list: Vec<Microphone> = host
        .input_devices()
        .map(|devices| devices.map(|d| name_of(&d)).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|name| Microphone { is_default: Some(&name) == default.as_ref(), name })
        .collect();
    list.dedup_by(|a, b| a.name == b.name);
    list
}

/// Which of `names` to open for the microphone: the preferred one if it is there,
/// else none (the system's default).
pub fn pick_device(names: &[String], preferred: &str) -> Option<usize> {
    let preferred = preferred.trim();
    if preferred.is_empty() {
        return None;
    }
    names.iter().position(|n| n == preferred)
}

/// The microphone to open: the one chosen in Settings if it is connected, otherwise
/// the system's default (logged, so a missing one can be told apart).
fn input_device(host: &cpal::Host, preferred: &str) -> Result<cpal::Device> {
    if !preferred.trim().is_empty() {
        let devices: Vec<cpal::Device> = host.input_devices().map(|d| d.collect()).unwrap_or_default();
        let names: Vec<String> = devices.iter().map(name_of).collect();
        match pick_device(&names, preferred) {
            Some(i) => return Ok(devices.into_iter().nth(i).expect("index from the same list")),
            None => log::warn!("Microphone \"{preferred}\" is not connected: using the system's default"),
        }
    }
    host.default_input_device().ok_or_else(|| anyhow!(tr!("errors.noMicrophone")))
}

/// Opens the audio source for `channel` and starts capturing. For the microphone,
/// `microphone` is the device chosen in Settings (empty: the system's default).
///
/// `on_error` receives the stream's asynchronous errors (device disconnected, etc.).
pub fn open_source(
    channel: Channel,
    microphone: &str,
    tx: Sender<RawChunk>,
    on_error: impl Fn(String) + Send + 'static,
) -> Result<OpenedSource> {
    let host = cpal::default_host();
    let device = match channel {
        Channel::Mic => input_device(&host, microphone)?,
        Channel::System => host
            .default_output_device()
            .ok_or_else(|| anyhow!(tr!("errors.noOutputDevice")))?,
    };

    let device_name = name_of(&device);

    let supported = match channel {
        Channel::Mic => device.default_input_config(),
        Channel::System => device.default_output_config(),
    }
    .with_context(|| tr!("errors.deviceConfig", device = device_name))?;

    let config: StreamConfig = supported.config();
    let channels = config.channels as usize;
    let sample_rate = config.sample_rate;
    let err_fn = move |e: cpal::Error| on_error(e.to_string());

    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, config, channels, tx, err_fn)?,
        SampleFormat::I16 => build::<i16>(&device, config, channels, tx, err_fn)?,
        SampleFormat::I32 => build::<i32>(&device, config, channels, tx, err_fn)?,
        SampleFormat::U16 => build::<u16>(&device, config, channels, tx, err_fn)?,
        other => return Err(anyhow!(tr!("errors.sampleFormat", format = format!("{other:?}")))),
    };

    stream
        .play()
        .with_context(|| tr!("errors.captureStart", device = device_name))?;

    log::info!(
        "{} capture started: \"{}\" at {} Hz, {} channels",
        channel.as_str(),
        device_name,
        sample_rate,
        channels
    );

    Ok(OpenedSource {
        info: SourceInfo {
            channel,
            sample_rate,
            device_name,
        },
        _stream: stream,
    })
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    channels: usize,
    tx: Sender<RawChunk>,
    err_fn: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<Stream>
where
    T: SizedSample + Send + 'static,
    f32: FromSample<T>,
{
    let stream = device.build_input_stream::<T, _, _>(
        config,
        move |data: &[T], _| {
            // If the receiver no longer exists (recording stopped), the chunk is dropped.
            let _ = tx.send(to_mono(data, channels));
        },
        err_fn,
        None,
    )?;
    Ok(stream)
}

/// Converts interleaved audio with `channels` channels to mono by averaging.
pub fn to_mono<T>(data: &[T], channels: usize) -> Vec<f32>
where
    T: Sample,
    f32: FromSample<T>,
{
    if channels <= 1 {
        return data.iter().map(|s| s.to_sample::<f32>()).collect();
    }
    data.chunks_exact(channels)
        .map(|frame| frame.iter().map(|s| s.to_sample::<f32>()).sum::<f32>() / channels as f32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_microphone_is_found_by_name() {
        let names = vec!["MacBook Pro Microphone".to_string(), "AirPods Pro".to_string()];
        assert_eq!(pick_device(&names, "AirPods Pro"), Some(1));
        assert_eq!(pick_device(&names, " AirPods Pro "), Some(1));
        // Not connected, or nothing chosen: the system's default.
        assert_eq!(pick_device(&names, "Jabra Evolve"), None);
        assert_eq!(pick_device(&names, ""), None);
    }

    #[test]
    fn mono_passthrough() {
        let data = [0.1f32, -0.2, 0.3];
        assert_eq!(to_mono(&data, 1), vec![0.1, -0.2, 0.3]);
    }

    #[test]
    fn stereo_is_averaged() {
        let data = [1.0f32, 0.0, 0.5, 0.5, -1.0, 1.0];
        assert_eq!(to_mono(&data, 2), vec![0.5, 0.5, 0.0]);
    }

    #[test]
    fn i16_is_normalized() {
        let data = [i16::MAX, i16::MAX];
        let mono = to_mono(&data, 2);
        assert!((mono[0] - 1.0).abs() < 1e-3);
    }
}
