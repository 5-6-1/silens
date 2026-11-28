//! The keys the page takes for itself, and the note it leaves when it does not.
//!
//! A page that is drawn rather than typed into has no field of its own to hand the keyboard to, so
//! it reads the event stream: one event, one edit of the file. Copy and cut arrive as their own
//! events rather than as key presses, which is why they are taken apart here as well.
//!
//! The log is the one thing a reader cannot report for themselves: "I pressed a letter and nothing
//! happened". Every frame that saw keys the page did not take is written to a file beside the
//! other temporary files, so that report can be answered from evidence.

use std::ops::Range;

use super::caret;

/// Write a line to `%TEMP%\just-open-edit.log`.
pub(super) fn note(message: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("just-open-edit.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{message}");
    }
}

/// Whether every frame is written to the log, rather than only the ones that lost a keystroke.
pub(super) fn verbose() -> bool {
    std::env::var_os("JUST_OPEN_EDIT_LOG").is_some()
}

/// The bytes a copy or a cut takes from the file, and the edit a cut also makes.
pub(super) fn take(
    shown: &str, span: Range<usize>, cut: bool,
) -> Option<(String, Option<crate::configure::Command>)> {
    let text = shown.get(span.clone())?;
    if text.is_empty() {
        return None;
    }
    let edit =
        cut.then(|| crate::configure::Command::Edit { span: span.clone(), text: String::new() });
    Some((text.to_owned(), edit))
}

/// The typing the page takes for itself this frame: text, paste, Enter, Backspace and Delete, each
/// turned into one edit of the file. Taking the events (rather than leaving them to a focused
/// field) is what lets a reader click and type.
pub(super) fn keystrokes(
    ui: &egui::Ui, shown: &str, selected: Range<usize>, caret_at: usize,
) -> Option<crate::configure::Command> {
    let replace = |text: &str| crate::configure::Command::Edit {
        span: selected.clone(),
        text: text.to_owned(),
    };
    let erase = |span: Range<usize>| crate::configure::Command::Edit { span, text: String::new() };
    ui.input_mut(|input| {
        let mut taken = None;
        input.events.retain(|event| {
            if taken.is_some() {
                return true;
            }
            let command = match event {
                egui::Event::Text(text) if !text.is_empty() => Some(replace(text)),
                egui::Event::Paste(text) if !text.is_empty() => Some(replace(text)),
                egui::Event::Key { key: egui::Key::Enter, pressed: true, .. } => {
                    Some(replace("\n"))
                }
                egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => {
                    Some(erase(match selected.is_empty() {
                        true => caret::left(shown, caret_at)..caret_at,
                        false => selected.clone(),
                    }))
                }
                egui::Event::Key { key: egui::Key::Delete, pressed: true, .. } => {
                    Some(erase(match selected.is_empty() {
                        true => caret_at..caret::right(shown, caret_at),
                        false => selected.clone(),
                    }))
                }
                _ => None,
            };
            taken = command;
            taken.is_none()
        });
        taken
    })
}
