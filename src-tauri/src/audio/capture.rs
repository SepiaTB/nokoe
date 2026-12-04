//! Captura de audio con `cpal`.
//!
//! - Micrófono: stream de entrada sobre el dispositivo de entrada por defecto.
//! - Sistema: stream de entrada sobre el dispositivo de *salida* por defecto. En macOS
//!   (14.6+), cpal lo resuelve creando un Core Audio process tap y un dispositivo
//!   agregado privado, de modo que recibimos lo que suena por los altavoces.
//!   Requiere el permiso «Grabación de audio del sistema»; si se deniega, llegan
//!   buffers de silencio sin error.
//!
//! Cada callback convierte a mono `f32` y envía el fragmento por un canal. El
//! procesamiento pesado ocurre en otros hilos.

use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig};
use crossbeam_channel::Sender;
use serde::Serialize;

use super::Channel;

/// Fragmento de audio mono a la frecuencia nativa del dispositivo.
pub type RawChunk = Vec<f32>;

/// Datos de una fuente abierta, para mostrar en la interfaz y configurar el remuestreo.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceInfo {
    pub channel: Channel,
    pub sample_rate: u32,
    pub device_name: String,
}

/// Una fuente de audio capturando. Al soltarla (`drop`) se detiene la captura.
pub struct OpenedSource {
    pub info: SourceInfo,
    _stream: Stream,
}

/// Abre la fuente de audio de `channel` y empieza a capturar.
///
/// `on_error` recibe los errores asíncronos del stream (desconexión del dispositivo, etc.).
pub fn open_source(
    channel: Channel,
    tx: Sender<RawChunk>,
    on_error: impl Fn(String) + Send + 'static,
) -> Result<OpenedSource> {
    let host = cpal::default_host();
    let device = match channel {
        Channel::Mic => host
            .default_input_device()
            .ok_or_else(|| anyhow!("No hay ningún micrófono disponible"))?,
        Channel::System => host
            .default_output_device()
            .ok_or_else(|| anyhow!("No hay ningún dispositivo de salida de audio"))?,
    };

    let device_name = device
        .description()
        .map(|d| d.name().to_string())
        .unwrap_or_else(|_| "desconocido".to_string());

    let supported = match channel {
        Channel::Mic => device.default_input_config(),
        Channel::System => device.default_output_config(),
    }
    .with_context(|| format!("No se pudo leer la configuración de «{device_name}»"))?;

    let config: StreamConfig = supported.config();
    let channels = config.channels as usize;
    let sample_rate = config.sample_rate;
    let err_fn = move |e: cpal::Error| on_error(e.to_string());

    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, config, channels, tx, err_fn)?,
        SampleFormat::I16 => build::<i16>(&device, config, channels, tx, err_fn)?,
        SampleFormat::I32 => build::<i32>(&device, config, channels, tx, err_fn)?,
        SampleFormat::U16 => build::<u16>(&device, config, channels, tx, err_fn)?,
        other => return Err(anyhow!("Formato de muestra no soportado: {other:?}")),
    };

    stream
        .play()
        .with_context(|| format!("No se pudo iniciar la captura de «{device_name}»"))?;

    log::info!(
        "Captura {} iniciada: «{}» a {} Hz, {} canales",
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
            // Si el receptor ya no existe (grabación parada) simplemente se descarta.
            let _ = tx.send(to_mono(data, channels));
        },
        err_fn,
        None,
    )?;
    Ok(stream)
}

/// Convierte audio entrelazado de `channels` canales a mono promediando.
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
