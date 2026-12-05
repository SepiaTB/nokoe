//! Cancelación de eco acústico (decisión D25).
//!
//! Sin auriculares, el micro recoge lo que suena por los altavoces. Como ya capturamos
//! el audio del sistema, tenemos la referencia exacta de lo que sonó: el cancelador de
//! eco AEC3 de WebRTC (el de Google Meet y Discord, portado a Rust en el crate
//! `sonora`) la resta del micro.
//!
//! - [`EchoCanceller`] procesa pares de bloques micro/sistema del mismo instante, en
//!   tramas de 10 ms.
//! - [`EchoStage`] lo usa en el hilo del micro: recibe la referencia del hilo del
//!   sistema por un canal y la empareja por posición con el audio del micro (los dos
//!   canales cuentan muestras desde el inicio de la grabación).

use std::collections::VecDeque;

use crossbeam_channel::{Receiver, TryRecvError};
use sonora::config::EchoCanceller as EchoConfig;
use sonora::{AudioProcessing, Config, StreamConfig};

use super::TARGET_SAMPLE_RATE;

/// Tramas de 10 ms a 16 kHz.
pub const FRAME: usize = (TARGET_SAMPLE_RATE / 100) as usize;
/// Si la referencia del sistema va más de esto por detrás del micro (el hilo del
/// sistema se ha parado o va con retraso), se sigue sin ella para no acumular retraso.
const MAX_WAIT_SAMPLES: usize = TARGET_SAMPLE_RATE as usize * 3 / 2;

/// AEC3 a 16 kHz, mono. El audio del sistema es la referencia («render») y el del
/// micro, la señal a limpiar («capture»).
pub struct EchoCanceller {
    apm: AudioProcessing,
    render_out: Vec<f32>,
}

impl Default for EchoCanceller {
    fn default() -> Self {
        Self::new()
    }
}

impl EchoCanceller {
    pub fn new() -> Self {
        let stream = StreamConfig::new(TARGET_SAMPLE_RATE, 1);
        let apm = AudioProcessing::builder()
            .config(Config {
                echo_canceller: Some(EchoConfig::default()),
                ..Default::default()
            })
            .capture_config(stream)
            .render_config(stream)
            .build();
        Self {
            apm,
            render_out: vec![0.0; FRAME],
        }
    }

    /// Limpia `mic` usando `system` como referencia. Los dos deben tener la misma
    /// longitud, múltiplo de una trama (160 muestras).
    pub fn process(&mut self, mic: &[f32], system: &[f32]) -> Vec<f32> {
        debug_assert_eq!(mic.len(), system.len());
        debug_assert_eq!(mic.len() % FRAME, 0);
        let mut out = vec![0.0; mic.len()];
        for ((m, s), o) in mic
            .chunks_exact(FRAME)
            .zip(system.chunks_exact(FRAME))
            .zip(out.chunks_exact_mut(FRAME))
        {
            let ok = self
                .apm
                .process_render_f32(&[s], &mut [&mut self.render_out])
                .and_then(|_| self.apm.process_capture_f32(&[m], &mut [o]));
            if let Err(e) = ok {
                // No debería pasar con tramas del tamaño correcto: se deja el micro tal cual.
                log::warn!("Error del cancelador de eco: {e:?}");
                o.copy_from_slice(m);
            }
        }
        out
    }
}

/// Cancelación de eco en el hilo del micro, con la referencia llegando del hilo del
/// sistema por un canal.
pub struct EchoStage {
    aec: EchoCanceller,
    reference: Receiver<Vec<f32>>,
    reference_closed: bool,
    mic: VecDeque<f32>,
    system: VecDeque<f32>,
}

impl EchoStage {
    pub fn new(reference: Receiver<Vec<f32>>) -> Self {
        Self {
            aec: EchoCanceller::new(),
            reference,
            reference_closed: false,
            mic: VecDeque::new(),
            system: VecDeque::new(),
        }
    }

    /// Añade audio del micro y devuelve el que ya se ha podido limpiar: el que tiene su
    /// referencia del sistema. El resto espera a la siguiente llamada.
    pub fn push(&mut self, mic: &[f32]) -> Vec<f32> {
        self.mic.extend(mic);
        self.receive();
        // Sin referencia (el sistema terminó o va muy por detrás), se rellena con
        // silencio: el micro sale sin procesar en la práctica, pero no se retrasa.
        let missing = self.mic.len().saturating_sub(self.system.len());
        if self.reference_closed || missing > MAX_WAIT_SAMPLES {
            let fill = if self.reference_closed {
                missing
            } else {
                missing - MAX_WAIT_SAMPLES
            };
            self.system.extend(std::iter::repeat_n(0.0, fill));
        }
        self.process_ready()
    }

    /// Procesa todo lo que quede (fin de la grabación).
    pub fn flush(&mut self) -> Vec<f32> {
        self.receive();
        let missing = self.mic.len().saturating_sub(self.system.len());
        self.system.extend(std::iter::repeat_n(0.0, missing));
        // Completa la última trama con silencio y recorta la salida a lo que había.
        let real = self.mic.len();
        let pad = (FRAME - real % FRAME) % FRAME;
        self.mic.extend(std::iter::repeat_n(0.0, pad));
        self.system.extend(std::iter::repeat_n(0.0, pad));
        let mut out = self.process_ready();
        out.truncate(real);
        out
    }

    fn receive(&mut self) {
        loop {
            match self.reference.try_recv() {
                Ok(block) => self.system.extend(block),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.reference_closed = true;
                    break;
                }
            }
        }
    }

    fn process_ready(&mut self) -> Vec<f32> {
        let n = self.mic.len().min(self.system.len()) / FRAME * FRAME;
        if n == 0 {
            return Vec::new();
        }
        let mic: Vec<f32> = self.mic.drain(..n).collect();
        let system: Vec<f32> = self.system.drain(..n).collect();
        self.aec.process(&mic, &system)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::unbounded;

    fn db(x: &[f32]) -> f32 {
        let p = x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32;
        10.0 * (p + 1e-12).log10()
    }

    /// Ruido pseudoaleatorio con algo de estructura, para que el filtro adaptativo
    /// tenga algo que aprender (como la voz o la música).
    fn noise(len: usize, seed: u32) -> Vec<f32> {
        let mut state = seed;
        let mut prev = 0.0;
        (0..len)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let white = (state >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
                prev = 0.7 * prev + 0.3 * white;
                prev
            })
            .collect()
    }

    /// Micro = eco (sistema retrasado 40 ms y atenuado) + voz propia en una ventana.
    fn scene(seconds: usize) -> (Vec<f32>, Vec<f32>, std::ops::Range<usize>) {
        let rate = TARGET_SAMPLE_RATE as usize;
        let n = seconds * rate;
        let system = noise(n, 1);
        let delay = rate * 40 / 1000;
        let voice_range = 5 * rate..6 * rate;
        let voice = noise(n, 99);
        let mic = (0..n)
            .map(|i| {
                let echo = if i >= delay { 0.1 * system[i - delay] } else { 0.0 };
                let own = if voice_range.contains(&i) { 0.3 * voice[i] } else { 0.0 };
                echo + own
            })
            .collect();
        (mic, system, voice_range)
    }

    #[test]
    fn removes_echo_and_keeps_own_voice() {
        let (mic, system, voice) = scene(8);
        let rate = TARGET_SAMPLE_RATE as usize;
        let n = mic.len() / FRAME * FRAME;
        let clean = EchoCanceller::new().process(&mic[..n], &system[..n]);

        // Solo eco (después de 2 s de convergencia): baja mucho.
        let echo_only = 3 * rate..5 * rate;
        let reduction = db(&mic[echo_only.clone()]) - db(&clean[echo_only]);
        assert!(reduction > 15.0, "el eco solo baja {reduction:.1} dB");

        // Con voz propia encima: se conserva casi entera.
        let kept = db(&clean[voice.clone()]) - db(&mic[voice]);
        assert!(kept > -6.0, "la voz propia pierde {:.1} dB", -kept);
    }

    #[test]
    fn stage_pairs_mic_and_reference_by_position() {
        let (mic, system, _) = scene(4);
        let (tx, rx) = unbounded();
        let mut stage = EchoStage::new(rx);
        let mut out = Vec::new();
        // Bloques de tamaños distintos y la referencia llegando con retraso.
        let mut sent = 0;
        for chunk in mic.chunks(441) {
            out.extend(stage.push(chunk));
            let target = (out.len() + chunk.len() + 1_000).min(system.len());
            if target > sent {
                tx.send(system[sent..target].to_vec()).unwrap();
                sent = target;
            }
        }
        drop(tx);
        out.extend(stage.flush());
        assert_eq!(out.len(), mic.len());

        let n = mic.len() / FRAME * FRAME;
        let direct = EchoCanceller::new().process(&mic[..n], &system[..n]);
        assert_eq!(&out[..n], &direct[..], "emparejar por posición da lo mismo que procesar de golpe");
    }

    #[test]
    fn stage_does_not_wait_forever_without_reference() {
        let (_tx, rx) = unbounded::<Vec<f32>>();
        let mut stage = EchoStage::new(rx);
        let two_seconds = vec![0.01; TARGET_SAMPLE_RATE as usize * 2];
        let out = stage.push(&two_seconds);
        // Espera como mucho 1,5 s de referencia; lo anterior sale ya.
        assert!(out.len() >= TARGET_SAMPLE_RATE as usize / 2 - FRAME, "{}", out.len());
    }

    #[test]
    fn closed_reference_lets_everything_through() {
        let (tx, rx) = unbounded::<Vec<f32>>();
        drop(tx);
        let mut stage = EchoStage::new(rx);
        let audio = vec![0.01; 1_000];
        let mut out = stage.push(&audio);
        out.extend(stage.flush());
        assert_eq!(out.len(), audio.len());
    }
}
