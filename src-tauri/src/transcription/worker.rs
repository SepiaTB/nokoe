//! Hilo de transcripción.
//!
//! Un único hilo es dueño del motor (el modelo se carga una vez y se reutiliza entre
//! grabaciones). Recibe trabajos de los dos canales y responde por el canal que trae
//! cada trabajo.
//!
//! Los borradores son prescindibles: si en la cola hay un trabajo más reciente de la
//! misma frase, el borrador antiguo se descarta. Así el hilo nunca se queda atrás.

use std::collections::HashSet;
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
}

enum Msg {
    Job(Job),
    Shutdown,
}

/// Acceso al hilo de transcripción. Se puede clonar.
#[derive(Clone)]
pub struct EngineHandle {
    tx: Sender<Msg>,
    pub engine_name: &'static str,
}

impl EngineHandle {
    pub fn submit(&self, job: Job) {
        let _ = self.tx.send(Msg::Job(job));
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(Msg::Shutdown);
    }
}

/// Arranca el hilo con un motor ya cargado.
pub fn spawn(engine: Box<dyn SpeechEngine>) -> (EngineHandle, JoinHandle<()>) {
    let (tx, rx) = unbounded();
    let engine_name = engine.name();
    let handle = std::thread::Builder::new()
        .name("transcripcion".into())
        .spawn(move || run(engine, rx))
        .expect("no se pudo crear el hilo de transcripción");
    (EngineHandle { tx, engine_name }, handle)
}

fn run(mut engine: Box<dyn SpeechEngine>, rx: Receiver<Msg>) {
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

        for job in coalesce(jobs) {
            let started = Instant::now();
            let text = match engine.transcribe(&job.samples) {
                Ok(t) => t,
                Err(e) => {
                    log::error!("{e}");
                    continue;
                }
            };
            log::debug!(
                "{:?} {} #{} ({} ms de audio) transcrito en {} ms",
                job.kind,
                job.channel.as_str(),
                job.seq,
                job.end_ms.saturating_sub(job.start_ms),
                started.elapsed().as_millis()
            );
            let _ = job.reply.send(Transcribed {
                channel: job.channel,
                seq: job.seq,
                kind: job.kind,
                start_ms: job.start_ms,
                end_ms: job.end_ms,
                text,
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
