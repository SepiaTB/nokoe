//! A short test of the microphone and the system audio for the first-run setup (D84).
//! Opening each source is what makes macOS ask for its permission; a denied system
//! audio permission gives silence, not an error, so the result says what was heard.

use std::time::{Duration, Instant};

use serde::Serialize;

use super::{capture, level, Channel};

pub const TEST_DURATION: Duration = Duration::from_secs(6);
/// Meter level (see `level::meter_level`) above which a source counts as heard:
/// about -45 dBFS, above a quiet room.
pub const HEARD_LEVEL: f32 = 0.25;

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SourceCheck {
    pub opened: bool,
    pub heard: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioCheck {
    pub mic: SourceCheck,
    pub system: SourceCheck,
}

pub fn heard(peak: f32) -> bool {
    peak >= HEARD_LEVEL
}

/// The System Settings pane for `microphone` or `systemAudio`. Fixed addresses, so the
/// window cannot open anything else.
pub fn privacy_url(pane: &str) -> Option<&'static str> {
    match pane {
        "microphone" => Some("x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"),
        "systemAudio" => Some("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"),
        _ => None,
    }
}

/// Opens both sources for `duration`, reports their meter levels every 100 ms, and
/// returns whether each one opened and heard sound above `HEARD_LEVEL`.
pub fn check_sources(microphone: &str, duration: Duration, mut on_levels: impl FnMut(f32, f32)) -> AudioCheck {
    let mut result = AudioCheck::default();
    let mut opened = Vec::new();
    let mut mic_rx = None;
    let mut system_rx = None;

    for channel in Channel::ALL {
        let (tx, rx) = crossbeam_channel::unbounded();
        match capture::open_source(channel, microphone, tx, move |e| {
            log::warn!("Sound test ({}): {e}", channel.as_str());
        }) {
            Ok(source) => {
                opened.push(source);
                match channel {
                    Channel::Mic => {
                        result.mic.opened = true;
                        mic_rx = Some(rx);
                    }
                    Channel::System => {
                        result.system.opened = true;
                        system_rx = Some(rx);
                    }
                }
            }
            Err(e) => {
                let message = format!("{e:#}");
                match channel {
                    Channel::Mic => result.mic.error = Some(message),
                    Channel::System => result.system.error = Some(message),
                }
            }
        }
    }

    let mut mic_peak = 0.0f32;
    let mut system_peak = 0.0f32;
    let started = Instant::now();
    while started.elapsed() < duration {
        std::thread::sleep(Duration::from_millis(100));
        let mut mic_now = 0.0f32;
        if let Some(rx) = &mic_rx {
            for chunk in rx.try_iter() {
                mic_now = mic_now.max(level::meter_level(level::rms(&chunk)));
            }
        }
        let mut system_now = 0.0f32;
        if let Some(rx) = &system_rx {
            for chunk in rx.try_iter() {
                system_now = system_now.max(level::meter_level(level::rms(&chunk)));
            }
        }
        mic_peak = mic_peak.max(mic_now);
        system_peak = system_peak.max(system_now);
        on_levels(mic_now, system_now);
    }

    drop(opened);
    if result.mic.opened {
        result.mic.heard = heard(mic_peak);
    }
    if result.system.opened {
        result.system.heard = heard(system_peak);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_is_heard_above_the_threshold() {
        assert!(!heard(0.0));
        assert!(heard(HEARD_LEVEL));
        assert!(!heard(level::meter_level(level::rms(&[0.001; 160]))));
    }

    #[test]
    fn only_the_two_privacy_panes_open() {
        assert!(privacy_url("microphone").is_some_and(|u| u.starts_with("x-apple.systempreferences:")));
        assert!(privacy_url("systemAudio").is_some_and(|u| u.starts_with("x-apple.systempreferences:")));
        assert_eq!(privacy_url(""), None);
        assert_eq!(privacy_url("Microphone"), None);
        assert_eq!(privacy_url("https://example.com"), None);
    }
}
