//! Minimal JSON-RPC transport for a language server over stdio.
//!
//! One background thread reads framed messages, the UI sends through a channel and never waits
//! on a pipe. Cancellation is cooperative: responses without a live request are dropped.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{ChildStderr, ChildStdin, ChildStdout};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

/// A message from a server. `exit` means the pipe closed and the process should be reaped.
#[derive(Debug)]
pub(crate) enum Event {
    Message(Value),
    Stderr(String),
    Closed(String),
}

pub(crate) struct Transport {
    pub(crate) tx: Sender<Value>,
    pub(crate) rx: Receiver<Event>,
    reader: Option<thread::JoinHandle<()>>,
    stderr: Option<thread::JoinHandle<()>>,
}

impl std::fmt::Debug for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transport").finish_non_exhaustive()
    }
}

impl Transport {
    pub(crate) fn start(stdin: ChildStdin, stdout: ChildStdout, stderr: ChildStderr) -> Self {
        let (tx, outgoing) = channel::<Value>();
        let (events, rx) = channel::<Event>();
        let writer_tx = events.clone();
        thread::Builder::new()
            .name("silens-lsp-write".to_owned())
            .spawn(move || write_loop(stdin, outgoing, writer_tx))
            .expect("spawn language server writer");
        let reader_tx = events.clone();
        let reader = thread::Builder::new()
            .name("silens-lsp-read".to_owned())
            .spawn(move || read_loop(stdout, reader_tx))
            .ok();
        let stderr = thread::Builder::new()
            .name("silens-lsp-stderr".to_owned())
            .spawn(move || {
                let mut lines = BufReader::new(stderr);
                let mut line = String::new();
                while lines.read_line(&mut line).unwrap_or(0) > 0 {
                    if events
                        .send(Event::Stderr(std::mem::take(&mut line).trim_end().to_owned()))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .ok();
        let _ = events;
        Self { tx, rx, reader, stderr }
    }
}

impl Drop for Transport {
    fn drop(&mut self) {
        // Dropping the sender tells the writer to finish, which closes stdin and asks a
        // well-behaved server to exit by itself. The owner force-kills if that is not enough.
        if let Some(handle) = self.reader.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stderr.take() {
            let _ = handle.join();
        }
    }
}

fn write_loop(mut stdin: ChildStdin, outgoing: Receiver<Value>, events: Sender<Event>) {
    for message in outgoing {
        let body = message.to_string();
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        let failed = stdin
            .write_all(header.as_bytes())
            .and_then(|()| stdin.write_all(body.as_bytes()))
            .and_then(|()| stdin.flush());
        if let Err(error) = failed {
            let _ = events.send(Event::Closed(format!("write failed: {error}")));
            break;
        }
    }
    drop(stdin);
}

fn read_loop(mut stdout: ChildStdout, events: Sender<Event>) {
    loop {
        let Some(length) = read_header(&mut stdout) else {
            let _ = events.send(Event::Closed("language server closed its output".to_owned()));
            return;
        };
        if length > 64 * 1024 * 1024 {
            let _ = events.send(Event::Closed("language server message is too large".to_owned()));
            return;
        }
        let mut body = vec![0u8; length];
        if stdout.read_exact(&mut body).is_err() {
            let _ = events.send(Event::Closed("language server closed its output".to_owned()));
            return;
        }
        match serde_json::from_slice::<Value>(&body) {
            Ok(value) => {
                if events.send(Event::Message(value)).is_err() {
                    return;
                }
            }
            Err(error) => {
                let _ = events.send(Event::Stderr(format!("bad JSON from server: {error}")));
            }
        }
    }
}

/// Read headers until the blank line and return the body length. A byte stream is not a line
/// protocol, so this reads one byte at a time and tolerates LF-only servers.
fn read_header(stream: &mut impl Read) -> Option<usize> {
    let mut header = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        if stream.read(&mut byte).ok()? == 0 {
            return None;
        }
        header.push(byte[0]);
        if header.ends_with(b"\r\n\r\n") || header.ends_with(b"\n\n") {
            break;
        }
        if header.len() > 16 * 1024 {
            return None;
        }
    }
    let text = String::from_utf8_lossy(&header);
    text.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name.eq_ignore_ascii_case("content-length") {
            value.trim().parse::<usize>().ok()
        } else {
            None
        }
    })
}

/// A request waiting for a response, used to route late answers back to the feature.
#[derive(Debug)]
pub(crate) struct Pending {
    pub(crate) method: String,
    pub(crate) path: std::path::PathBuf,
    pub(crate) sent: std::time::Instant,
    /// Document versions when the request was sent; a later edit makes its edits stale.
    pub(crate) versions: std::collections::HashMap<std::path::PathBuf, i64>,
    /// The requesting document's text hash, so a rename or completion cannot land on new text.
    pub(crate) hash: Option<u64>,
    /// How a hover was asked for: by the reader, or by resting the pointer over a word.
    pub(crate) hover: Option<HoverOrigin>,
    /// The selected bytes when a range format is answered by whole-document edits.
    pub(crate) format_range: Option<(usize, usize)>,
    /// An opportunistic pointer probe: no target just means the click was ordinary editing.
    pub(crate) pointer: bool,
    /// The configuration instance session that asked, when the answer changes its interactive
    /// state. Replies for a released or checked-out session are dropped.
    pub(crate) owner: Option<u64>,
}

/// Which gesture asked for a hover. Pointer requests are opportunistic and may be dropped
/// silently when the pointer has already moved on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HoverOrigin {
    Caret,
    Pointer { start: usize },
}

/// Forget pending requests for one method without disturbing answers for other features.
pub(crate) fn forget_pending(pending: &mut std::collections::HashMap<i64, Pending>, method: &str) {
    pending.retain(|_, request| request.method != method);
}

pub(crate) fn notification(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "method": method, "params": params})
}

pub(crate) fn request(id: i64, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_reads_crlf_and_lf_and_refuses_truncation() {
        let mut crlf = &b"Content-Length: 12\r\nX: y\r\n\r\n{}"[..];
        assert_eq!(read_header(&mut crlf), Some(12));
        let mut lf = &b"Content-Type: x\ncontent-length: 7\n\nabcdefg"[..];
        assert_eq!(read_header(&mut lf), Some(7));
        let mut empty = &b""[..];
        assert_eq!(read_header(&mut empty), None);
    }

    #[test]
    fn forgetting_inlay_hints_keeps_other_pending_answers() {
        let entry = |method: &str| Pending {
            method: method.to_owned(),
            path: std::path::PathBuf::from("src/main.rs"),
            sent: std::time::Instant::now(),
            versions: std::collections::HashMap::new(),
            hash: None,
            hover: None,
            format_range: None,
            pointer: false,
            owner: None,
        };
        let mut pending = std::collections::HashMap::from([
            (1, entry("textDocument/inlayHint")),
            (2, entry("textDocument/hover")),
            (3, entry("textDocument/inlayHint")),
            (4, entry("textDocument/completion")),
        ]);
        forget_pending(&mut pending, "textDocument/inlayHint");
        let mut ids: Vec<_> = pending.keys().copied().collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![2, 4]);
    }
}
