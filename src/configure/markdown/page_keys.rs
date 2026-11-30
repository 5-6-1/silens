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
use super::marks;
use super::page_indent::indentation;
use super::prefix;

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

/// What the keyboard asked for, in the order the events arrived.
enum Op {
    Insert(String),
    /// Enter: a new line, or a new item of the list the reader is writing in.
    Break(Break),
    Backspace,
    Delete,
}

/// What Enter does where the caret stands.
struct Break {
    /// The list marker the new line starts with, empty in ordinary prose.
    next: String,
    /// The marker the reader finished with, removed when Enter ends the list.
    finished: Option<std::ops::Range<usize>>,
}

/// The typing the page takes for itself this frame: text, paste, Enter, Backspace and Delete, each
/// turned into one edit of the file. Taking the events (rather than leaving them to a focused
/// field) is what lets a reader click and type.
///
/// Every event of the frame is answered, not just the first: two letters can share a frame, and
/// taking one of them is how a word arrives with letters missing.
pub(super) fn keystrokes(
    ui: &egui::Ui, shown: &str, source: &str, caret_in_source: usize, selected: Range<usize>,
    caret_at: usize,
) -> Vec<crate::configure::Command> {
    let mut ops: Vec<Op> = Vec::new();
    let mut composed = false;
    // Tab is not a character: it either makes the line deeper or shallower, and that is one edit
    // plus a caret, not something to mix with the letters of the same frame.
    let mut indent: Option<bool> = None;
    ui.input_mut(|input| {
        // A composed word arrives as an IME commit, not as text, and its pre-edit changes with
        // every key. The field underneath would keep that pre-edit in its own buffer and hand it
        // back each frame, which is how "ceshi" once landed as "ccece'sce'sh...测试". So the
        // pre-edit is dropped and only the commit is taken.
        input.events.retain(|event| match event {
            egui::Event::Ime(egui::ImeEvent::Commit(text)) => {
                composed = true;
                if !text.is_empty() {
                    ops.push(Op::Insert(text.clone()));
                }
                false
            }
            egui::Event::Ime(egui::ImeEvent::Preedit { .. }) => false,
            _ => true,
        });
        if composed {
            return;
        }
        input.events.retain(|event| {
            match event {
                egui::Event::Text(text) if !text.is_empty() => ops.push(Op::Insert(text.clone())),
                egui::Event::Paste(text) if !text.is_empty() => ops.push(Op::Insert(text.clone())),
                egui::Event::Key { key: egui::Key::Enter, pressed: true, .. } => {
                    ops.push(Op::Break(continuation(shown, caret_at)))
                }
                egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => {
                    ops.push(Op::Backspace)
                }
                egui::Event::Key { key: egui::Key::Delete, pressed: true, .. } => {
                    ops.push(Op::Delete)
                }
                egui::Event::Key { key: egui::Key::Tab, pressed: true, modifiers, .. } => {
                    indent = Some(!modifiers.shift);
                }
                _ => return true,
            }
            false
        });
    });
    if let Some(more) = indent {
        // Inside a table a tab walks the cells; everywhere else it deepens the line.
        let cell = match more {
            true => prefix::cell_after(source, caret_in_source),
            false => prefix::cell_before(source, caret_in_source),
        };
        if let Some(at) = cell {
            return vec![crate::configure::Command::Caret { at, extend: false }];
        }
        // The last cell has nowhere to go, and two spaces inside a table would break its shape.
        if prefix::in_a_row(source, caret_in_source) {
            return Vec::new();
        }
        return indentation(shown, caret_at, more);
    }
    let mut commands = Vec::new();
    let mut at = caret_at;
    // The reader's selection is replaced once, by whatever comes first.
    let mut selected = selected;
    for op in ops {
        let (span, text) = match op {
            Op::Insert(text) => {
                let span = match selected.is_empty() {
                    true => at..at,
                    false => marks::selection(source, &std::mem::take(&mut selected)),
                };
                (span, text)
            }
            // Enter first takes whatever list marker the reader finished with, then opens the next
            // line with the marker the list expects. Doing it as one edit keeps it one undo.
            Op::Break(step) => {
                let span = match (step.finished, selected.is_empty()) {
                    (_, false) => std::mem::take(&mut selected),
                    (Some(done), true) => done,
                    (None, true) => at..at,
                };
                (span, format!("\n{}", step.next))
            }
            // In front of the content the marker turns back into the text it was written from, so
            // the line stops being a list instead of losing a character.
            Op::Backspace => {
                // A mark is not on screen, so a key aimed at one is answered by the word it belongs
                // to rather than by the bytes beside it: `**bold**` loses a letter, not a star.
                let mark = match selected.is_empty() {
                    true => marks::backspace(source, caret_in_source),
                    false => marks::Answer::Ordinary,
                };
                match (selected.is_empty(), mark, prefix::backspace(source, caret_in_source)) {
                    (_, marks::Answer::Edit(span, text), _) => (span, text),
                    (_, marks::Answer::Nothing, _) => {
                        at = caret_in_source;
                        continue;
                    }
                    (true, _, Some((span, text))) => (span, text),
                    (true, _, None) => (caret::left(shown, at)..at, String::new()),
                    // A selected table row means the row: the span grows to its lines so the
                    // table loses a row instead of keeping an empty one.
                    (false, _, _) => (
                        prefix::whole_row(source, &selected)
                            .unwrap_or_else(|| marks::selection(source, &selected)),
                        String::new(),
                    ),
                }
            }
            Op::Delete => {
                let mark = match selected.is_empty() {
                    true => marks::delete(source, caret_in_source),
                    false => marks::Answer::Ordinary,
                };
                match mark {
                    marks::Answer::Edit(span, text) => (span, text),
                    marks::Answer::Nothing => {
                        at = caret_in_source;
                        continue;
                    }
                    marks::Answer::Ordinary => (
                        match selected.is_empty() {
                            true => at..caret::right(shown, at),
                            false => marks::selection(source, &selected),
                        },
                        String::new(),
                    ),
                }
            }
        };
        at = span.start + text.len();
        commands.push(crate::configure::Command::Edit { span, text });
    }
    commands
}

/// What Enter means on the line the caret is on.
///
/// A reader writing a list expects Enter to start the next item, and expects Enter on an empty
/// item to end the list — the two things that make a list something you type rather than something
/// you build with a menu afterwards.
fn continuation(source: &str, caret: usize) -> Break {
    let caret = caret.min(source.len());
    let start = source[..caret].rfind('\n').map_or(0, |at| at + 1);
    let head = &source[start..caret];
    let Some((written, next)) = marker_of(head) else {
        return Break { next: String::new(), finished: None };
    };
    // Nothing but the marker: the reader is done with this list.
    if head.trim_end() == written.trim_end() {
        return Break { next: String::new(), finished: Some(start..caret) };
    }
    Break { next, finished: None }
}

/// The list marker `head` starts with, as written and as the next item should say it.
fn marker_of(head: &str) -> Option<(String, String)> {
    let indent_len = head.len() - head.trim_start_matches([' ', '\t']).len();
    let indent = &head[..indent_len];
    let rest = &head[indent_len..];
    for sign in ['-', '*', '+'] {
        let open = format!("{sign} [ ] ");
        let done = format!("{sign} [x] ");
        if rest.starts_with(&open) {
            return Some((format!("{indent}{open}"), format!("{indent}{open}")));
        }
        if rest.starts_with(&done) {
            return Some((format!("{indent}{done}"), format!("{indent}{open}")));
        }
        let bullet = format!("{sign} ");
        if rest.starts_with(&bullet) {
            return Some((format!("{indent}{bullet}"), format!("{indent}{bullet}")));
        }
    }
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 && rest[digits + 1..].starts_with(' ') {
        let number: u64 = rest[..digits].parse().ok()?;
        let dot = &rest[digits..digits + 1];
        if dot != "." && dot != ")" {
            return None;
        }
        return Some((format!("{indent}{number}{dot} "), format!("{indent}{}{dot} ", number + 1)));
    }
    None
}

#[cfg(test)]
#[path = "page_keys_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "page_keys_tab_tests.rs"]
mod tab_tests;
