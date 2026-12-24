//! Real pipeline with the downloaded models: Silero VAD + Parakeet on Spanish speech
//! generated with `say`.
//!
//! It does not run with a plain `cargo test` because it needs the models (~670 MB,
//! downloaded by the app) and macOS. To run it:
//!
//! ```sh
//! cargo test --test real_model -- --ignored
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

use nokoe_lib::audio::resample::Resampler;
use nokoe_lib::audio::{wav, TARGET_SAMPLE_RATE};
use nokoe_lib::models;
use nokoe_lib::transcription::echo::words;
use nokoe_lib::transcription::segmenter::{SegmentEvent, Segmenter, SegmenterConfig};
use nokoe_lib::transcription::{ParakeetEngine, SpeechEngine};
use transcribe_rs::vad::SileroVad;

const VOICE: &str = "Eddy (Español (España))";

fn models_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
        .join("Library/Application Support/app.nokoe/models")
}

/// Generates a WAV with `say` and `afconvert`. Returns `None` if they are missing or the
/// voice is not installed.
fn speak(text: &str, dir: &Path) -> Option<PathBuf> {
    let aiff = dir.join("voice.aiff");
    let wav = dir.join("voice.wav");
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
#[ignore = "needs the downloaded models and macOS"]
fn two_spanish_phrases_are_segmented_and_transcribed() {
    let models = models_dir();
    assert!(
        models::status(&models).ready,
        "Models missing in {}: download them with the app first",
        models.display()
    );
    let dir = std::env::temp_dir().join(format!("mn-real-model-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let wav_path = speak(
        "Mañana revisamos el presupuesto con el equipo de diseño. [[slnc 1500]] \
         Después preparamos la demo para el cliente.",
        &dir,
    )
    .expect("could not generate the audio with say (is the Spanish Eddy voice missing?)");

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

    assert_eq!(texts.len(), 2, "expected two phrases: {texts:?}");
    let first = words(&texts[0]);
    let second = words(&texts[1]);
    for w in ["presupuesto", "equipo", "diseño"] {
        assert!(first.iter().any(|x| x == w), "missing \"{w}\" in {:?}", texts[0]);
    }
    for w in ["demo", "cliente"] {
        assert!(second.iter().any(|x| x == w), "missing \"{w}\" in {:?}", texts[1]);
    }
}

/// "Import audio" (D39) with the real engine: an m4a voice memo, like the iPhone's,
/// goes through the decoder, the VAD and Parakeet along the same path as the app.
#[test]
#[ignore = "needs the downloaded models and macOS"]
fn imported_m4a_voice_note_is_transcribed() {
    let dir = std::env::temp_dir().join(format!("mn-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let aiff = dir.join("note.aiff");
    let m4a = dir.join("note.m4a");
    let text = "Buenos días. Hoy repasamos el presupuesto del proyecto. \
                El jueves enviamos la propuesta al cliente.";
    let said = Command::new("say").args(["-v", VOICE, "-o"]).arg(&aiff).arg(text).status();
    if !said.map(|s| s.success()).unwrap_or(false) {
        eprintln!("Voice {VOICE} not available: skipping");
        return;
    }
    assert!(Command::new("afconvert")
        .args(["-f", "m4af", "-d", "aac"])
        .arg(&aiff)
        .arg(&m4a)
        .status()
        .unwrap()
        .success());

    let audio = nokoe_lib::audio::import::decode_16k(&m4a).unwrap();
    let engine = ParakeetEngine::load(&models::parakeet_dir(&models_dir())).expect("model");
    let (handle, thread) = nokoe_lib::transcription::worker::spawn(Box::new(engine));
    let vad = nokoe_lib::transcription::offline::silero_vad(&models_dir()).unwrap();
    let segments = nokoe_lib::transcription::offline::transcribe(
        &handle,
        vad,
        &audio,
        nokoe_lib::audio::Channel::System,
        |_| {},
    )
    .unwrap();
    handle.shutdown();
    thread.join().unwrap();

    let all: Vec<String> = segments.iter().flat_map(|s| words(&s.text)).collect();
    for w in ["presupuesto", "jueves", "cliente"] {
        assert!(all.iter().any(|x| x == w), "missing \"{w}\" in {segments:?}");
    }
    std::fs::remove_dir_all(dir).ok();
}

/// The Whisper Large v3 Turbo model, or `None` if it is not downloaded (Models section).
#[cfg(target_os = "macos")]
fn whisper_turbo() -> Option<std::path::PathBuf> {
    let model = models::whisper_model_path(&models_dir(), "whisper-large-v3-turbo").unwrap();
    if !model.exists() {
        eprintln!("{} is missing: skipping", model.display());
        return None;
    }
    Some(model)
}

/// `text` said by a macOS voice, or `None` if the voice is not installed.
#[cfg(target_os = "macos")]
fn said(voice: &str, text: &str) -> Option<Vec<f32>> {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let aiff = std::env::temp_dir().join(format!("mn-said-{}-{n}.aiff", std::process::id()));
    let said = Command::new("say").args(["-v", voice, "-o"]).arg(&aiff).arg(text).status();
    if !said.map(|s| s.success()).unwrap_or(false) {
        eprintln!("Voice {voice} not available: skipping");
        return None;
    }
    let samples = nokoe_lib::audio::import::decode_16k(&aiff).unwrap();
    std::fs::remove_file(aiff).ok();
    Some(samples)
}

/// Whisper (D40) in Catalan with the macOS Catalan voice, which Parakeet does not understand.
/// Also needs the Whisper Large v3 Turbo model downloaded (Models section).
#[cfg(target_os = "macos")]
#[test]
#[ignore = "needs the downloaded models, Whisper Turbo included, and macOS"]
fn whisper_transcribes_catalan() {
    let Some(model) = whisper_turbo() else { return };
    let text = "Bon dia a tothom. Avui revisarem el pressupost del segon trimestre.";
    let Some(audio) = said("Montse", text) else { return };
    let engine = nokoe_lib::transcription::WhisperSpeechEngine::load(&model, Some("ca".into())).unwrap();
    let (handle, thread) = nokoe_lib::transcription::worker::spawn(Box::new(engine));
    let vad = nokoe_lib::transcription::offline::silero_vad(&models_dir()).unwrap();
    let started = std::time::Instant::now();
    let segments = nokoe_lib::transcription::offline::transcribe(
        &handle,
        vad,
        &audio,
        nokoe_lib::audio::Channel::System,
        |_| {},
    )
    .unwrap();
    handle.shutdown();
    thread.join().unwrap();
    eprintln!("{:?} in {} ms", segments.iter().map(|s| &s.text).collect::<Vec<_>>(), started.elapsed().as_millis());

    let all: Vec<String> = segments.iter().flat_map(|s| words(&s.text)).collect();
    for w in ["bon", "dia", "pressupost", "trimestre"] {
        assert!(all.iter().any(|x| x == w), "missing \"{w}\" in {segments:?}");
    }
}

/// Whisper on automatic writes, letter by letter, what whisper.cpp writes when it detects the
/// language itself, and takes much less for a sentence in the language of the one before:
/// whisper.cpp encodes it twice. It runs whisper.cpp through `transcribe-rs`, so it also shows
/// if the settings copied from there have changed.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "needs the downloaded models, Whisper Turbo included, and macOS"]
fn whisper_on_automatic_writes_what_whisper_cpp_does_in_less_time() {
    use nokoe_lib::transcription::clean_whisper_text;
    use transcribe_rs::whisper_cpp::{WhisperEngine, WhisperInferenceParams};

    let Some(model) = whisper_turbo() else { return };
    let catalan = ["Avui revisarem el pressupost del segon trimestre.", "Les obres del magatzem encara no han començat."]
        .map(|text| said("Montse", text));
    let spanish = "Hoy vamos a revisar el presupuesto del segundo trimestre y las obras del almacén.";
    let Some(spanish) = said("Mónica", spanish) else { return };
    let [Some(first), Some(second)] = catalan else { return };
    // More than 30 seconds, which whisper.cpp encodes in two parts. It detects one language,
    // in the first 30 seconds, which are mostly in Catalan. The sentence before is in Spanish,
    // and long enough to decide the language this one starts in, so it has to start again.
    let mut long = first.repeat(1 + 24 * 16_000 / first.len());
    long.extend(spanish.repeat(1 + 15 * 16_000 / spanish.len()));

    let mut detecting = WhisperEngine::load(&model).unwrap();
    let mut automatic = nokoe_lib::transcription::WhisperSpeechEngine::load(&model, None).unwrap();
    let sentences =
        [(&first, false), (&second, true), (&spanish, false), (&long, false), (&first, true), (&second, true)];
    for (samples, language_of_the_last) in sentences {
        let started = std::time::Instant::now();
        let expected = detecting.transcribe_with(samples, &WhisperInferenceParams::default()).unwrap();
        let detecting_ms = started.elapsed().as_millis();
        let started = std::time::Instant::now();
        let text = automatic.transcribe(samples).unwrap();
        let automatic_ms = started.elapsed().as_millis();
        eprintln!("{text:?} in {automatic_ms} ms, and {detecting_ms} ms detecting first");
        assert_eq!(text, clean_whisper_text(&expected.text));
        let encoded_once = automatic_ms * 4 < detecting_ms * 3;
        assert_eq!(encoded_once, language_of_the_last, "{automatic_ms} ms, and {detecting_ms} ms detecting first");
    }
}
