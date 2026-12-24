//! Raw line exchange with `eon mcp`, for checks the parsed helper cannot express.

use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

/// Feeds `input` to `eon mcp` and returns the response lines as written.
///
/// The input is written from a second thread, so a long list of requests cannot deadlock
/// against a server that is already answering.
pub fn raw_exchange(input: Vec<u8>) -> Vec<String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_eon"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn eon mcp");
    let mut stdin = child.stdin.take().expect("stdin");
    let writer = std::thread::spawn(move || stdin.write_all(&input).expect("write requests"));
    let out = child.wait_with_output().expect("run eon mcp");
    writer.join().expect("writer thread");
    assert!(out.status.success(), "eon mcp exited with {}", out.status);
    String::from_utf8(out.stdout)
        .expect("UTF-8 output")
        .lines()
        .map(str::to_string)
        .collect()
}

/// One message per line.
pub fn lines<S: AsRef<str>>(messages: &[S]) -> Vec<u8> {
    messages
        .iter()
        .flat_map(|m| [m.as_ref().as_bytes(), b"\n"].concat())
        .collect()
}

/// Sends the messages and parses every response line.
pub fn parsed_exchange<S: AsRef<str>>(messages: &[S]) -> Vec<Value> {
    raw_exchange(lines(messages))
        .iter()
        .map(|l| serde_json::from_str(l).expect("each response line is JSON"))
        .collect()
}

/// An `initialize` request for `version`, with id 0.
pub fn initialize(version: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":0,"method":"initialize","params":{{"protocolVersion":"{version}","capabilities":{{}},"clientInfo":{{"name":"test","version":"1"}}}}}}"#
    )
}
