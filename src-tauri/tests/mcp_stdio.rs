//! `nokoe --mcp` started the way an AI app starts it (D85): the real binary over
//! pipes, with an empty home folder. Only MCP messages may reach stdout, and the
//! process ends with code 0 when stdin closes.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(20);

#[test]
fn the_binary_serves_mcp_on_stdout_and_ends_when_stdin_closes() {
    let home = std::env::temp_dir().join(format!("nokoe-mcp-stdio-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_nokoe"))
        .arg("--mcp")
        .env("HOME", &home)
        .env("XDG_DATA_HOME", home.join("data"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start nokoe --mcp");

    // Every stdout line goes through a channel, so a silent server fails the test
    // instead of hanging it.
    let (lines_tx, lines) = mpsc::channel();
    let stdout = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if lines_tx.send(line).is_err() {
                break;
            }
        }
    });
    let next = |what: &str| -> serde_json::Value {
        let line = lines.recv_timeout(WAIT).unwrap_or_else(|_| panic!("no answer to {what}"));
        serde_json::from_str(&line).unwrap_or_else(|_| panic!("not JSON on stdout: {line}"))
    };

    let mut stdin = child.stdin.take().unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-11-25","capabilities":{{}},"clientInfo":{{"name":"test","version":"1.0"}}}}}}"#
    )
    .unwrap();
    let init = next("initialize");
    assert_eq!(init["id"], 1, "{init}");
    assert_eq!(init["result"]["serverInfo"]["name"], "nokoe", "{init}");

    writeln!(stdin, r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#).unwrap();
    writeln!(stdin, r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list"}}"#).unwrap();
    let tools = next("tools/list");
    assert_eq!(tools["id"], 2, "{tools}");
    let mut names: Vec<&str> =
        tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    names.sort_unstable();
    assert_eq!(names, ["get_notes", "get_transcript", "list_meetings", "search"]);

    drop(stdin);
    let (done_tx, done) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = done_tx.send(child.wait());
    });
    let status = done.recv_timeout(WAIT).expect("the server did not end when stdin closed").unwrap();
    assert!(status.success(), "exit status {status}");
    let extra: Vec<String> = lines.try_iter().collect();
    assert!(extra.is_empty(), "more on stdout than the two answers: {extra:?}");

    let _ = std::fs::remove_dir_all(&home);
}
