//! The meetings for the user's own AI, over the Model Context Protocol (D85).
//! `nokoe --mcp` serves them on stdin/stdout, read-only, without a window and
//! without the app running. Nothing but MCP messages may go to stdout.
pub mod server;
pub mod setup;
pub mod tools;

use crate::meetings::MeetingStore;

/// The flag that starts the MCP server instead of the app.
pub const FLAG: &str = "--mcp";
/// The app's identifier (`tauri.conf.json`), which names its data folder.
pub const APP_IDENTIFIER: &str = "app.nokoe";

/// Whether the program was started as an MCP server (the first argument is the program).
pub fn requested(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == FLAG)
}

/// The meetings folder, computed as Tauri's `app_data_dir()` does
/// (`dirs::data_dir()` + the identifier; `tauri.conf.json` sets no override).
pub fn meetings_dir() -> Option<std::path::PathBuf> {
    dirs::data_dir().map(|d| d.join(APP_IDENTIFIER).join("meetings"))
}

/// Serves MCP on stdin/stdout until stdin closes, then exits the process. Errors go
/// to stderr. Exiting here also avoids waiting for a stdin read that cannot be cancelled.
pub fn run_stdio() -> ! {
    let Some(dir) = meetings_dir() else {
        eprintln!("Nokoe MCP: the system has no data folder");
        std::process::exit(1);
    };
    let result = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(anyhow::Error::from)
        .and_then(|runtime| {
            let (stdin, stdout) = rmcp::transport::stdio();
            runtime.block_on(server::serve(MeetingStore::new(dir), stdin, stdout))
        });
    match result {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("Nokoe MCP: {e:#}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_mcp_flag_is_read_and_is_not_an_app_action() {
        assert!(requested(&args(&["nokoe", "--mcp"])));
        assert!(!requested(&args(&["nokoe"])));
        assert!(!requested(&args(&["nokoe", "--toggle-recording"])));
        // The first argument is the program, even if it were called `--mcp`.
        assert!(!requested(&args(&["--mcp"])));
        assert_eq!(crate::shell::cli_action(&args(&["nokoe", "--mcp"])), None);
    }

    #[test]
    fn the_identifier_is_the_apps() {
        let config: serde_json::Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        assert_eq!(config["identifier"], APP_IDENTIFIER);
        assert_eq!(crate::settings::KEYCHAIN_SERVICE, APP_IDENTIFIER);
    }
}
