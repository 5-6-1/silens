//! A terminal control channel: commands in, one line of text out.
//!
//! A GUI cannot be inspected from a shell, which is exactly the position an assistant is in when it
//! wants to know what the window is showing. This module gives the running instance a small command
//! surface over loopback — `silens --cmd status` — so a script (or an agent) can ask what is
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
//!   data directory together with a per-process token derived from the process id, so another local
//!   program cannot drive the editor without first being able to read that file.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

pub(crate) use crate::command::Command;

/// A request travelling from a socket to the window.
pub(crate) struct Request {
    pub(crate) command: Command,
    pub(crate) reply: Sender<String>,
}

/// The listening end, held by the app for as long as the window lives.
pub(crate) struct Server {
    pub(crate) requests: Receiver<Request>,
    /// Wakes the window when a command arrives.
    ///
    /// The alternative was to ask for a frame every 120 ms just in case a command came; on a
    /// software renderer that kept 13 cores busy while the window sat idle.
    waker: std::sync::Arc<std::sync::Mutex<Option<egui::Context>>>,
    /// Removed when the server stops, so a stale port is never advertised.
    handle: PathBuf,
    /// The text the handle file holds, so it can be restored if something deletes it.
    advert: String,
    /// When the handle file was last looked at, so the check costs a clock read per frame
    /// instead of a file read and a probe.
    checked: std::cell::Cell<std::time::Instant>,
}

/// How often the handle file is looked at again.
const RECHECK: std::time::Duration = std::time::Duration::from_secs(2);

/// How long a probe of another instance's port is given before it counts as gone.
const PROBE: std::time::Duration = std::time::Duration::from_millis(150);

impl Server {
    /// Give the server the window it should wake, once the app has one.
    pub(crate) fn wake_with(&self, ctx: &egui::Context) {
        if let Ok(mut waker) = self.waker.lock() {
            *waker = Some(ctx.clone());
        }
    }

    /// Put the handle file back if something removed it.
    ///
    /// Advertised once at start-up, a deleted file made the running instance unreachable for the
    /// rest of its life, with no way to notice from inside.
    pub(crate) fn readvertise(&self) {
        if self.checked.get().elapsed() < RECHECK {
            return;
        }
        self.checked.set(std::time::Instant::now());
        match std::fs::read_to_string(&self.handle) {
            // Still ours: nothing to do.
            Ok(text) if text == self.advert => {}
            // Somebody else owns the file. A second window is a newer window, so its claim
            // stands while its port answers — and only a dead one (a window that was killed
            // before it could clean up) is taken back.
            Ok(text) => {
                if !advertised_port_answers(&text) {
                    self.write_advert();
                }
            }
            Err(_) => self.write_advert(),
        }
    }

    /// Put our own advertisement in the handle file.
    fn write_advert(&self) {
        if let Some(parent) = self.handle.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&self.handle, &self.advert);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Only the file that still names us. A second instance writes its own port and token
        // there, and removing that on the way out would leave the surviving window with no
        // advertisement at all — the way a `--cmd` used to start answering "the instance may have exited"
        // while a perfectly good window was on screen.
        let ours = std::fs::read_to_string(&self.handle).is_ok_and(|text| text == self.advert);
        if ours {
            let _ = std::fs::remove_file(&self.handle);
        }
    }
}

/// Whether the port in a handle file still has a listener behind it.
fn advertised_port_answers(text: &str) -> bool {
    let Some(port) = text.lines().next().and_then(|line| line.parse::<u16>().ok()) else {
        return false;
    };
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    std::net::TcpStream::connect_timeout(&address, PROBE).is_ok()
}

/// Where the port and token are advertised.
fn handle_file() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    Some(crate::paths::under(&base).join("control.txt"))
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
    // Wrapping on purpose: this is a token, not arithmetic. A plain `*` panics in debug builds,
    // which is how a debug run of the app died on startup once.
    let token = format!("{:x}", (std::process::id() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let advert = format!("{port}\n{token}\n");
    std::fs::write(&handle, &advert).ok()?;
    let (requests_tx, requests) = channel::<Request>();
    let waker: std::sync::Arc<std::sync::Mutex<Option<egui::Context>>> = Default::default();
    let woken = waker.clone();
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
            // A native dialog blocks the frame that would answer, so answer here instead of
            // forwarding: "the window did not answer" after 20 seconds reads as a hang, and the
            // truth is that the window is waiting on a person.
            if let Some(answer) = without_the_window() {
                let mut stream = stream;
                let _ = stream.write_all(answer.as_bytes());
                continue;
            }
            let (reply_tx, reply_rx) = channel::<String>();
            if requests_tx
                .send(Request { command: Command::parse(&answered), reply: reply_tx })
                .is_err()
            {
                return;
            }
            // Ask for a frame now: the window is otherwise asleep and would only look at this
            // request on the next mouse move.
            if let Ok(waker) = woken.lock()
                && let Some(ctx) = waker.as_ref()
            {
                ctx.request_repaint();
            }
            let mut stream = stream;
            let answer = reply_rx
                .recv_timeout(std::time::Duration::from_secs(20))
                .unwrap_or_else(|_| "error: the window did not answer\n".to_owned());
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    let checked = std::cell::Cell::new(std::time::Instant::now());
    Some(Server { requests, waker, handle, advert, checked })
}

fn read_line(stream: &TcpStream) -> std::io::Result<String> {
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    Ok(line)
}

/// The answer to a command when the window is waiting on a native dialog.
///
/// It starts with `error:` so the shell exit code says "not done", and it says what to do. The
/// command itself is not forwarded: the frame that would carry it out is the one the dialog is
/// blocking, and queuing it would fire it at a reader who has moved on.
pub(crate) fn without_the_window() -> Option<&'static str> {
    crate::app::ui::dialog::is_open().then_some(
        "error: a system dialog is open in the window; answer it (or press Esc) and try again\n",
    )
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
            exit_code(&answer)
        }
        Err(message) => {
            eprintln!("{message}");
            2
        }
    }
}

/// Whether an answer is a refusal.
///
/// Only the colon counts. `history` prints one row per message and a message may itself be an
/// error (`error\t保存失败`), so testing for the bare word made *reading* the history exit 1
/// whenever its newest entry happened to be a failure.
fn exit_code(answer: &str) -> i32 {
    if answer.starts_with("error:") { 1 } else { 0 }
}

/// One command line to the running instance, one answer back.
///
/// Shared by `--cmd` and the MCP adapter: a second copy of the socket protocol is how the two
/// would drift, and the adapter exists to expose the same commands, not better ones.
pub(crate) fn send(line: &str) -> Result<String, String> {
    let handle = handle_file().ok_or_else(|| "cannot locate the control file".to_owned())?;
    let text = std::fs::read_to_string(&handle)
        .map_err(|_| format!("no running silens instance ({})", handle.display()))?;
    let mut lines = text.lines();
    let (Some(port), Some(token)) = (lines.next(), lines.next()) else {
        return Err(format!("the control file is damaged: {}", handle.display()));
    };
    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}"))
        .map_err(|_| format!("cannot reach silens (port {port}); the instance may have exited"))?;
    stream
        .write_all(format!("{token} {line}\n").as_bytes())
        .map_err(|_| "send failed".to_owned())?;
    // Read to the end: an answer may be several lines, and the server closes the connection
    // when it has written them all.
    let mut answer = String::new();
    std::io::Read::read_to_string(&mut stream, &mut answer).map_err(|_| "no reply".to_owned())?;
    if answer.is_empty() {
        return Err("no reply".to_owned());
    }
    Ok(answer)
}
#[cfg(test)]
#[path = "control_tests.rs"]
mod table_tests;
