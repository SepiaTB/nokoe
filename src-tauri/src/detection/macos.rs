//! Which processes are using the microphone right now, from Core Audio's process
//! list (macOS 14 or later; the app needs 14.6). It needs no permission: it says who
//! uses the microphone, not what it hears. See `docs/research/16-meeting-detection.md`.

use std::ffi::c_void;
use std::ptr::NonNull;

use objc2_core_audio::{
    kAudioHardwarePropertyProcessObjectList, kAudioObjectPropertyElementMain, kAudioObjectPropertyScopeGlobal,
    kAudioObjectSystemObject, kAudioProcessPropertyBundleID, kAudioProcessPropertyIsRunningInput,
    AudioObjectGetPropertyData, AudioObjectGetPropertyDataSize, AudioObjectID, AudioObjectPropertyAddress,
    AudioObjectPropertySelector,
};
use objc2_core_foundation::{CFRetained, CFString};

fn address(selector: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress {
        mSelector: selector,
        mScope: kAudioObjectPropertyScopeGlobal,
        mElement: kAudioObjectPropertyElementMain,
    }
}

/// The audio process objects, or an empty list if Core Audio does not answer.
fn process_objects() -> Vec<AudioObjectID> {
    let system = kAudioObjectSystemObject as AudioObjectID;
    let addr = address(kAudioHardwarePropertyProcessObjectList);
    let mut size: u32 = 0;
    // SAFETY: valid pointers to locals; no qualifier.
    let status = unsafe {
        AudioObjectGetPropertyDataSize(system, NonNull::from(&addr), 0, std::ptr::null(), NonNull::from(&mut size))
    };
    if status != 0 || size == 0 {
        return Vec::new();
    }
    let mut ids: Vec<AudioObjectID> = vec![0; size as usize / std::mem::size_of::<AudioObjectID>()];
    // SAFETY: the buffer holds `size` bytes, as Core Audio asked for.
    let status = unsafe {
        AudioObjectGetPropertyData(
            system,
            NonNull::from(&addr),
            0,
            std::ptr::null(),
            NonNull::from(&mut size),
            NonNull::new_unchecked(ids.as_mut_ptr().cast::<c_void>()),
        )
    };
    if status != 0 {
        return Vec::new();
    }
    ids.truncate(size as usize / std::mem::size_of::<AudioObjectID>());
    ids
}

fn is_running_input(process: AudioObjectID) -> bool {
    let addr = address(kAudioProcessPropertyIsRunningInput);
    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: a `u32` property read into a `u32`.
    let status = unsafe {
        AudioObjectGetPropertyData(
            process,
            NonNull::from(&addr),
            0,
            std::ptr::null(),
            NonNull::from(&mut size),
            NonNull::from(&mut value).cast(),
        )
    };
    status == 0 && value != 0
}

fn bundle_id(process: AudioObjectID) -> Option<String> {
    let addr = address(kAudioProcessPropertyBundleID);
    let mut value: *const CFString = std::ptr::null();
    let mut size = std::mem::size_of::<*const CFString>() as u32;
    // SAFETY: the property is a `CFStringRef` the caller owns (a +1 reference).
    let status = unsafe {
        AudioObjectGetPropertyData(
            process,
            NonNull::from(&addr),
            0,
            std::ptr::null(),
            NonNull::from(&mut size),
            NonNull::from(&mut value).cast(),
        )
    };
    if status != 0 {
        return None;
    }
    // SAFETY: a +1 reference handed over by Core Audio, released when dropped.
    let string = unsafe { CFRetained::from_raw(NonNull::new(value as *mut CFString)?) };
    let id = string.to_string();
    (!id.is_empty()).then_some(id)
}

/// Bundle ids of the processes capturing from an input device (the microphone) now.
pub fn apps_using_microphone() -> Vec<String> {
    process_objects().into_iter().filter(|&p| is_running_input(p)).filter_map(bundle_id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against the real system (ignored: a headless machine may have no audio
    /// processes). `cargo test --lib detection::macos -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn reads_the_audio_processes_of_this_mac() {
        let processes = process_objects();
        assert!(!processes.is_empty(), "Core Audio listed no processes");
        let named: Vec<String> = processes.iter().filter_map(|&p| bundle_id(p)).collect();
        assert!(!named.is_empty(), "no bundle ids read");
        println!("{} audio processes, {} with a bundle id", processes.len(), named.len());
        println!("using the microphone: {:?}", apps_using_microphone());
    }
}
