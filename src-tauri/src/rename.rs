//! Moving from meeting-notes to Nekoe (D70).
//!
//! The app's identifier changed from `com.meetingnotes.desktop` to `app.nekoe`, and
//! with it the folders the system gives the app, the Keychain entry of the API keys
//! and the name of "Open at login". On the first launch as Nekoe, what the old app
//! left is moved over, so nothing is lost:
//!
//! - the data and settings folder, and the logs, entry by entry, never overwriting
//!   what the new folder already has;
//! - the API keys, from the old Keychain entry to the new one;
//! - "Open at login", if it was on.
//!
//! The microphone and system audio permissions cannot be moved: macOS ties them to
//! the identifier and asks again once.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

/// The identifier and the name of the app before D70.
pub const OLD_IDENTIFIER: &str = "com.meetingnotes.desktop";
pub const OLD_NAME: &str = "meeting-notes";

/// Where the old app kept what now lives in `new`: the same path with the old
/// identifier in place of the new one. `None` if `new` does not contain it.
pub fn old_path(new: &Path, identifier: &str) -> Option<PathBuf> {
    let mut found = false;
    let path = new
        .components()
        .map(|c| {
            if c.as_os_str() == identifier {
                found = true;
                PathBuf::from(OLD_IDENTIFIER)
            } else {
                PathBuf::from(c.as_os_str())
            }
        })
        .collect::<PathBuf>();
    found.then_some(path)
}

/// What `merge_dir` did.
#[derive(Debug, Default, PartialEq)]
pub struct Merged {
    /// Files and folders moved.
    pub moved: usize,
    /// What stayed in the old folder because the new one already had it.
    pub left: Vec<PathBuf>,
}

/// Moves what `old` holds into `new`, entry by entry. Folders that exist in both are
/// merged; a file the new folder already has stays where it is. The old folder is
/// removed if it ends up empty. Nothing happens if `old` does not exist.
pub fn merge_dir(old: &Path, new: &Path) -> io::Result<Merged> {
    let mut merged = Merged::default();
    if !old.is_dir() {
        return Ok(merged);
    }
    fs::create_dir_all(new)?;
    for entry in fs::read_dir(old)? {
        let entry = entry?;
        let from = entry.path();
        let to = new.join(entry.file_name());
        if !to.exists() {
            move_path(&from, &to)?;
            merged.moved += 1;
        } else if from.is_dir() && to.is_dir() {
            let inner = merge_dir(&from, &to)?;
            merged.moved += inner.moved;
            merged.left.extend(inner.left);
        } else {
            merged.left.push(from);
        }
    }
    // Fails, and so keeps it, if something was left.
    let _ = fs::remove_dir(old);
    Ok(merged)
}

/// A rename, or a copy and a delete if the two paths are on different volumes.
fn move_path(from: &Path, to: &Path) -> io::Result<()> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    copy_all(from, to)?;
    if from.is_dir() {
        fs::remove_dir_all(from)
    } else {
        fs::remove_file(from)
    }
}

fn copy_all(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_all(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        fs::copy(from, to).map(|_| ())
    }
}

/// Where the API keys are kept: the system Keychain, or a map in the tests.
pub trait SecretStore {
    fn get(&self, service: &str, account: &str) -> Option<String>;
    /// Whether it was saved.
    fn set(&self, service: &str, account: &str, value: &str) -> bool;
    fn delete(&self, service: &str, account: &str);
}

/// Moves each API key from the old Keychain entry to the new one. A key the new
/// entry already has is kept; the old one is deleted once the new one is safe, and
/// kept if saving the new one failed. Returns how many keys were moved.
pub fn move_secrets(store: &dyn SecretStore, new_service: &str, accounts: &[&str]) -> usize {
    let mut moved = 0;
    for &account in accounts {
        let Some(value) = store.get(OLD_IDENTIFIER, account) else {
            continue;
        };
        if store.get(new_service, account).is_none() {
            if !store.set(new_service, account, &value) {
                continue;
            }
            moved += 1;
        }
        store.delete(OLD_IDENTIFIER, account);
    }
    moved
}

/// The system Keychain (the Credential Manager on Windows).
struct Keychain;

impl SecretStore for Keychain {
    fn get(&self, service: &str, account: &str) -> Option<String> {
        keyring::Entry::new(service, account).ok()?.get_password().ok()
    }

    fn set(&self, service: &str, account: &str, value: &str) -> bool {
        keyring::Entry::new(service, account).is_ok_and(|entry| entry.set_password(value).is_ok())
    }

    fn delete(&self, service: &str, account: &str) {
        if let Ok(entry) = keyring::Entry::new(service, account) {
            let _ = entry.delete_credential();
        }
    }
}

/// If the old app opened at login, Nekoe does instead.
fn move_autostart(app: &AppHandle) {
    use tauri_plugin_autostart::ManagerExt;
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Ok(old) = auto_launch::AutoLaunchBuilder::new()
        .set_app_name(OLD_NAME)
        .set_app_path(&exe.to_string_lossy())
        .build()
    else {
        return;
    };
    if !old.is_enabled().unwrap_or(false) {
        return;
    }
    if let Err(e) = old.disable() {
        log::warn!("Could not turn off opening {OLD_NAME} at login: {e}");
    }
    match app.autolaunch().enable() {
        Ok(()) => log::info!("Open at login moved from {OLD_NAME}"),
        Err(e) => log::warn!("Could not turn on open at login: {e}"),
    }
}

/// Moves what meeting-notes left to Nekoe's places. Runs at every launch, before
/// anything reads the data, and does nothing once the old folders are gone. The
/// Keychain is only touched when a folder moved, so later launches never ask for it.
pub fn migrate(app: &AppHandle) {
    let identifier = app.config().identifier.clone();
    let paths = app.path();
    let mut moved_any = false;
    for new in [paths.app_data_dir(), paths.app_config_dir(), paths.app_log_dir()].into_iter().flatten() {
        let Some(old) = old_path(&new, &identifier) else {
            continue;
        };
        match merge_dir(&old, &new) {
            Ok(merged) => {
                if merged.moved > 0 {
                    moved_any = true;
                    log::info!("Moved {} entries from {} to {}", merged.moved, old.display(), new.display());
                }
                for path in &merged.left {
                    log::warn!("Left in the old folder, the new one already has it: {}", path.display());
                }
            }
            Err(e) => log::error!("Could not move {} to {}: {e}", old.display(), new.display()),
        }
    }
    if moved_any {
        let keys = move_secrets(&Keychain, crate::settings::KEYCHAIN_SERVICE, &crate::notes::providers::secret_accounts());
        if keys > 0 {
            log::info!("Moved {keys} API keys to the new Keychain entry");
        }
        move_autostart(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nekoe-rename-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn old_path_swaps_the_identifier() {
        let new = Path::new("/Users/demo/Library/Application Support/app.nekoe");
        assert_eq!(
            old_path(new, "app.nekoe").unwrap(),
            Path::new("/Users/demo/Library/Application Support/com.meetingnotes.desktop")
        );
        let logs = Path::new("/home/demo/.local/share/app.nekoe/logs");
        assert_eq!(old_path(logs, "app.nekoe").unwrap(), Path::new("/home/demo/.local/share/com.meetingnotes.desktop/logs"));
        assert_eq!(old_path(Path::new("/tmp/other"), "app.nekoe"), None);
    }

    #[test]
    fn moves_everything_when_the_new_folder_is_missing() {
        let root = temp("missing");
        let (old, new) = (root.join("old"), root.join("new"));
        write(&old.join("settings.json"), "{}");
        write(&old.join("meetings/2026-12-04/transcript.jsonl"), "line");
        write(&old.join("models/parakeet/model.onnx"), "weights");

        let merged = merge_dir(&old, &new).unwrap();

        assert_eq!(merged, Merged { moved: 3, left: vec![] });
        assert_eq!(fs::read_to_string(new.join("meetings/2026-12-04/transcript.jsonl")).unwrap(), "line");
        assert_eq!(fs::read_to_string(new.join("models/parakeet/model.onnx")).unwrap(), "weights");
        assert!(!old.exists(), "the empty old folder is removed");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn merges_into_an_existing_folder_without_overwriting() {
        let root = temp("merge");
        let (old, new) = (root.join("old"), root.join("new"));
        write(&old.join("Nekoe.log"), "old log");
        write(&old.join("meeting-notes.log"), "older log");
        write(&old.join("meetings/a/notes.md"), "a");
        write(&new.join("Nekoe.log"), "new log");
        write(&new.join("meetings/b/notes.md"), "b");

        let merged = merge_dir(&old, &new).unwrap();

        assert_eq!(merged.moved, 2, "{merged:?}");
        assert_eq!(merged.left, vec![old.join("Nekoe.log")]);
        assert_eq!(fs::read_to_string(new.join("Nekoe.log")).unwrap(), "new log", "never overwritten");
        assert_eq!(fs::read_to_string(new.join("meeting-notes.log")).unwrap(), "older log");
        assert!(new.join("meetings/a/notes.md").exists() && new.join("meetings/b/notes.md").exists());
        assert!(old.join("Nekoe.log").exists(), "what was left stays in the old folder");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn does_nothing_without_an_old_folder() {
        let root = temp("nothing");
        let merged = merge_dir(&root.join("old"), &root.join("new")).unwrap();
        assert_eq!(merged, Merged::default());
        assert!(!root.join("new").exists());
        fs::remove_dir_all(root).unwrap();
    }

    /// Keys in memory; `fail_set` makes saving fail, like a denied Keychain.
    #[derive(Default)]
    struct Memory {
        keys: RefCell<HashMap<(String, String), String>>,
        fail_set: bool,
    }

    impl Memory {
        fn with(keys: &[(&str, &str, &str)]) -> Self {
            let memory = Memory::default();
            for (service, account, value) in keys {
                memory.keys.borrow_mut().insert((service.to_string(), account.to_string()), value.to_string());
            }
            memory
        }

        fn value(&self, service: &str, account: &str) -> Option<String> {
            self.get(service, account)
        }
    }

    impl SecretStore for Memory {
        fn get(&self, service: &str, account: &str) -> Option<String> {
            self.keys.borrow().get(&(service.to_string(), account.to_string())).cloned()
        }
        fn set(&self, service: &str, account: &str, value: &str) -> bool {
            if self.fail_set {
                return false;
            }
            self.keys.borrow_mut().insert((service.to_string(), account.to_string()), value.to_string());
            true
        }
        fn delete(&self, service: &str, account: &str) {
            self.keys.borrow_mut().remove(&(service.to_string(), account.to_string()));
        }
    }

    #[test]
    fn moves_the_api_keys_and_deletes_the_old_ones() {
        let store = Memory::with(&[(OLD_IDENTIFIER, "anthropic-api-key", "sk-test-1")]);
        let moved = move_secrets(&store, "app.nekoe", &["anthropic-api-key", "openai-api-key"]);
        assert_eq!(moved, 1);
        assert_eq!(store.value("app.nekoe", "anthropic-api-key").as_deref(), Some("sk-test-1"));
        assert_eq!(store.value(OLD_IDENTIFIER, "anthropic-api-key"), None);
        assert_eq!(store.value("app.nekoe", "openai-api-key"), None);
    }

    #[test]
    fn keeps_a_key_the_new_entry_already_has() {
        let store = Memory::with(&[(OLD_IDENTIFIER, "openai-api-key", "old"), ("app.nekoe", "openai-api-key", "new")]);
        assert_eq!(move_secrets(&store, "app.nekoe", &["openai-api-key"]), 0);
        assert_eq!(store.value("app.nekoe", "openai-api-key").as_deref(), Some("new"));
        assert_eq!(store.value(OLD_IDENTIFIER, "openai-api-key"), None, "the old copy goes");
    }

    #[test]
    fn keeps_the_old_key_when_saving_the_new_one_fails() {
        let mut store = Memory::with(&[(OLD_IDENTIFIER, "anthropic-api-key", "sk-test-2")]);
        store.fail_set = true;
        assert_eq!(move_secrets(&store, "app.nekoe", &["anthropic-api-key"]), 0);
        assert_eq!(store.value(OLD_IDENTIFIER, "anthropic-api-key").as_deref(), Some("sk-test-2"));
    }
}
