//! Which processes are using the microphone right now, on Windows (D64): the active audio
//! sessions of every capture endpoint (WASAPI), named by their executable. It needs no
//! permission: it says who uses the microphone, not what it hears. See
//! `docs/research/16-meeting-detection.md`.

use std::collections::HashMap;

use windows::core::Interface;
use windows::Win32::Foundation::{CloseHandle, RPC_E_CHANGED_MODE, S_OK};
use windows::Win32::Media::Audio::{
    eCapture, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

use super::{exe_name_from_wide, owner_exe, ProcessEntry};

/// Starts COM on the polling thread, once. A thread that already has COM in another mode
/// (`RPC_E_CHANGED_MODE`) can still use it. Never undone: the thread lives as long as the app.
pub fn init_thread() {
    // SAFETY: no reserved pointer; called once, on the detection thread.
    let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    if result.is_err() && result != RPC_E_CHANGED_MODE {
        log::warn!("Meeting detection: COM did not start ({result:?})");
    }
}

/// The process ids of the active audio sessions of every active capture endpoint, not only
/// the default one (Teams can use a headset that is not the default microphone), without
/// the system sounds session.
fn capture_session_pids() -> windows::core::Result<Vec<u32>> {
    let mut pids = Vec::new();
    // SAFETY: COM calls on interfaces the windows crate releases when dropped; COM was
    // started on this thread by `init_thread`.
    unsafe {
        let enumerator = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let devices = enumerator.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        for i in 0..devices.GetCount()? {
            // A device that fails (unplugged since it was listed) is skipped, not the whole list.
            let Ok(device) = devices.Item(i) else { continue };
            let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
            let Ok(sessions) = manager.GetSessionEnumerator() else { continue };
            let Ok(count) = sessions.GetCount() else { continue };
            for j in 0..count {
                let Ok(session) = sessions.GetSession(j) else { continue };
                if session.GetState().ok() != Some(AudioSessionStateActive) {
                    continue;
                }
                let Ok(session) = session.cast::<IAudioSessionControl2>() else { continue };
                if session.IsSystemSoundsSession() == S_OK {
                    continue;
                }
                match session.GetProcessId() {
                    Ok(pid) if pid != 0 => pids.push(pid),
                    _ => {}
                }
            }
        }
    }
    Ok(pids)
}

/// Every running process: its executable name in lowercase and its parent. Empty if
/// Windows does not answer.
fn process_table() -> HashMap<u32, ProcessEntry> {
    let mut table = HashMap::new();
    // SAFETY: a snapshot handle closed at the end, and an entry whose `dwSize` is set as
    // the API requires.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return table };
        let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next.is_ok() {
            table.insert(
                entry.th32ProcessID,
                ProcessEntry { exe: exe_name_from_wide(&entry.szExeFile), parent: entry.th32ParentProcessID },
            );
            next = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
    }
    table
}

/// Executable names (lowercase) of the processes capturing from a microphone now, a
/// WebView2 process counted as the app that started it.
pub fn apps_using_microphone() -> Vec<String> {
    let pids = match capture_session_pids() {
        Ok(pids) => pids,
        Err(e) => {
            log::debug!("Meeting detection: could not read the audio sessions ({e})");
            return Vec::new();
        }
    };
    if pids.is_empty() {
        return Vec::new();
    }
    let processes = process_table();
    let mut names: Vec<String> = pids.iter().filter_map(|&pid| owner_exe(pid, &processes)).collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against the real system (ignored: it needs a Windows audio system).
    /// `cargo test --lib detection::wasapi -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn reads_the_audio_sessions_of_this_pc() {
        init_thread();
        let pids = capture_session_pids();
        assert!(pids.is_ok(), "WASAPI did not answer: {pids:?}");
        let processes = process_table();
        for pid in pids.unwrap() {
            let raw = processes.get(&pid).map(|p| p.exe.as_str()).unwrap_or("?");
            println!("pid {pid}: {raw}, counts as {:?}", owner_exe(pid, &processes));
        }
        println!("using the microphone: {:?}", apps_using_microphone());
    }
}
