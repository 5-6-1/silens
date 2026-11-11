//! A terminal control channel: commands in, one line of text out.
//!
//! A GUI cannot be inspected from a shell, which is exactly the position an assistant is in when it
//! wants to know what the window is showing. This module gives the running instance a small command
//! surface over loopback — `just-open --cmd status` — so a script (or an agent) can ask what is
//! open, jump somewhere, search, save, and read one line back.
//!
//! Design notes that matter:
//!
//! - **The window owns the state.** Network threads never touch [`App`]; a request is forwarded to
//!   the UI thread through a channel and executed at the start of a frame, and the answer travels
//!   back the same way. Nothing is shared, so no lock can be held across a repaint.
//! - **One line per command.** Requests and responses are newline-terminated text; a command that
//!   needs structure writes tab-separated fields. That is readable in a shell without a parser.
//! - **Discovery through a file.** The listening port is written to `control.txt` under the app
//!   data directory together with a random token, so another local program cannot drive the editor
//!   without first being able to read that file.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

/// What the caller asked for.
#[derive(Debug, PartialEq)]
pub(crate) enum Command {
    /// One line per tab: index, dirty mark, config, path.
    Tabs,
    /// Caret, selection, binding of the active tab.
    Status,
    /// `open <path>`: open or switch to a file.
    Open(PathBuf),
    /// `goto <line>`: move the caret to a 1-based line.
    Goto(usize),
    /// `find <text>`: run the find bar's search and report the count.
    Find(String),
    /// `select <start> <end>`: select a byte range (what `find` reports).
    Select(usize, usize),
    /// `insert <row> <column> <text>`: caret to a 1-based row, then type.
    Insert(usize, usize, String),
    /// `replace <query> <text>`: replace every literal occurrence and report the count.
    Replace(String, String),
    /// `config <name>`: switch the active tab to a named configuration.
    Config(String),
    /// `syntax <language>`: pin the 语法 of the active file's suffix (empty clears it).
    Syntax(String),
    /// `outline`: list the declarations and headings of the active tab.
    Outline,
    /// `outline on|off`: show or hide the outline panel.
    OutlinePanel(bool),
    /// `history [count]`: the last messages, newest first.
    History(Option<usize>),
    /// `undo` / `redo`: the model's own history.
    Undo,
    Redo,
    /// `typography [key value]`: the active configuration's size / wrap / family.
    Typography(Option<(String, f32)>),
    /// `fold [line]`: fold the block on a 1-based line (the caret's line when omitted), or
    /// unfold it when it is already folded.
    Fold(Option<usize>),
    /// `unfold`: open every folded block in the active tab.
    Unfold,
    /// `save`: write the active tab.
    Save,
    /// `close`: close the active tab.
    Close,
    /// `quit`: close the window.
    Quit,
    /// Something the parser did not understand.
    Unknown(String),
}

impl Command {
    /// Parse one command line.
    pub(crate) fn parse(line: &str) -> Self {
        let line = line.trim();
        let (verb, rest) = match line.split_once(char::is_whitespace) {
            Some((verb, rest)) => (verb, rest.trim()),
            None => (line, ""),
        };
        match verb {
            "tabs" => Self::Tabs,
            "status" => Self::Status,
            "open" if !rest.is_empty() => Self::Open(PathBuf::from(rest)),
            "goto" => rest
                .parse::<usize>()
                .map(Self::Goto)
                .unwrap_or_else(|_| Self::Unknown(line.to_owned())),
            "find" if !rest.is_empty() => Self::Find(rest.to_owned()),
            "select" => {
                // Two numbers, both byte offsets.
                let mut parts = rest.split_whitespace();
                match (
                    parts.next().and_then(|start| start.parse().ok()),
                    parts.next().and_then(|end| end.parse().ok()),
                ) {
                    (Some(start), Some(end)) => Self::Select(start, end),
                    _ => Self::Unknown(line.to_owned()),
                }
            }
            "insert" => {
                // `insert row column text…`: the text is the rest of the line, spaces and all.
                let mut parts = rest.splitn(3, char::is_whitespace);
                match (
                    parts.next().and_then(|row| row.parse().ok()),
                    parts.next().and_then(|column| column.parse().ok()),
                    parts.next(),
                ) {
                    (Some(row), Some(column), Some(text)) if !text.is_empty() => {
                        Self::Insert(row, column, text.to_owned())
                    }
                    _ => Self::Unknown(line.to_owned()),
                }
            }
            "replace" => match rest.split_once(char::is_whitespace) {
                Some((query, text)) => Self::Replace(query.to_owned(), text.to_owned()),
                None => Self::Unknown(line.to_owned()),
            },
            "config" if !rest.is_empty() => Self::Config(rest.to_owned()),
            "syntax" => Self::Syntax(rest.to_owned()),
            "outline" if rest.is_empty() => Self::Outline,
            "outline" => match rest {
                "on" => Self::OutlinePanel(true),
                "off" => Self::OutlinePanel(false),
                _ => Self::Unknown(line.to_owned()),
            },
            "history" if rest.is_empty() => Self::History(None),
            "history" => rest
                .parse::<usize>()
                .map(|count| Self::History(Some(count)))
                .unwrap_or_else(|_| Self::Unknown(line.to_owned())),
            "undo" => Self::Undo,
            "redo" => Self::Redo,
            "typography" => match rest.split_once(' ') {
                Some((key, value)) => match value.trim().parse() {
                    Ok(value) => Self::Typography(Some((key.trim().to_owned(), value))),
                    Err(_) => Self::Unknown(line.to_owned()),
                },
                None => Self::Typography(None),
            },
            "save" => Self::Save,
            "close" => Self::Close,
            "fold" => match rest {
                "" => Self::Fold(None),
                rest => match rest.parse::<usize>() {
                    Ok(line) if line > 0 => Self::Fold(Some(line)),
                    _ => Self::Unknown(line.to_owned()),
                },
            },
            "unfold" => Self::Unfold,
            "quit" => Self::Quit,
            _ => Self::Unknown(line.to_owned()),
        }
    }
}

/// A request travelling from a socket to the window.
pub(crate) struct Request {
    pub(crate) command: Command,
    pub(crate) reply: Sender<String>,
}

/// The listening end, held by the app for as long as the window lives.
pub(crate) struct Server {
    pub(crate) requests: Receiver<Request>,
    /// Removed when the server stops, so a stale port is never advertised.
    handle: PathBuf,
    /// The text the handle file holds, so it can be restored if something deletes it.
    advert: String,
}

impl Server {
    /// Put the handle file back if something removed it.
    ///
    /// Advertised once at start-up, a deleted file made the running instance unreachable for the
    /// rest of its life, with no way to notice from inside.
    pub(crate) fn readvertise(&self) {
        if !self.handle.exists() {
            if let Some(parent) = self.handle.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&self.handle, &self.advert);
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.handle);
    }
}

/// Where the port and token are advertised.
fn handle_file() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    Some(base.join("just-open").join("control.txt"))
}

/// Start listening, and advertise the port.
///
/// Returns `None` when the channel cannot be set up (no app data directory, no loopback); the
/// editor then simply has no remote control, which must never stop it from opening a file.
pub(crate) fn start() -> Option<Server> {
    let listener = TcpListener::bind("127.0.0.1:0").ok()?;
    let port = listener.local_addr().ok()?.port();
    let handle = handle_file()?;
    if let Some(parent) = handle.parent() {
        std::fs::create_dir_all(parent).ok()?;
    }
    // A token, so a local process must at least be able to read this file to drive the editor.
    let token = format!("{:x}", std::process::id() as u64 * 0x9E37_79B9_7F4A_7C15u64);
    let advert = format!("{port}\n{token}\n");
    std::fs::write(&handle, &advert).ok()?;
    let (requests_tx, requests) = channel::<Request>();
    std::thread::spawn(move || {
        for connection in listener.incoming() {
            let Ok(stream) = connection else {
                continue;
            };
            let Ok(line) = read_line(&stream) else {
                continue;
            };
            let answered = match line.strip_prefix(&format!("{token} ")) {
                Some(command) => command.to_owned(),
                None => {
                    let mut stream = stream;
                    let _ = stream.write_all(b"error: bad token\n");
                    continue;
                }
            };
            let (reply_tx, reply_rx) = channel::<String>();
            if requests_tx
                .send(Request { command: Command::parse(&answered), reply: reply_tx })
                .is_err()
            {
                return;
            }
            let mut stream = stream;
            let answer = reply_rx
                .recv_timeout(std::time::Duration::from_secs(20))
                .unwrap_or_else(|_| "error: the window did not answer\n".to_owned());
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    Some(Server { requests, handle, advert })
}

fn read_line(stream: &TcpStream) -> std::io::Result<String> {
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    Ok(line)
}

/// When the process was started as `--cmd <command>`, run it and exit.
///
/// Returns for a normal start. Exits here rather than in `main` so the protocol and its caller
/// stay in one file.
pub(crate) fn run_if_requested() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some((first, rest)) = args.split_first()
        && first == "--cmd"
    {
        std::process::exit(run(rest));
    }
}

/// The `--cmd` side: send one command to the running instance and print its answer.
pub(crate) fn run(args: &[String]) -> i32 {
    // `help` is answered here, without an instance: asking a running window to explain the
    // command line is a strange requirement, and the table is compiled into this binary.
    if matches!(args.first().map(String::as_str), Some("help" | "-h" | "--help")) {
        print!("{}", crate::mcp_tools::help_text());
        return 0;
    }
    match send(&args.join(" ")) {
        Ok(answer) => {
            print!("{answer}");
            if answer.starts_with("error") { 1 } else { 0 }
        }
        Err(message) => {
            eprintln!("{message}");
            2
        }
    }
}

/// One command line to the running instance, one answer back.
///
/// Shared by `--cmd` and the MCP adapter: a second copy of the socket protocol is how the two
/// would drift, and the adapter exists to expose the same commands, not better ones.
pub(crate) fn send(line: &str) -> Result<String, String> {
    let handle = handle_file().ok_or_else(|| "无法定位控制文件".to_owned())?;
    let text = std::fs::read_to_string(&handle)
        .map_err(|_| format!("没有正在运行的 just-open 实例（{}）", handle.display()))?;
    let mut lines = text.lines();
    let (Some(port), Some(token)) = (lines.next(), lines.next()) else {
        return Err(format!("控制文件损坏：{}", handle.display()));
    };
    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}"))
        .map_err(|_| format!("连接不上 just-open（端口 {port}）；实例可能已经退出"))?;
    stream.write_all(format!("{token} {line}\n").as_bytes()).map_err(|_| "发送失败".to_owned())?;
    // Read to the end: an answer may be several lines, and the server closes the connection
    // when it has written them all.
    let mut answer = String::new();
    std::io::Read::read_to_string(&mut stream, &mut answer)
        .map_err(|_| "没有收到回复".to_owned())?;
    if answer.is_empty() {
        return Err("没有收到回复".to_owned());
    }
    Ok(answer)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verb_parses_into_its_command() {
        assert_eq!(Command::parse("tabs"), Command::Tabs);
        assert_eq!(Command::parse("status"), Command::Status);
        assert_eq!(Command::parse("save"), Command::Save);
        assert_eq!(Command::parse("close"), Command::Close);
        assert_eq!(Command::parse("goto 42"), Command::Goto(42));
        assert_eq!(
            Command::parse("open C:\\a b\\c.txt"),
            Command::Open(PathBuf::from("C:\\a b\\c.txt")),
            "a path may contain spaces; only the verb is split off"
        );
        assert_eq!(Command::parse("find 中文 词"), Command::Find("中文 词".to_owned()));
    }

    #[test]
    fn a_malformed_command_is_reported_not_guessed() {
        assert!(matches!(Command::parse("goto abc"), Command::Unknown(_)));
        assert!(matches!(Command::parse("open"), Command::Unknown(_)));
        assert!(matches!(Command::parse("find"), Command::Unknown(_)));
        assert!(matches!(Command::parse(""), Command::Unknown(_)));
        assert!(matches!(Command::parse("nonsense"), Command::Unknown(_)));
    }
}

#[cfg(test)]
#[path = "control_tests.rs"]
mod table_tests;
