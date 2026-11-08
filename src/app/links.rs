//! Opening a link the renderer asked for.
//!
//! A renderer cannot open anything itself: the Markdown preview turns a link into
//! `OutputCommand::OpenUrl`, and somebody has to hand that to the operating system. With
//! `eframe`'s default features off, `egui-winit` is built without the `webbrowser` crate, so that
//! command ends in a no-op — a link looked clickable and did nothing.
//!
//! Opening it here keeps the binary free of that dependency: `explorer.exe <url>` is the OS
//! handler for a URL on Windows, and it takes one argument, so no shell is involved and a
//! crafted URL cannot become a command.

use std::process::Command;

/// Schemes this viewer is willing to hand to the system.
///
/// Anything else is dropped: a renderer's text is document content, not a command line, and
/// `file:` alone would be enough to be abused if the allow-list were an deny-list.
const SCHEMES: [&str; 3] = ["http://", "https://", "mailto:"];

/// True when the URL is one of the schemes [`drain`] will open.
pub(crate) fn is_allowed(url: &str) -> bool {
    let url = url.trim();
    SCHEMES
        .iter()
        .any(|scheme| url.len() > scheme.len() && url[..scheme.len()].eq_ignore_ascii_case(scheme))
}

/// Take every link the frame produced and open the ones that pass [`is_allowed`].
///
/// The commands are cleared as they are taken: `egui` keeps them in the platform output, and an
/// untouched list would grow with every frame that drew a link.
pub(crate) fn drain(ctx: &egui::Context) {
    let urls = ctx.output_mut(|output| {
        let mut urls = Vec::new();
        output.commands.retain(|command| match command {
            egui::OutputCommand::OpenUrl(open) => {
                urls.push(open.url.clone());
                false
            }
            _ => true,
        });
        urls
    });
    for url in urls {
        if is_allowed(&url) {
            open(&url);
        }
    }
}

/// Ask the system to open one URL.
fn open(url: &str) {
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
    use super::is_allowed;

    #[test]
    fn a_web_link_is_allowed() {
        assert!(is_allowed("https://example.com/a?b=c"));
        assert!(is_allowed("http://127.0.0.1:8080"));
        assert!(is_allowed("  https://example.com  "));
    }

    #[test]
    fn a_scheme_the_viewer_does_not_hand_out_is_dropped() {
        // Anything that is not a document's own link stays inside the viewer.
        assert!(!is_allowed("file:///C:/Windows/System32/calc.exe"));
        assert!(!is_allowed("javascript:alert(1)"));
        assert!(!is_allowed("cmd.exe"));
        assert!(!is_allowed(""));
        assert!(!is_allowed("https://"));
    }

    #[test]
    fn the_scheme_is_case_insensitive() {
        assert!(is_allowed("HTTPS://example.com"));
        assert!(is_allowed("MailTo:someone@example.com"));
    }
}
