//! Hilo de transcripción.
//!
//! Un único hilo es dueño del motor (el modelo se carga una vez y se reutiliza entre
//! grabaciones). Recibe trabajos de los dos canales y responde por el canal que trae
//! cada trabajo.
//!
//! Los borradores son prescindibles: si en la cola hay un trabajo más reciente de la
//! misma frase, el borrador antiguo se descarta. Así el hilo nunca se queda atrás.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

use crossbeam_channel::{unbounded, Receiver, Sender};

use super::SpeechEngine;
use crate::audio::Channel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Draft,
    Final,
}

pub struct Job {
    pub channel: Channel,
    pub seq: u64,
    pub kind: JobKind,
    pub start_ms: u64,
    pub end_ms: u64,
    pub samples: Vec<f32>,
    pub reply: Sender<Transcribed>,
}

#[derive(Debug, Clone)]
pub struct Transcribed {
    pub channel: Channel,
    pub seq: u64,
    pub kind: JobKind,
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    /// El motor falló con esta frase (solo en las finales; los borradores se ignoran).
    pub error: Option<String>,
}

enum Msg {
    Job(Job),
    Shutdown,
}

#[derive(Default)]
struct Counters {
    finals: AtomicU64,
    drafts: AtomicU64,
    dropped_drafts: AtomicU64,
    busy_ms: AtomicU64,
    audio_ms: AtomicU64,
}

/// Trabajo acumulado del motor desde que se cargó. Para una grabación, se resta el
/// valor del principio al del final (`since`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EngineStats {
    pub finals: u64,
    pub drafts: u64,
    /// Borradores descartados porque llegó uno más reciente de la misma frase.
    pub dropped_drafts: u64,
    /// Tiempo de cálculo del motor.
    pub busy_ms: u64,
    /// Audio transcrito (finales y borradores).
    pub audio_ms: u64,
}

impl EngineStats {
    pub fn since(&self, before: &EngineStats) -> EngineStats {
        EngineStats {
            finals: self.finals.saturating_sub(before.finals),
            drafts: self.drafts.saturating_sub(before.drafts),
            dropped_drafts: self.dropped_drafts.saturating_sub(before.dropped_drafts),
            busy_ms: self.busy_ms.saturating_sub(before.busy_ms),
            audio_ms: self.audio_ms.saturating_sub(before.audio_ms),
        }
    }
}

/// Acceso al hilo de transcripción. Se puede clonar.
#[derive(Clone)]
pub struct EngineHandle {
    tx: Sender<Msg>,
    pub engine_name: &'static str,
    counters: Arc<Counters>,
}

impl EngineHandle {
    pub fn submit(&self, job: Job) {
        let _ = self.tx.send(Msg::Job(job));
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(Msg::Shutdown);
    }

    pub fn stats(&self) -> EngineStats {
        let c = &self.counters;
        EngineStats {
            finals: c.finals.load(Ordering::Relaxed),
            drafts: c.drafts.load(Ordering::Relaxed),
            dropped_drafts: c.dropped_drafts.load(Ordering::Relaxed),
            busy_ms: c.busy_ms.load(Ordering::Relaxed),
            audio_ms: c.audio_ms.load(Ordering::Relaxed),
        }
    }
}

/// Arranca el hilo con un motor ya cargado.
pub fn spawn(engine: Box<dyn SpeechEngine>) -> (EngineHandle, JoinHandle<()>) {
    let (tx, rx) = unbounded();
    let engine_name = engine.name();
    let counters = Arc::new(Counters::default());
    let thread_counters = counters.clone();
    let handle = std::thread::Builder::new()
        .name("transcripcion".into())
        .spawn(move || run(engine, rx, thread_counters))
        .expect("no se pudo crear el hilo de transcripción");
    (
        EngineHandle {
            tx,
            engine_name,
            counters,
        },
        handle,
    )
}

fn run(mut engine: Box<dyn SpeechEngine>, rx: Receiver<Msg>, counters: Arc<Counters>) {
    while let Ok(first) = rx.recv() {
        let mut batch = vec![first];
        batch.extend(rx.try_iter());

        let mut shutdown = false;
        let mut jobs = Vec::with_capacity(batch.len());
        for msg in batch {
            match msg {
                Msg::Job(job) => jobs.push(job),
                Msg::Shutdown => shutdown = true,
            }
        }

        let received = jobs.len();
        let jobs = coalesce(jobs);
        counters
            .dropped_drafts
            .fetch_add((received - jobs.len()) as u64, Ordering::Relaxed);
        for job in jobs {
            let started = Instant::now();
            let text = match engine.transcribe(&job.samples) {
                Ok(t) => t,
                Err(e) => {
                    log::error!("Fallo del motor de transcripción: {e}");
                    // Las finales se avisan, para que la interfaz lo diga.
                    if job.kind == JobKind::Final {
                        let _ = job.reply.send(Transcribed {
                            channel: job.channel,
                            seq: job.seq,
                            kind: job.kind,
                            start_ms: job.start_ms,
                            end_ms: job.end_ms,
                            text: String::new(),
                            error: Some(e.to_string()),
                        });
                    }
                    continue;
                }
            };
            let audio_ms = job.end_ms.saturating_sub(job.start_ms);
            let busy_ms = started.elapsed().as_millis() as u64;
            counters.busy_ms.fetch_add(busy_ms, Ordering::Relaxed);
            counters.audio_ms.fetch_add(audio_ms, Ordering::Relaxed);
            match job.kind {
                JobKind::Final => counters.finals.fetch_add(1, Ordering::Relaxed),
                JobKind::Draft => counters.drafts.fetch_add(1, Ordering::Relaxed),
            };
            log::debug!(
                "{:?} {} #{} ({} ms de audio) transcrito en {} ms",
                job.kind,
                job.channel.as_str(),
                job.seq,
                audio_ms,
                busy_ms
            );
            let _ = job.reply.send(Transcribed {
                channel: job.channel,
                seq: job.seq,
                kind: job.kind,
                start_ms: job.start_ms,
                end_ms: job.end_ms,
                text,
                error: None,
            });
        }

        if shutdown {
            break;
        }
    }
    log::info!("Hilo de transcripción terminado");
}

/// Descarta los borradores que ya tienen un trabajo más reciente de la misma frase
/// y procesa primero los finales, que son los que se guardan.
fn coalesce(jobs: Vec<Job>) -> Vec<Job> {
    let mut seen: HashSet<(Channel, u64)> = HashSet::new();
    let mut kept: Vec<Job> = Vec::with_capacity(jobs.len());
    for job in jobs.into_iter().rev() {
        let key = (job.channel, job.seq);
        match job.kind {
            JobKind::Final => {
                seen.insert(key);
                kept.push(job);
            }
            JobKind::Draft => {
                if seen.insert(key) {
                    kept.push(job);
                }
            }
        }
    }
    kept.reverse();
    kept.sort_by_key(|j| match j.kind {
        JobKind::Final => 0,
        JobKind::Draft => 1,
    });
    kept
}

#[cfg(test)]
mod stats_tests {
    use super::*;

    #[test]
    fn stats_since_subtracts_the_start() {
        let before = EngineStats { finals: 1, drafts: 5, dropped_drafts: 2, busy_ms: 100, audio_ms: 1_000 };
        let after = EngineStats { finals: 4, drafts: 9, dropped_drafts: 3, busy_ms: 400, audio_ms: 5_000 };
        assert_eq!(
            after.since(&before),
            EngineStats { finals: 3, drafts: 4, dropped_drafts: 1, busy_ms: 300, audio_ms: 4_000 }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    struct FakeEngine;

    impl SpeechEngine for FakeEngine {
        fn name(&self) -> &'static str {
            "fake"
        }
        fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
            Ok(format!("{} muestras", samples.len()))
        }
    }

    fn job(channel: Channel, seq: u64, kind: JobKind, len: usize, reply: &Sender<Transcribed>) -> Job {
        Job {
            channel,
            seq,
            kind,
            start_ms: 0,
            end_ms: 0,
            samples: vec![0.0; len],
            reply: reply.clone(),
        }
    }

    #[test]
    fn coalesce_drops_stale_drafts() {
        let (tx, _rx) = unbounded();
        let jobs = vec![
            job(Channel::Mic, 0, JobKind::Draft, 1, &tx),
            job(Channel::Mic, 0, JobKind::Draft, 2, &tx),
            job(Channel::System, 3, JobKind::Draft, 5, &tx),
            job(Channel::Mic, 0, JobKind::Final, 3, &tx),
        ];
        let kept = coalesce(jobs);
        let summary: Vec<_> = kept
            .iter()
            .map(|j| (j.channel, j.seq, j.kind, j.samples.len()))
            .collect();
        assert_eq!(
            summary,
            vec![
                (Channel::Mic, 0, JobKind::Final, 3),
                (Channel::System, 3, JobKind::Draft, 5)
            ]
        );
    }

    #[test]
    fn worker_replies_to_each_job() {
        let (handle, thread) = spawn(Box::new(FakeEngine));
        let (tx, rx) = unbounded();
        handle.submit(job(Channel::Mic, 0, JobKind::Final, 10, &tx));
        handle.submit(job(Channel::System, 1, JobKind::Final, 20, &tx));
        drop(tx);
        let mut texts: Vec<String> = rx.iter().map(|t| t.text).collect();
        texts.sort();
        assert_eq!(texts, vec!["10 muestras", "20 muestras"]);
        handle.shutdown();
        thread.join().unwrap();
    }
}
