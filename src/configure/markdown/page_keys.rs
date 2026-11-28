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
use super::page_indent::indentation;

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
    ui: &egui::Ui, shown: &str, selected: Range<usize>, caret_at: usize,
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
                    false => std::mem::take(&mut selected),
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
            Op::Backspace => (
                match selected.is_empty() {
                    true => caret::left(shown, at)..at,
                    false => std::mem::take(&mut selected),
                },
                String::new(),
            ),
            Op::Delete => (
                match selected.is_empty() {
                    true => at..caret::right(shown, at),
                    false => std::mem::take(&mut selected),
                },
                String::new(),
            ),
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

/// Draw the block the caret is in as the characters the reader typed.
///
/// The page is a projection, and a projection that rendered every mark the instant it was typed
/// would turn `**a**` bold while the reader was still deciding. The words still have to appear, so
/// the block keeps its place and its wrapping: only its runs are folded into one plain run of the
/// source it covers.
pub(crate) fn literal_block(blocks: &mut Vec<super::map::Block>, source: &str, caret: usize) {
    if let Some(block) = blocks.iter_mut().find(|block| block.source.contains(&caret)) {
        literal(block, source);
        return;
    }
    // An empty list item has no block of its own: the parser drops a bullet with nothing after
    // it, so the line the reader just opened would have no rectangles at all and stay invisible
    // until the page was asked to render it. The line under the caret is therefore painted as
    // words even when the map has nothing to say about it.
    let start = source[..caret.min(source.len())].rfind('\n').map_or(0, |at| at + 1);
    let end = source[start..].find('\n').map_or(source.len(), |at| start + at);
    if end <= start {
        return;
    }
    let span = start..end;
    let mut block = super::map::Block {
        kind: super::map::Kind::Paragraph,
        source: span.clone(),
        runs: Vec::new(),
        top: true,
        task: None,
        list: None,
        row: 0,
        column: 0,
        align: crate::configure::Align::Left,
        lang: None,
    };
    literal(&mut block, source);
    let at = blocks.partition_point(|block| block.source.start < start);
    blocks.insert(at, block);
}

/// Paint one block's own line as the words the file holds, marks and all.
fn literal(block: &mut super::map::Block, source: &str) {
    // A fence, a picture or a task box is a shape the page draws rather than a line of prose; the
    // reader typing next to one is not asking for that shape to become text.
    if block.task.is_some() || block.lang.is_some() || block.source.is_empty() {
        return;
    }
    let span = block.source.clone();
    let Some(text) = source.get(span.clone()) else { return };
    let text = text.trim_end_matches(['\n', '\r']).to_owned();
    block.runs = vec![super::map::Run {
        text,
        source: span,
        style: super::map::Style::Plain,
        url: None,
        picture: None,
    }];
}

#[cfg(test)]
mod tests {
    use super::*;

    fn break_at(source: &str, caret: usize) -> (String, Option<std::ops::Range<usize>>) {
        let step = continuation(source, caret);
        (step.next, step.finished)
    }

    #[test]
    fn enter_continues_a_bullet() {
        assert_eq!(break_at("- one", 5).0, "- ");
    }

    #[test]
    fn enter_on_an_empty_bullet_ends_the_list() {
        assert_eq!(break_at("- ", 2), (String::new(), Some(0..2)));
    }

    #[test]
    fn enter_counts_an_ordered_list_up() {
        assert_eq!(break_at("3. x", 4).0, "4. ");
    }

    #[test]
    fn enter_opens_a_fresh_task_box() {
        assert_eq!(break_at("- [x] done", 10).0, "- [ ] ");
    }

    #[test]
    fn the_indent_of_the_item_is_kept() {
        assert_eq!(break_at("  - deep", 8).0, "  - ");
    }
}
