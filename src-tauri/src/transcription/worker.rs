//! Transcription thread.
//!
//! A single thread owns the engine (the model is loaded once and reused across
//! recordings). It receives jobs from both audio channels and replies through the
//! reply channel each job carries.
//!
//! Drafts are expendable: if the queue holds a newer job for the same phrase, the old
//! draft is dropped. That way the thread never falls behind.
//!
//! Quitting stops the thread with `release_all`, which skips what is still queued and
//! waits until the engine is dropped (whisper.cpp's Metal backend must be freed before
//! the process exits).

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam_channel::{bounded, unbounded, Receiver, RecvTimeoutError, Sender};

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
    /// The engine failed on this phrase (finals only; drafts are ignored).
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

/// Engine work accumulated since it was loaded. For one recording, subtract the value
/// at the start from the value at the end (`since`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EngineStats {
    pub finals: u64,
    pub drafts: u64,
    /// Drafts dropped because a newer one for the same phrase arrived.
    pub dropped_drafts: u64,
    /// Engine compute time.
    pub busy_ms: u64,
    /// Transcribed audio (finals and drafts).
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

/// Handle to the transcription thread. It can be cloned.
#[derive(Clone)]
pub struct EngineHandle {
    tx: Sender<Msg>,
    pub engine_name: &'static str,
    counters: Arc<Counters>,
    /// Set when quitting: the thread stops before its next job instead of finishing its queue.
    stop_now: Arc<AtomicBool>,
    /// Disconnected once the thread has ended, which is after it dropped the engine.
    finished: Receiver<()>,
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

/// Starts the thread with an already loaded engine.
pub fn spawn(engine: Box<dyn SpeechEngine>) -> (EngineHandle, JoinHandle<()>) {
    let (tx, rx) = unbounded();
    let engine_name = engine.name();
    let counters = Arc::new(Counters::default());
    let thread_counters = counters.clone();
    let (finished_tx, finished) = bounded::<()>(0);
    let stop_now = Arc::new(AtomicBool::new(false));
    let thread_stop = stop_now.clone();
    let handle = std::thread::Builder::new()
        .name("transcripcion".into())
        .spawn(move || {
            run(engine, rx, thread_counters, thread_stop);
            drop(finished_tx);
        })
        .expect("could not create the transcription thread");
    (
        EngineHandle {
            tx,
            engine_name,
            counters,
            stop_now,
            finished,
        },
        handle,
    )
}

/// Stops these transcription threads without finishing their queues and waits, up to
/// `timeout` in all, until each one has dropped its engine. Returns whether all did.
/// For quitting the app: see `state::release_engines_blocking`.
pub fn release_all(handles: &[EngineHandle], timeout: Duration) -> bool {
    for handle in handles {
        handle.stop_now.store(true, Ordering::SeqCst);
        handle.shutdown();
    }
    let deadline = Instant::now() + timeout;
    let mut all = true;
    for handle in handles {
        let left = deadline.saturating_duration_since(Instant::now());
        all &= matches!(handle.finished.recv_timeout(left), Ok(()) | Err(RecvTimeoutError::Disconnected));
    }
    all
}

fn run(
    mut engine: Box<dyn SpeechEngine>,
    rx: Receiver<Msg>,
    counters: Arc<Counters>,
    stop_now: Arc<AtomicBool>,
) {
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
            if stop_now.load(Ordering::SeqCst) {
                break;
            }
            let started = Instant::now();
            let text = match engine.transcribe(&job.samples) {
                Ok(t) => t,
                Err(e) => {
                    log::error!("Transcription engine failure: {e}");
                    // Finals are reported, so the UI can show it.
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
                "{:?} {} #{} ({} ms of audio) transcribed in {} ms",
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

        if shutdown || stop_now.load(Ordering::SeqCst) {
            break;
        }
    }
    // Freed here, before `finished` disconnects: whisper.cpp's Metal backend aborts the process if a model is still alive when it exits.
    drop(engine);
    log::info!("Transcription thread finished");
}

/// Drops drafts that already have a newer job for the same phrase and processes
/// finals first, since those are the ones that get saved.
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
            Ok(format!("{} samples", samples.len()))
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

    struct Tracked {
        dropped: Arc<AtomicBool>,
    }

    impl SpeechEngine for Tracked {
        fn name(&self) -> &'static str {
            "tracked"
        }

        fn transcribe(&mut self, _: &[f32]) -> Result<String> {
            Ok(String::new())
        }
    }

    impl Drop for Tracked {
        fn drop(&mut self) {
            self.dropped.store(true, Ordering::SeqCst);
        }
    }

    struct Slow {
        started: Sender<()>,
        delay: Duration,
    }

    impl SpeechEngine for Slow {
        fn name(&self) -> &'static str {
            "slow"
        }

        fn transcribe(&mut self, _: &[f32]) -> Result<String> {
            let _ = self.started.send(());
            std::thread::sleep(self.delay);
            Ok(String::new())
        }
    }

    #[test]
    fn release_all_drops_the_engine_before_returning() {
        let dropped = Arc::new(AtomicBool::new(false));
        let (handle, thread) = spawn(Box::new(Tracked { dropped: dropped.clone() }));
        assert!(release_all(&[handle], Duration::from_secs(5)));
        assert!(dropped.load(Ordering::SeqCst));
        thread.join().unwrap();
    }

    #[test]
    fn release_all_skips_what_is_queued() {
        let (started, running) = unbounded();
        let (handle, thread) = spawn(Box::new(Slow { started, delay: Duration::from_millis(20) }));
        let (tx, rx) = unbounded();
        for seq in 0..200 {
            handle.submit(job(Channel::Mic, seq, JobKind::Final, 10, &tx));
        }
        running.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(release_all(&[handle], Duration::from_secs(5)));
        assert!(rx.try_iter().count() < 20);
        thread.join().unwrap();
    }

    #[test]
    fn release_all_gives_up_after_the_timeout() {
        let (started, running) = unbounded();
        let (handle, thread) = spawn(Box::new(Slow { started, delay: Duration::from_millis(500) }));
        let (tx, _rx) = unbounded();
        handle.submit(job(Channel::Mic, 0, JobKind::Final, 10, &tx));
        running.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(!release_all(std::slice::from_ref(&handle), Duration::from_millis(20)));
        assert!(release_all(&[handle], Duration::from_secs(5)));
        thread.join().unwrap();
    }

    #[test]
    fn release_all_waits_for_every_engine() {
        let first = Arc::new(AtomicBool::new(false));
        let second = Arc::new(AtomicBool::new(false));
        let (a, thread_a) = spawn(Box::new(Tracked { dropped: first.clone() }));
        let (b, thread_b) = spawn(Box::new(Tracked { dropped: second.clone() }));
        assert!(release_all(&[a, b], Duration::from_secs(5)));
        assert!(first.load(Ordering::SeqCst));
        assert!(second.load(Ordering::SeqCst));
        thread_a.join().unwrap();
        thread_b.join().unwrap();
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
        assert_eq!(texts, vec!["10 samples", "20 samples"]);
        handle.shutdown();
        thread.join().unwrap();
    }
}
