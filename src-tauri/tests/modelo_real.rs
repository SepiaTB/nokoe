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
