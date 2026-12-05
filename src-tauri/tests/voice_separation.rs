//! End-to-end voice separation on a saved meeting: two `say` voices taking turns,
//! as `system.wav`, and one phrase per turn in the transcript.
//!
//! Ignored by default: needs the voice separation models and macOS.
//!
//! ```sh
//! cargo test --test voice_separation -- --ignored
//! ```

use std::path::PathBuf;
use std::process::Command;

use chrono::Local;
use meeting_notes_lib::audio::{wav, Channel};
use meeting_notes_lib::diarization::diarize_saved;
use meeting_notes_lib::meetings::{MeetingStore, Segment};
use meeting_notes_lib::models;

fn models_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
        .join("Library/Application Support/com.meetingnotes.desktop/models")
}

/// 16 kHz audio of a phrase spoken with a macOS voice.
fn speak(voice: &str, text: &str, dir: &std::path::Path) -> Vec<f32> {
    let aiff = dir.join("voice.aiff");
    let out = dir.join("voice.wav");
    assert!(Command::new("say").args(["-v", voice, "-o"]).arg(&aiff).arg(text).status().unwrap().success());
    assert!(Command::new("afconvert")
        .args(["-f", "WAVE", "-d", "LEI16@16000", "-c", "1"])
        .arg(&aiff)
        .arg(&out)
        .status()
        .unwrap()
        .success());
    wav::read_mono(&out).unwrap().0
}

#[test]
#[ignore = "needs the voice separation models and macOS"]
fn two_voices_get_two_speakers_in_the_transcript() {
    assert!(models::status(&models_dir()).diarization_ready, "the voice separation models are missing");
    let root = std::env::temp_dir().join(format!("mn-voices-{}", std::process::id()));
    let store = MeetingStore::new(root.clone());
    let (meta, dir) = store.create(Local::now()).unwrap();

    let turns = [
        ("Eddy (Español (España))", "Buenos días. Hoy repasamos el presupuesto del trimestre y las tareas pendientes del equipo."),
        ("Mónica (Español (España))", "Perfecto. Yo me encargo de la captura de audio y la tendré lista el jueves por la tarde."),
        ("Eddy (Español (España))", "Genial. ¿Alguien ha revisado las cifras que mandó el equipo financiero la semana pasada?"),
        ("Mónica (Español (España))", "Sí, las revisé ayer. Hay un error en las licencias, pero lo corrigen hoy mismo."),
    ];
    let mut audio: Vec<f32> = Vec::new();
    let mut segments = Vec::new();
    for (i, (voice, text)) in turns.iter().enumerate() {
        let start_ms = audio.len() as u64 / 16;
        audio.extend(speak(voice, text, &dir));
        segments.push(Segment {
            id: format!("system-{i}"),
            channel: Channel::System,
            start_ms,
            end_ms: audio.len() as u64 / 16,
            text: text.to_string(),
            echo: false,
            speaker: None,
        });
        audio.extend(std::iter::repeat_n(0.0, 8_000));
    }
    let mut rec = wav::WavRecorder::create(&dir.join("system.wav"), 16_000).unwrap();
    rec.write(&audio).unwrap();
    rec.finalize().unwrap();
    store.save_transcript(&meta.id, &segments).unwrap();

    let count = diarize_saved(&store, &models_dir(), &meta.id, "").unwrap();
    let speakers: Vec<Option<u32>> = store.load_transcript(&meta.id).unwrap().iter().map(|s| s.speaker).collect();
    std::fs::remove_dir_all(&root).ok();

    assert_eq!(count, 2, "{speakers:?}");
    assert_eq!(speakers[0], speakers[2], "Eddy says the 1st and 3rd: {speakers:?}");
    assert_eq!(speakers[1], speakers[3], "Mónica says the 2nd and 4th: {speakers:?}");
    assert_ne!(speakers[0], speakers[1], "{speakers:?}");
}
