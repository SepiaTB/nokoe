//! Acoustic echo cancellation (decision D25).
//!
//! Without headphones, the mic picks up whatever plays through the speakers. Since we
//! already capture system audio, we have the exact reference of what was played: WebRTC's
//! AEC3 echo canceller (the one in Google Meet and Discord, ported to Rust in the
//! `sonora` crate) subtracts it from the mic.
//!
//! - [`EchoCanceller`] processes pairs of mic/system blocks from the same instant, in
//!   10 ms frames.
//! - [`EchoStage`] uses it on the mic thread: it receives the reference from the system
//!   thread over a channel and pairs it by position with the mic audio (both channels
//!   count samples from the start of the recording).

use std::collections::VecDeque;

use crossbeam_channel::{Receiver, TryRecvError};
use sonora::config::EchoCanceller as EchoConfig;
use sonora::{AudioProcessing, Config, StreamConfig};

use super::TARGET_SAMPLE_RATE;

/// 10 ms frames at 16 kHz.
pub const FRAME: usize = (TARGET_SAMPLE_RATE / 100) as usize;
/// If the system reference falls further behind the mic than this (the system thread
/// has stopped or is lagging), we carry on without it so delay does not build up.
const MAX_WAIT_SAMPLES: usize = TARGET_SAMPLE_RATE as usize * 3 / 2;

/// AEC3 at 16 kHz, mono. System audio is the reference ("render") and mic audio is the
/// signal to clean ("capture").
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

    /// Cleans `mic` using `system` as the reference. Both must have the same length, a
    /// multiple of one frame (160 samples).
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
                // Should not happen with correctly sized frames: the mic is left as is.
                log::warn!("Echo canceller error: {e:?}");
                o.copy_from_slice(m);
            }
        }
        out
    }
}

/// Echo cancellation on the mic thread, with the reference arriving from the system
/// thread over a channel.
pub struct EchoStage {
    aec: EchoCanceller,
    reference: Receiver<Vec<f32>>,
    reference_closed: bool,
    mic: VecDeque<f32>,
    system: VecDeque<f32>,
    /// Silence that stood in for a reference that had not arrived. If that stretch
    /// arrives later, this much of it is dropped: it was already paired.
    padded: usize,
}

impl EchoStage {
    pub fn new(reference: Receiver<Vec<f32>>) -> Self {
        Self {
            aec: EchoCanceller::new(),
            reference,
            reference_closed: false,
            mic: VecDeque::new(),
            system: VecDeque::new(),
            padded: 0,
        }
    }

    /// Adds mic audio and returns what could already be cleaned: the part that has its
    /// system reference. The rest waits for the next call.
    pub fn push(&mut self, mic: &[f32]) -> Vec<f32> {
        self.mic.extend(mic);
        self.receive();
        // Without a reference (the system has finished or is far behind), it is padded
        // with silence: in practice the mic goes through unprocessed, but is not delayed.
        let missing = self.mic.len().saturating_sub(self.system.len());
        if self.reference_closed || missing > MAX_WAIT_SAMPLES {
            let fill = if self.reference_closed {
                missing
            } else {
                missing - MAX_WAIT_SAMPLES
            };
            self.system.extend(std::iter::repeat_n(0.0, fill));
            self.padded += fill;
        }
        self.process_ready()
    }

    /// Processes whatever is left (end of the recording).
    pub fn flush(&mut self) -> Vec<f32> {
        self.receive();
        let missing = self.mic.len().saturating_sub(self.system.len());
        self.system.extend(std::iter::repeat_n(0.0, missing));
        // Pads the last frame with silence and trims the output to the original length.
        let real = self.mic.len();
        let pad = (FRAME - real % FRAME) % FRAME;
        self.mic.extend(std::iter::repeat_n(0.0, pad));
        self.system.extend(std::iter::repeat_n(0.0, pad));
        let mut out = self.process_ready();
        out.truncate(real);
        out
    }

    /// Queues the reference that has arrived. The system thread always sends the whole
    /// recording, silence included: when its device starts late or stops for a while, it
    /// fills the gap when the audio comes back. What `push` padded meanwhile is that same
    /// stretch, and keeping both would leave the reference behind the mic for good.
    fn receive(&mut self) {
        loop {
            match self.reference.try_recv() {
                Ok(block) => {
                    let late = self.padded.min(block.len());
                    self.padded -= late;
                    self.system.extend(&block[late..]);
                }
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

    /// Pseudo-random noise with some structure, so the adaptive filter has something to
    /// learn (like voice or music).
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

    /// Mic = echo (system delayed by 40 ms and attenuated) + own voice in one window.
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

        // Echo only (after 2 s of convergence): it drops a lot.
        let echo_only = 3 * rate..5 * rate;
        let reduction = db(&mic[echo_only.clone()]) - db(&clean[echo_only]);
        assert!(reduction > 15.0, "echo only drops by {reduction:.1} dB");

        // With own voice on top: it is kept almost entirely.
        let kept = db(&clean[voice.clone()]) - db(&mic[voice]);
        assert!(kept > -6.0, "own voice loses {:.1} dB", -kept);
    }

    #[test]
    fn stage_pairs_mic_and_reference_by_position() {
        let (mic, system, _) = scene(4);
        let (tx, rx) = unbounded();
        let mut stage = EchoStage::new(rx);
        let mut out = Vec::new();
        // Blocks of different sizes, with the reference arriving late.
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
        assert_eq!(&out[..n], &direct[..], "pairing by position gives the same result as processing all at once");
    }

    #[test]
    fn stage_does_not_wait_forever_without_reference() {
        let (_tx, rx) = unbounded::<Vec<f32>>();
        let mut stage = EchoStage::new(rx);
        let two_seconds = vec![0.01; TARGET_SAMPLE_RATE as usize * 2];
        let out = stage.push(&two_seconds);
        // Waits for at most 1.5 s of reference; anything earlier comes out right away.
        assert!(out.len() >= TARGET_SAMPLE_RATE as usize / 2 - FRAME, "{}", out.len());
    }

    /// Feeds the stage like `process_channel` does, 10 ms at a time: while the system
    /// device is silent nothing arrives, and when it comes back the gap arrives first, all
    /// at once. The result must be the same as with both signals complete from the start:
    /// how much the echo drops would not tell, because AEC3 also turns down what it cannot
    /// match.
    fn check_alignment(seconds: usize, silent: std::ops::Range<usize>) {
        let rate = TARGET_SAMPLE_RATE as usize;
        let n = seconds * rate;
        let silent = silent.start * rate..silent.end * rate;
        let mut system = noise(n, 1);
        system[silent.clone()].fill(0.0);
        let delay = rate * 40 / 1000;
        let mic: Vec<f32> = (0..n).map(|i| if i >= delay { 0.1 * system[i - delay] } else { 0.0 }).collect();

        let (tx, rx) = unbounded();
        let mut stage = EchoStage::new(rx);
        let mut out = Vec::new();
        let mut sent = 0;
        for start in (0..n).step_by(FRAME) {
            if !silent.contains(&start) {
                tx.send(system[sent..start + FRAME].to_vec()).unwrap();
                sent = start + FRAME;
            }
            out.extend(stage.push(&mic[start..start + FRAME]));
        }
        drop(tx);
        out.extend(stage.flush());

        let direct = EchoCanceller::new().process(&mic, &system);
        assert_eq!(out.len(), direct.len());
        let different = out.iter().zip(&direct).filter(|(a, b)| a != b).count();
        assert_eq!(different, 0, "{different} of {n} samples were paired with another moment");
    }

    /// Recording starts before anything plays: on macOS the system audio only begins to
    /// arrive with the first sound.
    #[test]
    fn a_reference_that_starts_late_stays_aligned() {
        check_alignment(8, 0..4);
    }

    /// The device stops sending audio halfway through and comes back.
    #[test]
    fn a_reference_that_comes_back_stays_aligned() {
        check_alignment(8, 2..5);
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
