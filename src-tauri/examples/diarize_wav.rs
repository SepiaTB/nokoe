//! Separación de voces sobre una reunión ya grabada: lee `system.wav` y
//! `transcript.jsonl` de la carpeta y muestra quién dice cada frase.
//!
//! ```sh
//! cargo run --release --example diarize_wav -- <carpeta de la reunión> [--umbral 0.5] [--personas N]
//! ```
//!
//! Necesita los modelos en `.../models/diarizacion/` (segmentation-3.0.onnx y
//! wespeaker_en_voxceleb_CAM++.onnx).

use std::path::PathBuf;
use std::time::Instant;

use meeting_notes_lib::audio::wav;
use meeting_notes_lib::diarization::{assign, DiarizeOptions, Diarizer};
use meeting_notes_lib::meetings::Segment;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = PathBuf::from(args.first().expect("falta la carpeta de la reunión"));
    let options = DiarizeOptions {
        threshold: arg(&args, "--umbral").map(|v| v.parse().unwrap()).unwrap_or(0.5),
        max_speakers: arg(&args, "--personas").map(|v| v.parse().unwrap()),
    };
    let models = PathBuf::from(std::env::var("HOME")?)
        .join("Library/Application Support/com.meetingnotes.desktop/models");

    let (audio, rate) = wav::read_mono(&dir.join("system.wav"))?;
    anyhow::ensure!(rate == 16_000, "se esperaba un WAV a 16 kHz");
    let segments: Vec<Segment> = std::fs::read_to_string(dir.join("transcript.jsonl"))?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;

    let t = Instant::now();
    let mut diarizer = Diarizer::load(&models)?;

    // --tramos 230-235.3,240-250: similitud entre las huellas de esos tramos.
    if let Some(list) = arg(&args, "--tramos") {
        let mut embs = Vec::new();
        for r in list.split(',') {
            let (a, b) = r.split_once('-').unwrap();
            let (a, b): (f32, f32) = (a.parse()?, b.parse()?);
            let chunk = &audio[(a * 16_000.0) as usize..(b * 16_000.0) as usize];
            let e = diarizer.embed(chunk)?.unwrap();
            println!("{r}: {} valores, primeros {:?}", e.len(), &e[..4]);
            embs.push(e);
        }
        for e in &embs {
            let row: Vec<String> = embs.iter().map(|f| format!("{:>5.2}", e.iter().zip(f).map(|(x, y)| x * y).sum::<f32>())).collect();
            println!("{}", row.join(" "));
        }
        return Ok(());
    }

    // --trozos A B: similitud entre huellas de trozos fijos de 5 s entre A y B segundos.
    if let Some(a) = arg(&args, "--trozos") {
        let a: usize = a.parse()?;
        let b: usize = args[args.iter().position(|x| x == "--trozos").unwrap() + 2].parse()?;
        let mut embs = Vec::new();
        let step: usize = arg(&args, "--paso").map(|v| v.parse().unwrap()).unwrap_or(5);
        for s in (a..b).step_by(step) {
            let chunk = &audio[s * 16_000..((s + 5) * 16_000).min(audio.len())];
            embs.push((s, diarizer.embed(chunk)?.unwrap()));
        }
        for (s, e) in &embs {
            let row: Vec<String> = embs.iter().map(|(_, f)| format!("{:>4.1}", e.iter().zip(f).map(|(x, y)| x * y).sum::<f32>())).collect();
            println!("{s:>4}s {}", row.join(" "));
        }
        return Ok(());
    }

    // --turnos: turnos sin identificar, su grupo y la similitud con cada grupo.
    if args.iter().any(|a| a == "--turnos") {
        let (raw, emb) = diarizer.turns_with_embeddings(&audio)?;
        let labels = meeting_notes_lib::diarization::cluster(
            &emb.iter().map(|(_, e)| e.clone()).collect::<Vec<_>>(),
            options,
        );
        let groups = labels.iter().max().map(|m| m + 1).unwrap_or(0);
        let centroid = |g: usize| {
            let members: Vec<&Vec<f32>> = emb.iter().zip(&labels).filter(|(_, l)| **l == g).map(|((_, e), _)| e).collect();
            let mut c = vec![0.0f32; members[0].len()];
            for m in &members { for (a, b) in c.iter_mut().zip(m.iter()) { *a += b; } }
            let n = c.iter().map(|x| x * x).sum::<f32>().sqrt();
            c.iter().map(|x| x / n).collect::<Vec<f32>>()
        };
        let cents: Vec<Vec<f32>> = (0..groups).map(centroid).collect();
        for (k, ((i, e), l)) in emb.iter().zip(&labels).enumerate().take(60) {
            let t = raw[*i];
            let sims: Vec<String> = cents.iter().map(|c| format!("{:.2}", c.iter().zip(e).map(|(a, b)| a * b).sum::<f32>())).collect();
            println!("#{k:02} {:>6.1}-{:>6.1}s ({:>4.1}s) local {:>3} → grupo {l} · similitud {:?}", t.start_ms as f32 / 1000.0, t.end_ms as f32 / 1000.0, (t.end_ms - t.start_ms) as f32 / 1000.0, t.speaker, sims);
        }
        return Ok(());
    }
    let turns = diarizer.diarize(&audio, options)?;
    let elapsed = t.elapsed();

    let speakers = turns.iter().map(|t| t.speaker).max().map(|m| m + 1).unwrap_or(0);
    println!(
        "{:.0} s de audio en {:.1} s · {} turnos · {speakers} personas (umbral {}, máximo {:?})",
        audio.len() as f32 / 16_000.0,
        elapsed.as_secs_f32(),
        turns.len(),
        options.threshold,
        options.max_speakers
    );
    for s in 0..speakers {
        let ms: u64 = turns.iter().filter(|t| t.speaker == s).map(|t| t.end_ms - t.start_ms).sum();
        println!("  Persona {}: {:.0} s", s + 1, ms as f32 / 1000.0);
    }

    let system: Vec<Segment> = segments.into_iter().filter(|s| s.channel.as_str() == "system").collect();
    let who = assign(&system, &turns);
    let limit = arg(&args, "--frases").map(|v| v.parse().unwrap()).unwrap_or(usize::MAX);
    for (s, w) in system.iter().zip(&who).take(limit) {
        let label = w.map(|p| format!("Persona {}", p + 1)).unwrap_or_else(|| "—".into());
        let secs = s.start_ms / 1000;
        println!("[{:02}:{:02}] {label:>9}: {}", secs / 60, secs % 60, s.text);
    }
    Ok(())
}
