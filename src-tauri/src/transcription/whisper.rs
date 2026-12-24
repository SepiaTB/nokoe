//! Whisper with whisper.cpp (D40), for Catalan and other languages Parakeet doesn't know.
//! It uses the GPU (Metal) on macOS and the CPU on Windows.
//!
//! Left to detect the language, whisper.cpp encodes the sentence, decodes one token to see
//! the language, and encodes the same sentence again to transcribe it. The encoder is most
//! of the time a sentence takes. So, on automatic, it is told the language of an earlier
//! sentence, and the real one is detected as soon as the sentence is encoded, in the same
//! way. If it is the same, the transcription goes on with what is already encoded. If not,
//! it stops there and starts again in the language detected, which takes as long as leaving
//! it to whisper.cpp. The language is always the one whisper.cpp would detect.

use std::cell::Cell;
use std::ffi::c_void;
use std::path::Path;

use anyhow::{anyhow, Result};
use whisper_rs::{whisper_rs_sys, WhisperState, WhisperSysContext, WhisperSysState, WhisperTokenId};

use super::{clean_whisper_text, SpeechEngine};

/// 1.1 seconds at 16 kHz.
const MIN_WHISPER_SAMPLES: usize = 17_600;

/// 3 seconds at 16 kHz. Whisper often mistakes the language of a shorter sentence, so one
/// does not replace a guess that comes from a longer one.
const SURE_LANGUAGE_SAMPLES: usize = 48_000;

pub struct WhisperSpeechEngine {
    whisper: LoadedWhisper,
    /// Language code ("ca", "es"...) or `None` to auto-detect it.
    language: Option<String>,
    guess: LanguageGuess,
}

impl WhisperSpeechEngine {
    pub fn load(model_file: &Path, language: Option<String>) -> Result<Self> {
        Ok(Self { whisper: LoadedWhisper::load(model_file)?, language, guess: LanguageGuess::default() })
    }
}

impl SpeechEngine for WhisperSpeechEngine {
    fn name(&self) -> &'static str {
        "Whisper"
    }

    fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
        // Whisper needs at least one second of audio: shorter phrases are padded
        // with silence.
        let padded;
        let input = if samples.len() < MIN_WHISPER_SAMPLES {
            padded = [samples, &vec![0.0; MIN_WHISPER_SAMPLES - samples.len()]].concat();
            &padded[..]
        } else {
            samples
        };
        let text = transcribe_sentence(&mut self.whisper, self.language.as_deref(), &mut self.guess, input)?;
        Ok(clean_whisper_text(&text))
    }
}

/// On automatic, the language to try first with the next sentence.
struct LanguageGuess {
    language: &'static str,
    /// It comes from a sentence of `SURE_LANGUAGE_SAMPLES` or more.
    sure: bool,
}

impl Default for LanguageGuess {
    /// For the first sentence, any language will do: a wrong one costs nothing.
    fn default() -> Self {
        Self { language: "en", sure: false }
    }
}

/// What `transcribe_sentence` needs from whisper.cpp, so it can be tested without a model.
trait Whisper {
    fn transcribe_in(&mut self, samples: &[f32], language: &str) -> Result<String>;
    /// Transcribes in `language` if it is the one whisper.cpp detects. If not, it stops
    /// before writing any text.
    fn transcribe_if_in(&mut self, samples: &[f32], language: &str) -> Result<Attempt>;
}

#[derive(Debug, PartialEq, Eq)]
enum Attempt {
    Text(String),
    /// The sentence is in this other language.
    OtherLanguage(&'static str),
}

/// Transcribes a sentence in the `pinned` language or, without one, in the language
/// whisper.cpp detects, trying `guess` first.
fn transcribe_sentence(
    whisper: &mut impl Whisper,
    pinned: Option<&str>,
    guess: &mut LanguageGuess,
    samples: &[f32],
) -> Result<String> {
    if let Some(language) = pinned {
        return whisper.transcribe_in(samples, language);
    }
    let attempt = whisper.transcribe_if_in(samples, guess.language)?;
    let language = match attempt {
        Attempt::Text(_) => guess.language,
        Attempt::OtherLanguage(language) => language,
    };
    let sure = samples.len() >= SURE_LANGUAGE_SAMPLES;
    if sure || !guess.sure {
        *guess = LanguageGuess { language, sure };
    }
    match attempt {
        Attempt::Text(text) => Ok(text),
        Attempt::OtherLanguage(language) => whisper.transcribe_in(samples, language),
    }
}

/// A Whisper model in whisper.cpp.
struct LoadedWhisper {
    /// whisper.cpp's state; it keeps the model alive and frees both when dropped.
    state: WhisperState,
    /// The token every transcription starts with; the model answers it with the language.
    start_token: WhisperTokenId,
    /// The token of each language.
    language_tokens: Vec<(&'static str, usize)>,
}

impl LoadedWhisper {
    fn load(model_file: &Path) -> Result<Self> {
        let failed = |error: String| anyhow!(tr!("errors.whisperLoad", error = error));
        if !model_file.exists() {
            return Err(failed(format!("model not found: {}", model_file.display())));
        }
        let mut params = whisper_rs::WhisperContextParameters::default();
        params.use_gpu = true;
        params.flash_attn = true;
        params.gpu_device = transcribe_rs::whisper_cpp::gpu::auto_select_gpu_device();
        let context = whisper_rs::WhisperContext::new_with_params(model_file, params).map_err(|e| failed(e.to_string()))?;
        let state = context.create_state().map_err(|e| failed(e.to_string()))?;
        let language_tokens = (0..=whisper_rs::get_lang_max_id())
            .filter_map(|id| Some((whisper_rs::get_lang_str(id)?, usize::try_from(context.token_lang(id)).ok()?)))
            .collect();
        Ok(Self { state, start_token: context.token_sot(), language_tokens })
    }
}

impl Whisper for LoadedWhisper {
    fn transcribe_in(&mut self, samples: &[f32], language: &str) -> Result<String> {
        run(&mut self.state, samples, language, None)
    }

    fn transcribe_if_in(&mut self, samples: &[f32], language: &str) -> Result<Attempt> {
        let check = LanguageCheck {
            expected: language,
            start_token: self.start_token,
            language_tokens: &self.language_tokens,
            context: Cell::new(std::ptr::null_mut()),
            state: Cell::new(std::ptr::null_mut()),
            detected: Cell::new(None),
        };
        let result = run(&mut self.state, samples, language, Some(&check));
        match check.detected.get() {
            Some(detected) if detected != language => Ok(Attempt::OtherLanguage(detected)),
            Some(_) => result.map(Attempt::Text),
            None => Err(result.err().unwrap_or_else(|| transcription_error("no language detected"))),
        }
    }
}

/// Runs whisper.cpp over a sentence. With `check`, it ends in an error as soon as the
/// language detected is not the one expected.
fn run(state: &mut WhisperState, samples: &[f32], language: &str, check: Option<&LanguageCheck>) -> Result<String> {
    // The same settings as transcribe-rs 0.3.12's `WhisperEngine::infer` (MIT, Copyright (c)
    // 2025 Ilya Stupakov).
    let mut params = whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::BeamSearch { beam_size: 3, patience: -1.0 });
    params.set_language(Some(language));
    params.set_translate(false);
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_suppress_blank(true);
    params.set_suppress_nst(true);
    params.set_no_speech_thold(0.2);
    params.set_no_context(true);
    if let Some(check) = check {
        let data = std::ptr::from_ref(check).cast_mut().cast::<c_void>();
        // SAFETY: both callbacks need a `LanguageCheck` as their data, which is what they get,
        // and it outlives `full`, the only call that uses `params`. whisper.cpp calls them on
        // the thread that called `full` and gives `before_encoding` the run's own context and
        // state before it runs the encoder, so before the other callback. whisper-rs asks not
        // to change the state in them: `is_in_another_language` does, when the encoder has
        // finished and nothing else is using it.
        unsafe {
            params.set_start_encoder_callback(Some(before_encoding));
            params.set_start_encoder_callback_user_data(data);
            params.set_abort_callback(Some(is_in_another_language));
            params.set_abort_callback_user_data(data);
        }
    }
    state.full(params, samples).map_err(transcription_error)?;
    let mut text = String::new();
    for i in 0..state.full_n_segments() {
        if let Some(segment) = state.get_segment(i) {
            text.push_str(segment.to_str().map_err(transcription_error)?);
        }
    }
    Ok(text)
}

/// Detects the language of a sentence while whisper.cpp transcribes it: the data of
/// `before_encoding` and `is_in_another_language`.
struct LanguageCheck<'a> {
    expected: &'a str,
    start_token: WhisperTokenId,
    language_tokens: &'a [(&'static str, usize)],
    /// The run's own context and state, set by `before_encoding`.
    context: Cell<*mut WhisperSysContext>,
    state: Cell<*mut WhisperSysState>,
    detected: Cell<Option<&'static str>>,
}

/// whisper.cpp calls it before each run of the encoder: once per window of up to 30 seconds.
///
/// # Safety
/// `check` must point to a `LanguageCheck` that no other thread uses.
unsafe extern "C" fn before_encoding(context: *mut WhisperSysContext, state: *mut WhisperSysState, check: *mut c_void) -> bool {
    // SAFETY: the caller guarantees that it points to a `LanguageCheck`.
    let check = unsafe { &*check.cast::<LanguageCheck>() };
    check.context.set(context);
    check.state.set(state);
    true
}

/// whisper.cpp calls it after each run of the encoder and of the decoder, and stops if it
/// answers `true`. The first call comes when the start of the sentence is encoded and no text
/// is decoded yet: it detects the language there.
///
/// whisper.cpp does not document that a callback can run the decoder. It can in the version
/// `Cargo.lock` holds (`WHISPER_CPP_VERSION`): `whisper_full_with_state` empties the decoder's
/// memory and its batch before it decodes the first token. The scores do stay, and it reads
/// them for the probability that nobody speaks, but they are the ones its own detection
/// leaves. The real-model tests would show if another version worked differently.
///
/// When it stops here, whisper.cpp prints "failed to encode" to the terminal. Nothing failed.
///
/// # Safety
/// `check` must point to a `LanguageCheck` that no other thread uses. `before_encoding` must
/// have set its context and state, which must still be alive, and the encoder must have run.
unsafe extern "C" fn is_in_another_language(check: *mut c_void) -> bool {
    // SAFETY: the caller guarantees that it points to a `LanguageCheck`.
    let check = unsafe { &*check.cast::<LanguageCheck>() };
    if check.detected.get().is_none() {
        // SAFETY: the caller guarantees that the context and the state are set and alive, and
        // that the encoder has run.
        check.detected.set(unsafe { detect_language(check) });
    }
    check.detected.get() != Some(check.expected)
}

/// The language whisper.cpp detects in what its encoder has just left. It does the same as
/// `whisper_lang_auto_detect_with_state` after it encodes. `None` if the decoder fails.
///
/// # Safety
/// `check`'s context and state must be valid, and the state must have audio encoded.
unsafe fn detect_language(check: &LanguageCheck) -> Option<&'static str> {
    let (context, state) = (check.context.get(), check.state.get());
    // SAFETY: the caller guarantees both pointers and that there is audio encoded to decode.
    // `start_token` is one token, as said. After decoding one token, the state holds a score
    // for each token of the vocabulary.
    let scores = unsafe {
        let failed = whisper_rs_sys::whisper_decode_with_state(context, state, &check.start_token, 1, 0, whisper_threads());
        if failed != 0 {
            return None;
        }
        let tokens = usize::try_from(whisper_rs_sys::whisper_model_n_vocab(context)).ok()?;
        std::slice::from_raw_parts(whisper_rs_sys::whisper_get_logits_from_state(state), tokens)
    };
    most_likely_language(check.language_tokens, scores)
}

/// The language whose token has the highest score. `None` without languages or scores.
fn most_likely_language(tokens: &[(&'static str, usize)], scores: &[f32]) -> Option<&'static str> {
    tokens
        .iter()
        .filter_map(|&(code, token)| Some((code, *scores.get(token)?)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(code, _)| code)
}

fn transcription_error(error: impl std::fmt::Display) -> anyhow::Error {
    anyhow!(tr!("errors.transcriptionError", error = error))
}

/// whisper.cpp's own default number of threads.
fn whisper_threads() -> i32 {
    std::thread::available_parallelism().map_or(4, |n| n.get().min(4) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// whisper.cpp with sentences whose language is known. The first sample of each
    /// sentence is its number.
    struct FakeWhisper {
        /// The language whisper.cpp detects in each sentence.
        languages: Vec<&'static str>,
        /// Times the encoder ran for each sentence.
        encoded: Vec<u32>,
    }

    impl Whisper for FakeWhisper {
        fn transcribe_in(&mut self, samples: &[f32], language: &str) -> Result<String> {
            let sentence = samples[0] as usize;
            self.encoded[sentence] += 1;
            Ok(format!("{sentence} in {language}"))
        }

        fn transcribe_if_in(&mut self, samples: &[f32], language: &str) -> Result<Attempt> {
            let text = self.transcribe_in(samples, language)?;
            let detected = self.languages[samples[0] as usize];
            Ok(if detected == language { Attempt::Text(text) } else { Attempt::OtherLanguage(detected) })
        }
    }

    /// The texts of sentences given as language and seconds, and the times the encoder ran
    /// for each.
    fn transcribed(pinned: Option<&str>, sentences: &[(&'static str, usize)]) -> (Vec<String>, Vec<u32>) {
        let languages = sentences.iter().map(|(language, _)| *language).collect();
        let mut whisper = FakeWhisper { languages, encoded: vec![0; sentences.len()] };
        let mut guess = LanguageGuess::default();
        let texts = sentences
            .iter()
            .enumerate()
            .map(|(i, (_, seconds))| {
                transcribe_sentence(&mut whisper, pinned, &mut guess, &vec![i as f32; seconds * 16_000]).unwrap()
            })
            .collect();
        (texts, whisper.encoded)
    }

    #[test]
    fn whisper_cpp_is_the_version_checked() {
        // `is_in_another_language` relies on how whisper.cpp works inside, and no other test
        // that runs on GitHub would notice a change.
        assert_eq!(
            whisper_rs::WHISPER_CPP_VERSION,
            "1.8.3",
            "whisper.cpp has changed: run the real-model tests (docs/development.md) before updating this number"
        );
    }

    #[test]
    fn a_sentence_in_the_last_language_is_encoded_once() {
        let (texts, encoded) = transcribed(None, &[("ca", 5), ("ca", 5), ("ca", 5)]);
        assert_eq!(texts, ["0 in ca", "1 in ca", "2 in ca"]);
        // Nothing says the language of the first one.
        assert_eq!(encoded, [2, 1, 1]);
    }

    #[test]
    fn each_sentence_is_transcribed_in_its_own_language() {
        let (texts, encoded) = transcribed(None, &[("ca", 5), ("es", 5), ("es", 5), ("ca", 5)]);
        assert_eq!(texts, ["0 in ca", "1 in es", "2 in es", "3 in ca"]);
        assert_eq!(encoded, [2, 2, 1, 2]);
    }

    #[test]
    fn a_short_sentence_does_not_replace_the_language_of_a_longer_one() {
        // A short sentence that sounds Portuguese comes out in Portuguese, and that is all.
        let (texts, encoded) = transcribed(None, &[("ca", 3), ("pt", 2), ("ca", 5), ("ca", 2)]);
        assert_eq!(texts, ["0 in ca", "1 in pt", "2 in ca", "3 in ca"]);
        assert_eq!(encoded, [2, 2, 1, 1]);
        // With only short ones so far, the last one is the best guess there is.
        let (_, encoded) = transcribed(None, &[("pt", 2), ("ca", 2), ("ca", 2), ("ca", 5), ("ca", 2)]);
        assert_eq!(encoded, [2, 2, 1, 1, 1]);
    }

    #[test]
    fn a_pinned_language_is_used_whatever_the_sentence_sounds_like() {
        let (texts, encoded) = transcribed(Some("ca"), &[("es", 5), ("ca", 5), ("pt", 5)]);
        assert_eq!(texts, ["0 in ca", "1 in ca", "2 in ca"]);
        assert_eq!(encoded, [1, 1, 1]);
    }

    #[test]
    fn the_language_detected_is_the_one_whose_token_scores_highest() {
        let tokens = [("en", 1), ("es", 2), ("ca", 4)];
        // Token 3 is not a language, however high it scores.
        assert_eq!(most_likely_language(&tokens, &[9.0, -3.0, -1.5, 9.0, -1.0]), Some("ca"));
        assert_eq!(most_likely_language(&tokens, &[9.0, -3.0, -0.5, 9.0, -1.0]), Some("es"));
        assert_eq!(most_likely_language(&tokens, &[]), None);
    }
}
