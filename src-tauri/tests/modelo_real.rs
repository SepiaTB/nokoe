//! Pipeline real con los modelos descargados: VAD Silero + Parakeet sobre voz en
//! español generada con `say`.
//!
//! No corre con `cargo test` normal porque necesita los modelos (~670 MB, los descarga
//! la app) y macOS. Para lanzarlo:
//!
//! ```sh
//! cargo test --test modelo_real -- --ignored
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

use meeting_notes_lib::audio::resample::Resampler;
use meeting_notes_lib::audio::{wav, TARGET_SAMPLE_RATE};
use meeting_notes_lib::models;
use meeting_notes_lib::transcription::echo::words;
use meeting_notes_lib::transcription::segmenter::{SegmentEvent, Segmenter, SegmenterConfig};
use meeting_notes_lib::transcription::{ParakeetEngine, SpeechEngine};
use transcribe_rs::vad::SileroVad;

const VOICE: &str = "Eddy (Español (España))";

fn models_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
        .join("Library/Application Support/com.meetingnotes.desktop/models")
}

/// Genera un WAV con `say` y `afconvert`. Devuelve `None` si no están o falta la voz.
fn speak(text: &str, dir: &Path) -> Option<PathBuf> {
    let aiff = dir.join("voz.aiff");
    let wav = dir.join("voz.wav");
    let said = Command::new("say").args(["-v", VOICE, "-o"]).arg(&aiff).arg(text).status().ok()?;
    let converted = Command::new("afconvert")
        .args(["-f", "WAVE", "-d", "LEI16@16000", "-c", "1"])
        .arg(&aiff)
        .arg(&wav)
        .status()
        .ok()?;
    (said.success() && converted.success()).then_some(wav)
}

#[test]
#[ignore = "necesita los modelos descargados y macOS"]
fn two_spanish_phrases_are_segmented_and_transcribed() {
    let models = models_dir();
    assert!(
        models::status(&models).ready,
        "Faltan los modelos en {}: ábrelos con la app primero",
        models.display()
    );
    let dir = std::env::temp_dir().join(format!("mn-modelo-real-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let wav_path = speak(
        "Mañana revisamos el presupuesto con el equipo de diseño. [[slnc 1500]] \
         Después preparamos la demo para el cliente.",
        &dir,
    )
    .expect("no se pudo generar el audio con say (¿falta la voz Eddy en español?)");

    let (audio, rate) = wav::read_mono(&wav_path).unwrap();
    let audio = Resampler::new(rate, TARGET_SAMPLE_RATE).process(&audio);

    let vad = SileroVad::new(models::silero_path(&models), 0.5).unwrap();
    let mut segmenter = Segmenter::new(Box::new(vad), SegmenterConfig::default());
    let mut events = Vec::new();
    for chunk in audio.chunks(1_600) {
        events.extend(segmenter.push(chunk));
    }
    events.extend(segmenter.flush());

    let mut engine = ParakeetEngine::load(&models::parakeet_dir(&models)).unwrap();
    let texts: Vec<String> = events
        .into_iter()
        .filter_map(|e| match e {
            SegmentEvent::Final { samples, .. } => Some(engine.transcribe(&samples).unwrap()),
            SegmentEvent::Draft { .. } => None,
        })
        .collect();
    std::fs::remove_dir_all(&dir).ok();

    assert_eq!(texts.len(), 2, "se esperaban dos frases: {texts:?}");
    let first = words(&texts[0]);
    let second = words(&texts[1]);
    for w in ["presupuesto", "equipo", "diseño"] {
        assert!(first.iter().any(|x| x == w), "falta «{w}» en {:?}", texts[0]);
    }
    for w in ["demo", "cliente"] {
        assert!(second.iter().any(|x| x == w), "falta «{w}» en {:?}", texts[1]);
    }
}

/// «Importar audio» (D39) con el motor real: una nota de voz en m4a, como las del
/// iPhone, pasa por el decodificador, el VAD y Parakeet con el mismo camino que la app.
#[test]
#[ignore = "necesita los modelos descargados y macOS"]
fn imported_m4a_voice_note_is_transcribed() {
    let dir = std::env::temp_dir().join(format!("mn-importar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let aiff = dir.join("nota.aiff");
    let m4a = dir.join("nota.m4a");
    let text = "Buenos días. Hoy repasamos el presupuesto del proyecto. \
                El jueves enviamos la propuesta al cliente.";
    let said = Command::new("say").args(["-v", VOICE, "-o"]).arg(&aiff).arg(text).status();
    if !said.map(|s| s.success()).unwrap_or(false) {
        eprintln!("Sin la voz {VOICE}: se omite");
        return;
    }
    assert!(Command::new("afconvert")
        .args(["-f", "m4af", "-d", "aac"])
        .arg(&aiff)
        .arg(&m4a)
        .status()
        .unwrap()
        .success());

    let audio = meeting_notes_lib::audio::import::decode_16k(&m4a).unwrap();
    let engine = ParakeetEngine::load(&models::parakeet_dir(&models_dir())).expect("modelo");
    let (handle, _thread) = meeting_notes_lib::transcription::worker::spawn(Box::new(engine));
    let vad = meeting_notes_lib::transcription::offline::silero_vad(&models_dir()).unwrap();
    let segments = meeting_notes_lib::transcription::offline::transcribe(
        &handle,
        vad,
        &audio,
        meeting_notes_lib::audio::Channel::System,
        |_| {},
    )
    .unwrap();
    handle.shutdown();

    let all: Vec<String> = segments.iter().flat_map(|s| words(&s.text)).collect();
    for w in ["presupuesto", "jueves", "cliente"] {
        assert!(all.iter().any(|x| x == w), "falta «{w}» en {segments:?}");
    }
    std::fs::remove_dir_all(dir).ok();
}

/// Whisper (D40) en catalán con la voz catalana de macOS, que Parakeet no entiende.
/// Necesita además el modelo Whisper Large v3 Turbo descargado (sección Modelos).
#[cfg(target_os = "macos")]
#[test]
#[ignore = "necesita los modelos descargados, Whisper Turbo incluido, y macOS"]
fn whisper_transcribes_catalan() {
    let model = models::whisper_model_path(&models_dir(), "whisper-large-v3-turbo").unwrap();
    if !model.exists() {
        eprintln!("Falta {}: se omite", model.display());
        return;
    }
    let dir = std::env::temp_dir().join(format!("mn-catala-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let aiff = dir.join("catala.aiff");
    let text = "Bon dia a tothom. Avui revisarem el pressupost del segon trimestre.";
    let said = Command::new("say").args(["-v", "Montse", "-o"]).arg(&aiff).arg(text).status();
    if !said.map(|s| s.success()).unwrap_or(false) {
        eprintln!("Sin la voz Montse: se omite");
        return;
    }
    let audio = meeting_notes_lib::audio::import::decode_16k(&aiff).unwrap();
    let engine = meeting_notes_lib::transcription::WhisperSpeechEngine::load(&model, Some("ca".into())).unwrap();
    let (handle, _thread) = meeting_notes_lib::transcription::worker::spawn(Box::new(engine));
    let vad = meeting_notes_lib::transcription::offline::silero_vad(&models_dir()).unwrap();
    let started = std::time::Instant::now();
    let segments = meeting_notes_lib::transcription::offline::transcribe(
        &handle,
        vad,
        &audio,
        meeting_notes_lib::audio::Channel::System,
        |_| {},
    )
    .unwrap();
    handle.shutdown();
    eprintln!("{:?} en {} ms", segments.iter().map(|s| &s.text).collect::<Vec<_>>(), started.elapsed().as_millis());

    let all: Vec<String> = segments.iter().flat_map(|s| words(&s.text)).collect();
    for w in ["bon", "dia", "pressupost", "trimestre"] {
        assert!(all.iter().any(|x| x == w), "falta «{w}» en {segments:?}");
    }
    std::fs::remove_dir_all(dir).ok();
}
