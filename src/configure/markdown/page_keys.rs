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

/// What the keyboard asked for, in the order the events arrived.
enum Op {
    Insert(String),
    Backspace,
    Delete,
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
                    ops.push(Op::Insert("\n".to_owned()))
                }
                egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => {
                    ops.push(Op::Backspace)
                }
                egui::Event::Key { key: egui::Key::Delete, pressed: true, .. } => {
                    ops.push(Op::Delete)
                }
                _ => return true,
            }
            false
        });
    });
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

/// Draw the block the caret is in as the characters the reader typed.
///
/// The page is a projection, and a projection that rendered every mark the instant it was typed
/// would turn `**a**` bold while the reader was still deciding. The words still have to appear, so
/// the block keeps its place and its wrapping: only its runs are folded into one plain run of the
/// source it covers.
pub(crate) fn literal_block(blocks: &mut [super::map::Block], source: &str, caret: usize) {
    let Some(block) = blocks.iter_mut().find(|block| block.source.contains(&caret)) else {
        return;
    };
    // A fence, a picture or a task box is a shape the page draws rather than a line of prose; the
    // reader typing next to one is not asking for that shape to become text.
    if block.task.is_some() || block.lang.is_some() || block.source.is_empty() {
        return;
    }
    let span = block.source.clone();
    let Some(text) = source.get(span.clone()) else {
        return;
    };
    let text = text.trim_end_matches(['\n', '\r']).to_owned();
    block.runs = vec![super::map::Run {
        text,
        source: span,
        style: super::map::Style::Plain,
        url: None,
        picture: None,
    }];
}
