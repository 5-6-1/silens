//! What a link in a rendered document asks for, and how this viewer answers it.
//!
//! A renderer cannot open anything itself: the Markdown preview turns a link into
//! `OutputCommand::OpenUrl`, and somebody has to act on it. With `eframe`'s default features off,
//! `egui-winit` is built without the `webbrowser` crate, so that command ended in a no-op — a link
//! looked clickable and did nothing.
//!
//! Two answers, because there are two kinds of link:
//!
//! * `http`/`https`/`mailto` belong to the browser, so they are handed to the system;
//! * `file:` points at a document next to the one being read — the page turns a relative path into
//!   relative targets into exactly that — so it opens in a tab of this viewer, the way any other
//!   file does. Handing a local file to the shell would leave the viewer for no reason.

use std::path::PathBuf;
use std::process::Command;

/// What one link asks this viewer to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// Open in the browser.
    Web(String),
    /// Open in this viewer, as a new tab.
    File(PathBuf),
    /// Nothing this viewer is willing to do (a script URL, a bare command, ...).
    Ignored,
}

/// Classify one URL. Case-insensitive on the scheme, tolerant of the padding a renderer emits.
pub(crate) fn classify(url: &str) -> Target {
    let url = url.trim();
    if url.len() > 7 && url[..7].eq_ignore_ascii_case("file://") {
        return file_target(url);
    }
    for scheme in ["http://", "https://", "mailto:"] {
        if url.len() > scheme.len() && url[..scheme.len()].eq_ignore_ascii_case(scheme) {
            return Target::Web(url.to_owned());
        }
    }
    Target::Ignored
}

/// `file:///C:/a%20b.md` and `file:///home/a%20b.md` both become a path.
fn file_target(url: &str) -> Target {
    let rest = &url["file://".len()..];
    // `file://host/path` is a network share; this viewer does not fetch those.
    if !rest.starts_with('/') {
        return Target::Ignored;
    }
    let decoded = percent_decode(rest);
    // Three slashes leave a leading slash before a Windows drive: `/C:/dir/file`.
    let trimmed = decoded.strip_prefix('/').filter(|tail| {
        let bytes = tail.as_bytes();
        bytes.len() > 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
    });
    let path = trimmed.unwrap_or(&decoded);
    if path.is_empty() {
        return Target::Ignored;
    }
    Target::File(PathBuf::from(path))
}

/// Undo `%XX` escaping; anything malformed is kept as written.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok();
            if let Some(value) = hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                out.push(value);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Take every link the frame produced, so the platform output does not grow with them.
pub(crate) fn drain(ctx: &egui::Context) -> Vec<Target> {
    ctx.output_mut(|output| {
        let mut targets = Vec::new();
        output.commands.retain(|command| match command {
            egui::OutputCommand::OpenUrl(open) => {
                targets.push(classify(&open.url));
                false
            }
            _ => true,
        });
        targets
    })
}

/// Ask the system to open one web URL.
pub(crate) fn open_web(url: &str) {
    #[cfg(target_os = "windows")]
    {
        // `explorer.exe` is the shell's own handler for a URL; one argument, no shell parsing.
        let _ = Command::new("explorer.exe").arg(url).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::{Target, classify};
    use std::path::PathBuf;

    #[test]
    fn a_web_link_goes_to_the_browser() {
        assert_eq!(
            classify("https://example.com/a?b=c"),
            Target::Web("https://example.com/a?b=c".to_owned())
        );
        assert_eq!(
            classify("  http://127.0.0.1:8080  "),
            Target::Web("http://127.0.0.1:8080".to_owned())
        );
        assert_eq!(
            classify("MailTo:someone@example.com"),
            Target::Web("MailTo:someone@example.com".to_owned())
        );
    }

    #[test]
    fn a_file_link_is_a_path_for_this_viewer() {
        // What `uri_for` emits for a relative target on Windows.
        assert_eq!(
            classify("file:///D:/CS/Rust/just-open/README.md"),
            Target::File(PathBuf::from("D:/CS/Rust/just-open/README.md"))
        );
        // Escaped spaces, and a plain POSIX path.
        assert_eq!(
            classify("file:///home/me/a%20b.md"),
            Target::File(PathBuf::from("/home/me/a b.md"))
        );
    }

    #[test]
    fn nothing_else_is_acted_on() {
        // A document's text is content, not a command line.
        assert_eq!(classify("javascript:alert(1)"), Target::Ignored);
        assert_eq!(classify("cmd.exe"), Target::Ignored);
        assert_eq!(classify(""), Target::Ignored);
        assert_eq!(classify("https://"), Target::Ignored);
        assert_eq!(classify("file://"), Target::Ignored);
        // A UNC host is a fetch this viewer does not do.
        assert_eq!(classify("file://server/share/a.md"), Target::Ignored);
    }
}
