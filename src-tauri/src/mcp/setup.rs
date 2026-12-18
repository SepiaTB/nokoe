//! What Settings → "Connect your AI" shows (D85): the program the AI app starts and
//! each client's setup, with the real path of the program.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::json;

use super::FLAG;

/// What "Connect your AI" in Settings shows (D85).
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpSetup {
    /// The program the AI app starts.
    pub command: String,
    /// Its arguments: `["--mcp"]`.
    pub args: Vec<String>,
    /// The entry for Claude Desktop's `claude_desktop_config.json`.
    pub claude_desktop: String,
    pub claude_code: String,
    pub codex: String,
    pub gemini: String,
    /// The commands are for Command Prompt (Windows).
    pub windows: bool,
    /// The app runs from a place that will not last (a disk image, or macOS's App
    /// Translocation of an app that was never moved to Applications).
    pub temporary: bool,
}

/// The program to give the AI app: the AppImage when the app runs from one (its
/// binary lives in a mount that changes on every launch), else this binary.
pub fn command_from(appimage: Option<OsString>, exe: PathBuf) -> PathBuf {
    match appimage {
        Some(appimage) if !appimage.is_empty() => PathBuf::from(appimage),
        _ => exe,
    }
}

/// The program to give the AI app, for this process.
pub fn server_command() -> anyhow::Result<PathBuf> {
    Ok(command_from(std::env::var_os("APPIMAGE"), std::env::current_exe()?))
}

/// Whether the program runs from a place that will not last: macOS's App Translocation
/// or a disk image.
pub fn is_temporary(path: &Path) -> bool {
    let path = path.to_string_lossy();
    path.contains("/AppTranslocation/") || path.starts_with("/Volumes/")
}

/// A path for a command line: Windows in double quotes; elsewhere as is if it only has
/// `A-Za-z0-9_./-`, else in single quotes with `'` written as `'\''`.
fn quote(path: &str, windows: bool) -> String {
    if windows {
        format!("\"{path}\"")
    } else if !path.is_empty() && path.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '-')) {
        path.to_string()
    } else {
        format!("'{}'", path.replace('\'', "'\\''"))
    }
}

impl McpSetup {
    /// Each client's setup for this program; `windows` gives the commands for Command Prompt.
    pub fn for_command(command: &Path, windows: bool) -> Self {
        let cmd = command.to_string_lossy().to_string();
        let q = quote(&cmd, windows);
        let entry = json!({ "mcpServers": { "nokoe": { "command": cmd, "args": [FLAG] } } });
        Self {
            claude_desktop: serde_json::to_string_pretty(&entry).unwrap_or_else(|_| entry.to_string()),
            claude_code: format!("claude mcp add --scope user nokoe -- {q} {FLAG}"),
            codex: format!("codex mcp add nokoe -- {q} {FLAG}"),
            gemini: format!("gemini mcp add --scope user nokoe {q} -- {FLAG}"),
            args: vec![FLAG.to_string()],
            windows,
            temporary: is_temporary(command),
            command: cmd,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAC: &str = "/Applications/Nokoe.app/Contents/MacOS/nokoe";
    const WINDOWS: &str = "C:\\Users\\Ana\\AppData\\Local\\Nokoe\\nokoe.exe";

    #[test]
    fn the_commands_quote_the_path() {
        let mac = McpSetup::for_command(Path::new(MAC), false);
        assert_eq!(mac.claude_code, "claude mcp add --scope user nokoe -- /Applications/Nokoe.app/Contents/MacOS/nokoe --mcp");
        assert_eq!(mac.codex, "codex mcp add nokoe -- /Applications/Nokoe.app/Contents/MacOS/nokoe --mcp");
        assert_eq!(mac.gemini, "gemini mcp add --scope user nokoe /Applications/Nokoe.app/Contents/MacOS/nokoe -- --mcp");

        let spaces = McpSetup::for_command(Path::new("/home/ana/My Apps/Nokoe.AppImage"), false);
        assert_eq!(spaces.claude_code, "claude mcp add --scope user nokoe -- '/home/ana/My Apps/Nokoe.AppImage' --mcp");
        assert_eq!(spaces.codex, "codex mcp add nokoe -- '/home/ana/My Apps/Nokoe.AppImage' --mcp");
        assert_eq!(spaces.gemini, "gemini mcp add --scope user nokoe '/home/ana/My Apps/Nokoe.AppImage' -- --mcp");

        let apostrophe = McpSetup::for_command(Path::new("/home/ana/Ana's apps/nokoe"), false);
        assert_eq!(apostrophe.codex, "codex mcp add nokoe -- '/home/ana/Ana'\\''s apps/nokoe' --mcp");

        let windows = McpSetup::for_command(Path::new(WINDOWS), true);
        let quoted = format!("\"{WINDOWS}\"");
        assert_eq!(windows.claude_code, format!("claude mcp add --scope user nokoe -- {quoted} --mcp"));
        assert_eq!(windows.codex, format!("codex mcp add nokoe -- {quoted} --mcp"));
        assert_eq!(windows.gemini, format!("gemini mcp add --scope user nokoe {quoted} -- --mcp"));
    }

    #[test]
    fn the_claude_desktop_entry_is_valid_json() {
        for (path, windows) in [(MAC, false), (WINDOWS, true)] {
            let setup = McpSetup::for_command(Path::new(path), windows);
            let entry: serde_json::Value = serde_json::from_str(&setup.claude_desktop).unwrap();
            assert_eq!(entry["mcpServers"]["nokoe"]["command"], path);
            assert_eq!(entry["mcpServers"]["nokoe"]["args"], json!(["--mcp"]));
        }
    }

    #[test]
    fn appimage_and_temporary_places() {
        let exe = PathBuf::from("/tmp/.mount_x/usr/bin/nokoe");
        assert_eq!(command_from(Some("/home/a/Nokoe.AppImage".into()), exe.clone()), PathBuf::from("/home/a/Nokoe.AppImage"));
        assert_eq!(command_from(Some("".into()), exe.clone()), exe);
        assert_eq!(command_from(None, exe.clone()), exe);

        assert!(is_temporary(Path::new("/private/var/folders/x/T/AppTranslocation/ABC/d/Nokoe.app/Contents/MacOS/nokoe")));
        assert!(is_temporary(Path::new("/Volumes/Nokoe/Nokoe.app/Contents/MacOS/nokoe")));
        assert!(!is_temporary(Path::new(MAC)));
        assert!(!is_temporary(Path::new(WINDOWS)));
    }

    #[test]
    fn for_command_fills_every_field() {
        let dmg = "/Volumes/Nokoe/Nokoe.app/Contents/MacOS/nokoe";
        let setup = McpSetup::for_command(Path::new(dmg), false);
        assert_eq!(setup.command, dmg);
        assert_eq!(setup.args, ["--mcp"]);
        assert!(!setup.windows);
        assert!(setup.temporary);

        let setup = McpSetup::for_command(Path::new(WINDOWS), true);
        assert_eq!(setup.command, WINDOWS);
        assert!(setup.windows);
        assert!(!setup.temporary);
    }
}
