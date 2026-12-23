//! A recording in progress: ties together capture, resampling, WAV, segmentation,
//! transcription, echo detection and live notes.
//!
//! ```text
//!  thread "captura" ── RawChunk ──► thread "audio-mic" ──┐ Job      ┌──► thread "transcripcion"
//!  (cpal, mic + system)        └──► thread "audio-system" ┘ (draft/  │    (Parakeet, shared)
//!                                   · resample to 16 kHz    final)   │
//!                                   · backup WAV                     ▼ Transcribed
//!                                   · levels                  thread "colector"
//!                                   · VAD + segmenter         · mic/system echo
//!                                                             · transcript.jsonl
//!                                                             · events to the UI
//! ```

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use chrono::{DateTime, Local};
use crossbeam_channel::{bounded, unbounded, Receiver, Sender};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use transcribe_rs::vad::{SileroVad, Vad};

use crate::audio::aec::EchoStage;
use crate::audio::capture::{self, RawChunk, SourceInfo};
use crate::audio::level::{meter_level, rms, SharedLevel};
use crate::audio::resample::Resampler;
use crate::audio::wav::WavRecorder;
use crate::audio::{Channel, TARGET_SAMPLE_RATE};
use crate::events::{
    self, AudioLevelEvent, LiveNotesEvent, SegmentRemovedEvent, TranscriptSegmentEvent,
};
use crate::meetings::{MeetingKind, MeetingMeta, MeetingStore, Segment};
use crate::models;
use crate::notes::{prompts, providers};
use crate::settings::Settings;
use crate::transcription::echo::is_echo;
use crate::transcription::phantom::{is_phantom, phantom_ids};
use crate::transcription::segmenter::{SegmentEvent, Segmenter, SegmenterConfig};
use crate::transcription::worker::{EngineHandle, EngineStats, Job, JobKind, Transcribed};

/// Minimum speech probability for Silero.
pub(crate) const VAD_THRESHOLD: f32 = 0.5;
/// Engine failure warnings are repeated at most this often.
const ENGINE_WARNING_INTERVAL: Duration = Duration::from_secs(60);
/// The transcript is saved to disk at most this often.
const SAVE_INTERVAL: Duration = Duration::from_secs(2);
/// If a channel falls behind the clock by more than this, it is padded with silence.
const MAX_GAP_SAMPLES: u64 = TARGET_SAMPLE_RATE as u64;
/// At the start, a channel that begins later than this is aligned with the clock.
/// Finer than `MAX_GAP_SAMPLES`: echo cancellation needs both channels aligned
/// from the beginning (20 ms).
const START_TOLERANCE_SAMPLES: u64 = TARGET_SAMPLE_RATE as u64 / 50;
/// Recent segments compared to detect echo.
const ECHO_LOOKBACK: usize = 40;

/// Destination of events sent to the UI. In the app it is Tauri's `AppHandle`;
/// in tests, an in-memory collector.
pub trait EventSink: Clone + Send + 'static {
    fn emit_json(&self, event: &str, payload: serde_json::Value);
}

impl EventSink for AppHandle {
    fn emit_json(&self, event: &str, payload: serde_json::Value) {
        let _ = Emitter::emit(self, event, payload);
    }
}

fn emit<E: EventSink, T: Serialize>(sink: &E, event: &str, payload: T) {
    match serde_json::to_value(payload) {
        Ok(value) => sink.emit_json(event, value),
        Err(e) => log::error!("Could not serialize event {event}: {e}"),
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub meeting_id: String,
    /// `meeting`, or `note` for a quick note recorded on its own (D59).
    pub kind: MeetingKind,
    pub title: String,
    pub started_at: DateTime<Local>,
    pub sources: Vec<SourceInfo>,
    pub warnings: Vec<String>,
}

#[derive(Default)]
struct Transcript {
    segments: Vec<Segment>,
    dirty: bool,
}

pub struct RecordingSession {
    pub info: SessionInfo,
    meta: MeetingMeta,
    store: MeetingStore,
    started: Instant,
    transcript: Arc<Mutex<Transcript>>,
    engine: EngineHandle,
    engine_before: EngineStats,
    running: Arc<AtomicBool>,
    stop_tx: Sender<()>,
    capture: Option<JoinHandle<()>>,
    processors: Vec<JoinHandle<()>>,
    collector: Option<JoinHandle<()>>,
    levels: Option<JoinHandle<()>>,
}

fn source_label(channel: Channel) -> String {
    match channel {
        Channel::Mic => tr!("core.microphone"),
        Channel::System => tr!("core.systemAudio"),
    }
}

impl RecordingSession {
    pub fn start(
        app: &AppHandle,
        store: &MeetingStore,
        engine: EngineHandle,
        models_dir: &Path,
        settings: &Settings,
        kind: MeetingKind,
    ) -> Result<Self> {
        let silero = models::silero_path(models_dir);
        if !silero.exists() {
            return Err(anyhow!(tr!("errors.vadMissing")));
        }

        let started_at = Local::now();
        let engine_before = engine.stats();
        let (meta, dir) = store.create_kind(started_at, kind)?;
        let started = Instant::now();
        let running = Arc::new(AtomicBool::new(true));
        let (stop_tx, stop_rx) = bounded::<()>(1);

        // 1. Capture: opens both sources and keeps them alive until told to stop.
        let (capture, sources, warnings) = match start_capture(app, &settings.microphone, stop_rx) {
            Ok(v) => v,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&dir);
                return Err(e);
            }
        };

        // 2. One processing thread per source.
        let transcript = Arc::new(Mutex::new(Transcript::default()));
        let (results_tx, results_rx) = unbounded::<Transcribed>();
        let mic_level = Arc::new(SharedLevel::default());
        let system_level = Arc::new(SharedLevel::default());
        let infos: Vec<SourceInfo> = sources.iter().map(|(i, _)| i.clone()).collect();

        // All channels are prepared before starting any thread, so everything can
        // be undone cleanly if something fails.
        let prepared: Result<Vec<_>> = sources
            .into_iter()
            .map(|(info, rx)| prepare_channel(&dir, &silero, &info).map(|(vad, wav)| (info, rx, vad, wav)))
            .collect();
        let prepared = match prepared {
            Ok(p) => p,
            Err(e) => {
                let _ = stop_tx.send(());
                let _ = capture.join();
                let _ = std::fs::remove_dir_all(&dir);
                return Err(e);
            }
        };

        // Echo cancellation: with both sources, the system thread passes its audio to
        // the mic thread as a reference of what was playing on the speakers (D25).
        let has = |c: Channel| prepared.iter().any(|(i, ..)| i.channel == c);
        let (mut reference_tx, mut reference_rx) = if has(Channel::Mic) && has(Channel::System) {
            let (tx, rx) = unbounded::<Vec<f32>>();
            log::info!("Echo cancellation enabled");
            (Some(tx), Some(rx))
        } else {
            (None, None)
        };

        let mut processors = Vec::new();
        for (info, rx, vad, wav) in prepared {
            let (level, echo, reference) = match info.channel {
                Channel::Mic => (mic_level.clone(), reference_rx.take().map(EchoStage::new), None),
                Channel::System => (system_level.clone(), None, reference_tx.take()),
            };
            let engine = engine.clone();
            let reply = results_tx.clone();
            let io = ChannelIo { echo, reference };
            let handle = thread::Builder::new()
                .name(format!("audio-{}", info.channel.as_str()))
                .spawn(move || process_channel(info, rx, vad, wav, level, engine, reply, started, io))?;
            processors.push(handle);
        }
        drop(results_tx);

        // 3. Results collector.
        let collector = {
            let app = app.clone();
            let store = store.clone();
            let transcript = transcript.clone();
            let id = meta.id.clone();
            let corrections = crate::transcription::corrections::Corrections::parse(&settings.corrections);
            thread::Builder::new()
                .name("colector".into())
                .spawn(move || collect(app, store, id, results_rx, transcript, corrections))?
        };

        // 4. Levels for the meters.
        let levels = {
            let app = app.clone();
            let running = running.clone();
            thread::Builder::new().name("niveles".into()).spawn(move || {
                while running.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_millis(100));
                    let _ = app.emit(
                        events::AUDIO_LEVEL,
                        AudioLevelEvent {
                            mic: mic_level.take(),
                            system: system_level.take(),
                        },
                    );
                }
            })?
        };

        // 5. Live notes (optional). A quick note is short: it has none.
        if settings.live_notes && settings.notes_enabled && kind == MeetingKind::Meeting {
            let app = app.clone();
            let running = running.clone();
            let store = store.clone();
            let id = meta.id.clone();
            let settings = settings.clone();
            let transcript = transcript.clone();
            tauri::async_runtime::spawn(async move {
                live_notes_loop(app, store, id, settings, transcript, running).await;
            });
        }

        let info = SessionInfo {
            meeting_id: meta.id.clone(),
            kind,
            title: meta.title.clone(),
            started_at,
            sources: infos,
            warnings,
        };
        log::info!("Recording {} started", meta.id);

        Ok(Self {
            info,
            meta,
            store: store.clone(),
            started,
            transcript,
            engine,
            engine_before,
            running,
            stop_tx,
            capture: Some(capture),
            processors,
            collector: Some(collector),
            levels: Some(levels),
        })
    }

    /// Milliseconds since the recording started, on the clock the segments use.
    pub fn elapsed_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    /// The final sentences transcribed so far (a copy), sorted by start time.
    pub fn segments(&self) -> Vec<Segment> {
        self.transcript.lock().unwrap().segments.clone()
    }

    /// Stops the recording and waits for pending audio to be transcribed. Blocks for a
    /// few seconds at most: call it off the main thread.
    pub fn stop(mut self) -> Result<MeetingMeta> {
        // Each wait is logged, so a stop that takes long shows where it waited.
        let stopping = Instant::now();
        let id = self.meta.id.clone();
        let waited = |step: &str| log::info!("Stopping {id}: {step} after {} ms", stopping.elapsed().as_millis());
        self.running.store(false, Ordering::SeqCst);
        let _ = self.stop_tx.send(());
        if let Some(h) = self.capture.take() {
            let _ = h.join();
        }
        waited("audio devices closed");
        for h in self.processors.drain(..) {
            let _ = h.join();
        }
        waited("channels finished");
        if let Some(h) = self.collector.take() {
            let _ = h.join();
        }
        waited("last sentences transcribed");
        if let Some(h) = self.levels.take() {
            let _ = h.join();
        }
        waited("level meters stopped");

        let mut meta = self.store.load_meta(&self.meta.id).unwrap_or_else(|_| self.meta.clone());
        meta.ended_at = Some(Local::now());
        meta.duration_ms = self.started.elapsed().as_millis() as u64;
        self.store.save_meta(&meta)?;
        log::info!(
            "{}",
            summary(
                &meta,
                &self.transcript.lock().unwrap().segments,
                &self.engine.stats().since(&self.engine_before)
            )
        );
        Ok(meta)
    }
}

impl Drop for RecordingSession {
    fn drop(&mut self) {
        // If dropped without calling `stop`, at least the capture is stopped.
        self.running.store(false, Ordering::SeqCst);
        let _ = self.stop_tx.try_send(());
    }
}

/// Summary of a recording for the log: phrases and engine work.
fn summary(meta: &MeetingMeta, segments: &[Segment], engine: &EngineStats) -> String {
    let count = |c: Channel| segments.iter().filter(|s| s.channel == c).count();
    let echo = segments.iter().filter(|s| s.echo).count();
    let secs = |ms: u64| ms as f64 / 1000.0;
    let load = 100.0 * engine.busy_ms as f64 / meta.duration_ms.max(1) as f64;
    format!(
        "Recording {} saved ({:.0} s): {} phrases (mic {}, system {}, {} marked as echo). \
         Engine: {} finals and {} drafts ({} dropped), {:.0} s of compute for {:.0} s of audio \
         ({load:.0} % of recording time)",
        meta.id,
        secs(meta.duration_ms),
        segments.len(),
        count(Channel::Mic),
        count(Channel::System),
        echo,
        engine.finals,
        engine.drafts,
        engine.dropped_drafts,
        secs(engine.busy_ms),
        secs(engine.audio_ms),
    )
}

type OpenedSources = Vec<(SourceInfo, Receiver<RawChunk>)>;

fn start_capture(
    app: &AppHandle,
    microphone: &str,
    stop_rx: Receiver<()>,
) -> Result<(JoinHandle<()>, OpenedSources, Vec<String>)> {
    let (ready_tx, ready_rx) = bounded(1);
    let app = app.clone();
    let chosen_mic = microphone.to_string();
    let handle = thread::Builder::new().name("captura".into()).spawn(move || {
        let mut opened = Vec::new();
        let mut results: Vec<Result<(SourceInfo, Receiver<RawChunk>), String>> = Vec::new();
        for channel in Channel::ALL {
            let (tx, rx) = unbounded();
            let app = app.clone();
            let on_error = move |e: String| {
                log::error!("Audio error ({}): {e}", channel.as_str());
                let _ = app.emit(
                    events::APP_WARNING,
                    tr!("errors.sourceProblem", source = source_label(channel), error = e),
                );
            };
            match capture::open_source(channel, &chosen_mic, tx, on_error) {
                Ok(src) => {
                    results.push(Ok((src.info.clone(), rx)));
                    opened.push(src);
                }
                Err(e) => {
                    log::error!("Could not open {}: {e:#}", channel.as_str());
                    results.push(Err(format!("{}: {e:#}", source_label(channel))));
                }
            }
        }
        let _ = ready_tx.send(results);
        if opened.is_empty() {
            // Nothing to keep alive: no need to wait for the stop signal.
            return;
        }
        // Keeps the streams alive until the stop signal (or until the sender is dropped).
        let _ = stop_rx.recv();
        drop(opened);
    })?;

    let results = ready_rx
        .recv()
        .map_err(|_| anyhow!(tr!("errors.captureEnded")))?;
    let mut sources = Vec::new();
    let mut warnings = Vec::new();
    for r in results {
        match r {
            Ok(s) => sources.push(s),
            Err(e) => warnings.push(e),
        }
    }
    if sources.is_empty() {
        let _ = handle.join();
        return Err(anyhow!(tr!("errors.noAudioSource", details = warnings.join(" · "))));
    }
    // The microphone chosen in Settings was not connected: say which one is recording.
    let opened_mic = sources.iter().find(|(info, _)| info.channel == Channel::Mic).map(|(info, _)| &info.device_name);
    if let Some(used) = opened_mic.filter(|used| !microphone.trim().is_empty() && used.as_str() != microphone.trim()) {
        warnings.push(tr!("errors.microphoneMissing", name = microphone.trim(), used = used));
    }
    Ok((handle, sources, warnings))
}

fn prepare_channel(
    dir: &Path,
    silero: &PathBuf,
    info: &SourceInfo,
) -> Result<(Box<dyn Vad>, WavRecorder)> {
    let vad: Box<dyn Vad> = Box::new(
        SileroVad::new(silero, VAD_THRESHOLD)
            .map_err(|e| anyhow!(tr!("errors.vadLoad", error = e)))?,
    );
    let wav = WavRecorder::create(
        &dir.join(format!("{}.wav", info.channel.as_str())),
        TARGET_SAMPLE_RATE,
    )?;
    Ok((vad, wav))
}

/// Links between one channel and the other for echo cancellation.
#[derive(Default)]
struct ChannelIo {
    /// Mic: removes the echo using the system reference.
    echo: Option<EchoStage>,
    /// System: sends its audio to the mic as a reference.
    reference: Option<Sender<Vec<f32>>>,
}

#[allow(clippy::too_many_arguments)]
fn process_channel(
    info: SourceInfo,
    rx: Receiver<RawChunk>,
    vad: Box<dyn Vad>,
    mut wav: WavRecorder,
    level: Arc<SharedLevel>,
    engine: EngineHandle,
    reply: Sender<Transcribed>,
    started: Instant,
    mut io: ChannelIo,
) {
    let channel = info.channel;
    let mut resampler = Resampler::new(info.sample_rate, TARGET_SAMPLE_RATE);
    let mut segmenter = Segmenter::new(vad, SegmenterConfig::default());
    let mut produced: u64 = 0;
    let mut aligned = false;

    let submit = |events: Vec<SegmentEvent>| {
        for event in events {
            engine.submit(to_job(channel, event, &reply));
        }
    };
    // The WAV stores the audio as is; the VAD, the engine and the meter get the mic
    // audio with the echo already removed.
    let mut feed = |samples: &[f32], segmenter: &mut Segmenter, wav: &mut WavRecorder| {
        if let Err(e) = wav.write(samples) {
            log::error!("Could not write the {} WAV: {e:#}", channel.as_str());
        }
        if let Some(tx) = &io.reference {
            let _ = tx.send(samples.to_vec());
        }
        let clean = match io.echo.as_mut() {
            Some(stage) => stage.push(samples),
            None => samples.to_vec(),
        };
        if !clean.is_empty() {
            level.update(meter_level(rms(&clean)));
            submit(segmenter.push(&clean));
        }
    };

    for chunk in rx.iter() {
        let samples = resampler.process(&chunk);
        if samples.is_empty() {
            continue;
        }
        // If the device stopped sending audio for a while, pad with silence so the
        // timestamps of both channels stay aligned with the clock. Only when no audio
        // is waiting in the queue: if there is, it is not a gap, processing is just
        // lagging behind. At the start the tolerance is smaller, so that a channel that
        // starts late (the system one takes a while to create the tap) ends up aligned
        // with the other.
        let expected = (started.elapsed().as_secs_f64() * TARGET_SAMPLE_RATE as f64) as u64;
        let after = produced + samples.len() as u64;
        if rx.is_empty() {
            let tolerance = if aligned { MAX_GAP_SAMPLES } else { START_TOLERANCE_SAMPLES };
            aligned = true;
            if expected > after + tolerance {
                let gap = vec![0.0; (expected - after) as usize];
                feed(&gap, &mut segmenter, &mut wav);
                produced += gap.len() as u64;
            }
        }

        feed(&samples, &mut segmenter, &mut wav);
        produced += samples.len() as u64;
    }

    drop(feed);
    if let Some(stage) = io.echo.as_mut() {
        let rest = stage.flush();
        submit(segmenter.push(&rest));
    }
    submit(segmenter.flush());
    if let Err(e) = wav.finalize() {
        log::error!("Could not close the {} WAV: {e:#}", channel.as_str());
    }
    log::info!("Channel {} finished", channel.as_str());
}

fn to_job(channel: Channel, event: SegmentEvent, reply: &Sender<Transcribed>) -> Job {
    let (kind, seq, start_ms, end_ms, samples) = match event {
        SegmentEvent::Draft {
            seq,
            start_ms,
            end_ms,
            samples,
        } => (JobKind::Draft, seq, start_ms, end_ms, samples),
        SegmentEvent::Final {
            seq,
            start_ms,
            end_ms,
            samples,
        } => (JobKind::Final, seq, start_ms, end_ms, samples),
    };
    Job {
        channel,
        seq,
        kind,
        start_ms,
        end_ms,
        samples,
        reply: reply.clone(),
    }
}

fn collect<E: EventSink>(
    sink: E,
    store: MeetingStore,
    meeting_id: String,
    rx: Receiver<Transcribed>,
    transcript: Arc<Mutex<Transcript>>,
    corrections: crate::transcription::corrections::Corrections,
) {
    let mut last_save = Instant::now();
    let emit_removed = |id: String| {
        emit(
            &sink,
            events::TRANSCRIPT_SEGMENT_REMOVED,
            SegmentRemovedEvent {
                meeting_id: meeting_id.clone(),
                id,
            },
        );
    };
    let emit_segment = |segment: Segment, is_final: bool| {
        emit(
            &sink,
            events::TRANSCRIPT_SEGMENT,
            TranscriptSegmentEvent {
                meeting_id: meeting_id.clone(),
                segment,
                is_final,
            },
        );
    };

    let mut last_engine_warning: Option<Instant> = None;
    for t in rx.iter() {
        let id = format!("{}-{}", t.channel.as_str(), t.seq);
        // The engine failed: warn (at most once per minute). The audio is still being
        // saved to the WAVs, so the meeting can be transcribed again.
        if let Some(error) = &t.error {
            if last_engine_warning.is_none_or(|w| w.elapsed() >= ENGINE_WARNING_INTERVAL) {
                emit(
                    &sink,
                    events::APP_WARNING,
                    tr!("errors.engineSentenceFailed", error = error),
                );
                last_engine_warning = Some(Instant::now());
            }
        }
        let segment = Segment {
            id: id.clone(),
            channel: t.channel,
            start_ms: t.start_ms,
            end_ms: t.end_ms,
            text: corrections.apply(&t.text),
            echo: false,
            speaker: None,
        };

        match t.kind {
            JobKind::Draft => {
                if segment.text.is_empty() {
                    continue;
                }
                // If the final phrase already arrived, this draft is late.
                let already_final = transcript
                    .lock()
                    .unwrap()
                    .segments
                    .iter()
                    .rev()
                    .take(ECHO_LOOKBACK)
                    .any(|s| s.id == id);
                if !already_final {
                    emit_segment(segment, false);
                }
            }
            JobKind::Final => {
                let phantom = is_phantom(&segment, &transcript.lock().unwrap().segments);
                if segment.text.is_empty() || phantom {
                    if phantom {
                        log::info!(
                            "Discarded phantom phrase ({}): {:?}",
                            segment.channel.as_str(),
                            segment.text
                        );
                    }
                    emit_removed(id);
                    continue;
                }
                let (segment, updated) = {
                    let mut tr = transcript.lock().unwrap();
                    let (segment, updated) = apply_echo_rules(&mut tr.segments, segment);
                    let pos = tr.segments.partition_point(|s| s.start_ms <= segment.start_ms);
                    tr.segments.insert(pos, segment.clone());
                    tr.dirty = true;
                    if last_save.elapsed() >= SAVE_INTERVAL {
                        save_transcript(&store, &meeting_id, &mut tr);
                        last_save = Instant::now();
                    }
                    (segment, updated)
                };
                for s in updated {
                    emit_segment(s, true);
                }
                emit_segment(segment, true);
            }
        }
    }

    // Final pass, using the language of the whole meeting: a phantom phrase near the
    // start could not be discarded when it arrived.
    let mut tr = transcript.lock().unwrap();
    let phantoms = phantom_ids(&tr.segments);
    if !phantoms.is_empty() {
        for s in tr.segments.iter().filter(|s| phantoms.contains(&s.id)) {
            log::info!(
                "Discarded phantom phrase at the end ({}): {:?}",
                s.channel.as_str(),
                s.text
            );
        }
        tr.segments.retain(|s| !phantoms.contains(&s.id));
        tr.dirty = true;
        for id in phantoms {
            emit_removed(id);
        }
    }
    save_transcript(&store, &meeting_id, &mut tr);
}

/// Marks echoes: a mic segment that repeats a system one. Returns the new segment
/// (possibly marked) and the earlier segments that have become echo.
fn apply_echo_rules(existing: &mut [Segment], mut segment: Segment) -> (Segment, Vec<Segment>) {
    let mut updated = Vec::new();
    // `existing` is sorted by start: looking at the last ones is enough.
    let recent = existing.len().saturating_sub(ECHO_LOOKBACK);
    match segment.channel {
        Channel::Mic => {
            segment.echo = is_echo(&segment, &existing[recent..]);
        }
        Channel::System => {
            // A new system segment can complete the text that an existing mic segment
            // is compared against: re-evaluate them.
            let mut system: Vec<Segment> = existing[recent..]
                .iter()
                .filter(|s| s.channel == Channel::System)
                .cloned()
                .collect();
            system.push(segment.clone());
            for s in existing[recent..].iter_mut() {
                if s.channel == Channel::Mic && !s.echo && is_echo(s, &system) {
                    s.echo = true;
                    updated.push(s.clone());
                }
            }
        }
    }
    (segment, updated)
}

fn save_transcript(store: &MeetingStore, id: &str, tr: &mut Transcript) {
    if !tr.dirty {
        return;
    }
    match store.save_transcript(id, &tr.segments) {
        Ok(()) => tr.dirty = false,
        Err(e) => log::error!("Could not save the transcript: {e:#}"),
    }
}

async fn live_notes_loop(
    app: AppHandle,
    store: MeetingStore,
    meeting_id: String,
    settings: Settings,
    transcript: Arc<Mutex<Transcript>>,
    running: Arc<AtomicBool>,
) {
    let interval = Duration::from_secs(settings.live_notes_interval_min.max(1) as u64 * 60);
    let mut next = Instant::now() + interval;
    let mut previous: Option<String> = None;
    let mut seen: HashSet<String> = HashSet::new();

    while running.load(Ordering::Relaxed) {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if Instant::now() < next {
            continue;
        }
        next = Instant::now() + interval;

        let new: Vec<Segment> = transcript
            .lock()
            .unwrap()
            .segments
            .iter()
            .filter(|s| !s.echo && !seen.contains(&s.id))
            .cloned()
            .collect();
        if new.is_empty() {
            continue;
        }

        // Participants can be added during the recording: read them every time.
        let participants = store.load_meta(&meeting_id).map(|m| m.participants).unwrap_or_default();
        let (system, user) = prompts::live_notes(
            previous.as_deref(),
            &new,
            &settings.vocabulary,
            &settings.user_name,
            &participants,
            crate::i18n::current(),
        );
        match providers::complete(&settings, &system, &user).await {
            Ok(markdown) => {
                seen.extend(new.iter().map(|s| s.id.clone()));
                if let Err(e) = store.save_live_notes(&meeting_id, &markdown) {
                    log::error!("Could not save the live notes: {e:#}");
                }
                let _ = app.emit(
                    events::LIVE_NOTES,
                    LiveNotesEvent {
                        meeting_id: meeting_id.clone(),
                        markdown: markdown.clone(),
                    },
                );
                previous = Some(markdown);
            }
            Err(e) => {
                log::warn!("Live notes: {e:#}");
                let _ = app.emit(
                    events::APP_WARNING,
                    tr!("errors.liveNotesFailed", error = format!("{e:#}")),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::wav;
    use crate::transcription::segmenter::FRAME_SAMPLES;
    use crate::transcription::{worker, SpeechEngine};
    use transcribe_rs::vad::EnergyVad;

    /// In-memory event collector.
    #[derive(Clone, Default)]
    struct TestSink(Arc<Mutex<Vec<(String, serde_json::Value)>>>);

    impl EventSink for TestSink {
        fn emit_json(&self, event: &str, payload: serde_json::Value) {
            self.0.lock().unwrap().push((event.to_string(), payload));
        }
    }

    /// Fake engine: returns the duration of the audio it receives.
    struct FakeEngine;

    impl SpeechEngine for FakeEngine {
        fn name(&self) -> &'static str {
            "fake"
        }
        fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
            Ok(format!("frase de {} ms", samples.len() / 16))
        }
    }

    fn tone_48k(ms: usize) -> Vec<f32> {
        (0..ms * 48)
            .map(|i| 0.5 * (2.0 * std::f32::consts::PI * 500.0 * i as f32 / 48_000.0).sin())
            .collect()
    }

    fn silence_48k(ms: usize) -> Vec<f32> {
        vec![0.0; ms * 48]
    }

    /// Raw 48 kHz audio → resampling → WAV → VAD → transcription thread →
    /// collector → transcript.jsonl and events. Everything except cpal and Parakeet.
    #[test]
    fn pipeline_from_raw_audio_to_transcript_file() {
        let root = std::env::temp_dir().join(format!(
            "mn-session-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        let store = MeetingStore::new(root.clone());
        let (meta, dir) = store.create(Local::now()).unwrap();

        let (engine, worker_thread) = worker::spawn(Box::new(FakeEngine));
        let (raw_tx, raw_rx) = unbounded();
        let (results_tx, results_rx) = unbounded();
        let info = SourceInfo {
            channel: Channel::System,
            sample_rate: 48_000,
            device_name: "test".into(),
        };
        let vad: Box<dyn Vad> = Box::new(EnergyVad::new(FRAME_SAMPLES, 0.05));
        let wav_rec = WavRecorder::create(&dir.join("system.wav"), TARGET_SAMPLE_RATE).unwrap();
        let level = Arc::new(SharedLevel::default());
        let processor = {
            let engine = engine.clone();
            let level = level.clone();
            thread::spawn(move || {
                process_channel(
                    info,
                    raw_rx,
                    vad,
                    wav_rec,
                    level,
                    engine,
                    results_tx,
                    Instant::now(),
                    ChannelIo::default(),
                )
            })
        };
        let sink = TestSink::default();
        let transcript = Arc::new(Mutex::new(Transcript::default()));
        let collector = {
            let sink = sink.clone();
            let store = store.clone();
            let id = meta.id.clone();
            let transcript = transcript.clone();
            // The user's corrections apply to the sentences as they are saved.
            let corrections = crate::transcription::corrections::Corrections::parse("frase = sentence");
            thread::spawn(move || collect(sink, store, id, results_rx, transcript, corrections))
        };

        // 0.5 s of silence, 1.5 s of speech, 1 s of silence and 1 s of speech closed by `flush`.
        let audio = [silence_48k(500), tone_48k(1_500), silence_48k(1_000), tone_48k(1_000)].concat();
        for chunk in audio.chunks(480) {
            raw_tx.send(chunk.to_vec()).unwrap();
        }
        drop(raw_tx);
        processor.join().unwrap();
        collector.join().unwrap();
        engine.shutdown();
        worker_thread.join().unwrap();

        // Transcript saved to disk.
        let segments = store.load_transcript(&meta.id).unwrap();
        assert_eq!(segments.len(), 2, "{segments:?}");
        assert!(segments.iter().all(|s| s.channel == Channel::System));
        assert!(segments.iter().all(|s| s.text.starts_with("sentence de")), "{segments:?}");
        assert!(segments[0].start_ms < 600 && segments[1].start_ms > 2_000, "{segments:?}");
        assert_eq!(segments[0].id, "system-0");

        // 16 kHz backup WAV with the duration of the input.
        let (samples, rate) = wav::read_mono(&dir.join("system.wav")).unwrap();
        assert_eq!(rate, 16_000);
        assert!((samples.len() as i64 - 4 * 16_000).abs() < 100, "{}", samples.len());

        // Events: final phrases, and the level was updated.
        let events = sink.0.lock().unwrap();
        let finals = events
            .iter()
            .filter(|(e, p)| e == events::TRANSCRIPT_SEGMENT && p["isFinal"] == true)
            .count();
        assert_eq!(finals, 2);
        assert!(events
            .iter()
            .all(|(_, p)| p["meetingId"] == serde_json::Value::String(meta.id.clone())));
        assert!(level.take() > 0.0);

        // Quick note from a recording in progress (D59): the collector's live transcript
        // is what the session hands out, and only the sentences inside the marks go in.
        let live = transcript.lock().unwrap().segments.clone();
        let fragment = crate::meetings::fragment(&live, 2_300, 3_500);
        assert_eq!(fragment.len(), 1, "{live:?}");
        assert_eq!(fragment[0].id, "system-1");
        assert!(fragment[0].start_ms < 1_500, "shifted to the start of the note: {fragment:?}");
        let note = store.create_fragment_note(&meta, &live, 2_300, 3_500).unwrap();
        assert_eq!(note.kind, MeetingKind::Note);
        assert_eq!(store.load_transcript(&note.id).unwrap().len(), 1);
        assert_eq!(store.load_transcript(&meta.id).unwrap().len(), 2, "the recording keeps everything");

        std::fs::remove_dir_all(root).ok();
    }

    fn seg(channel: Channel, start: u64, text: &str) -> Segment {
        Segment {
            id: format!("{}-{start}", channel.as_str()),
            channel,
            start_ms: start,
            end_ms: start + 3_000,
            text: text.into(),
            echo: false,
            speaker: None,
        }
    }

    #[test]
    fn engine_failures_warn_once_per_minute() {
        let root = std::env::temp_dir().join(format!("mn-failures-{}", std::process::id()));
        let store = MeetingStore::new(root.clone());
        let (meta, _) = store.create(Local::now()).unwrap();
        let (tx, rx) = unbounded();
        for seq in 0..3 {
            tx.send(Transcribed {
                channel: Channel::System,
                seq,
                kind: JobKind::Final,
                start_ms: seq * 1_000,
                end_ms: seq * 1_000 + 500,
                text: String::new(),
                error: Some("out of memory".into()),
            })
            .unwrap();
        }
        drop(tx);
        let sink = TestSink::default();
        collect(sink.clone(), store, meta.id, rx, Arc::new(Mutex::new(Transcript::default())), Default::default());
        let events = sink.0.lock().unwrap();
        let warnings: Vec<_> = events.iter().filter(|(e, _)| e == events::APP_WARNING).collect();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].1.as_str().unwrap().contains("The audio is still being saved"));
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn summary_reports_phrases_and_engine_load() {
        let meta = MeetingMeta {
            kind: Default::default(),
            source_meeting_id: None,
            id: "r".into(),
            title: "t".into(),
            started_at: Local::now(),
            ended_at: None,
            participants: Vec::new(),
            speaker_names: Default::default(),
            speaker_suggestions: Default::default(),
            template_used: None,
            exported_file: None,
            source_url: None,
            template: None,
            duration_ms: 100_000,
        };
        let mut echo = seg(Channel::Mic, 0, "hola");
        echo.echo = true;
        let segments = vec![seg(Channel::System, 0, "hola"), echo];
        let engine = EngineStats {
            finals: 2,
            drafts: 10,
            dropped_drafts: 4,
            busy_ms: 25_000,
            audio_ms: 60_000,
        };
        let text = summary(&meta, &segments, &engine);
        assert!(text.contains("2 phrases (mic 1, system 1, 1 marked as echo)"), "{text}");
        assert!(text.contains("10 drafts (4 dropped)"), "{text}");
        assert!(text.contains("25 % of recording time"), "{text}");
    }

    #[test]
    fn mic_after_system_is_marked_as_echo() {
        let mut existing = vec![seg(Channel::System, 1_000, "Mañana enviamos la propuesta al cliente")];
        let (s, updated) = apply_echo_rules(
            &mut existing,
            seg(Channel::Mic, 1_100, "mañana enviamos la propuesta al cliente"),
        );
        assert!(s.echo);
        assert!(updated.is_empty());
    }

    #[test]
    fn system_after_mic_marks_previous_mic_as_echo() {
        let mut existing = vec![seg(Channel::Mic, 1_100, "mañana enviamos la propuesta al cliente")];
        let (s, updated) = apply_echo_rules(
            &mut existing,
            seg(Channel::System, 1_000, "Mañana enviamos la propuesta al cliente"),
        );
        assert!(!s.echo);
        assert_eq!(updated.len(), 1);
        assert!(existing[0].echo);
    }

    /// The mic merges two system phrases and the second one arrives later: the first
    /// alone is not enough, it gets marked when the second arrives.
    #[test]
    fn later_system_segment_completes_the_echo() {
        let mut existing = vec![seg(Channel::System, 0, "Primero revisamos las cifras del trimestre")];
        let (mic, _) = apply_echo_rules(
            &mut existing,
            seg(
                Channel::Mic,
                500,
                "revisamos las cifras del trimestre y después hablamos del equipo nuevo que entra en enero",
            ),
        );
        assert!(!mic.echo);
        existing.push(mic);
        let (_, updated) = apply_echo_rules(
            &mut existing,
            seg(Channel::System, 3_200, "Y después hablamos del equipo nuevo que entra en enero"),
        );
        assert_eq!(updated.len(), 1);
        assert!(existing[1].echo);
    }

    /// Whichever of the two gets transcribed first.
    #[test]
    fn a_short_answer_to_a_question_is_not_echo() {
        let question = seg(Channel::System, 1_000, "¿Lo cerramos el jueves, no?");
        let answer = seg(Channel::Mic, 3_900, "No.");
        let (s, _) = apply_echo_rules(&mut [question.clone()], answer.clone());
        assert!(!s.echo);
        let mut existing = vec![answer];
        let (_, updated) = apply_echo_rules(&mut existing, question);
        assert!(updated.is_empty());
        assert!(!existing[0].echo);
    }

    #[test]
    fn own_speech_is_not_echo() {
        let mut existing = vec![seg(Channel::System, 1_000, "¿Qué te parece la propuesta?")];
        let (s, _) = apply_echo_rules(
            &mut existing,
            seg(Channel::Mic, 4_500, "Me parece bien pero hay que revisar los plazos"),
        );
        assert!(!s.echo);
    }
}
