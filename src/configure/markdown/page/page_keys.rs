//! The keys the page takes for itself, and the note it leaves when it does not.
//!
//! Rendered Markdown reads ordinary typing, paste, deletion and IME commits from the frame's event
//! stream first: one event, one edit of the file. The page's focus/IME field is a fallback path.
//! Copy and cut arrive as their own events rather than as key presses, so they are handled here too.
//!
//! The log is the one thing a reader cannot report for themselves: "I pressed a letter and nothing
//! happened". Every frame that saw keys the page did not take is written to a file beside the
//! other temporary files, so that report can be answered from evidence.

use std::ops::Range;

use super::caret;
use super::marks;
use super::page_enter;
use super::page_indent::indentation;
use super::prefix;

/// Write a line to `%TEMP%\silens-edit.log`.
pub(super) fn note(message: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("silens-edit.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{message}");
    }
}

/// Whether every frame is written to the log, rather than only the ones that lost a keystroke.
pub(super) fn verbose() -> bool {
    std::env::var_os("SILENS_EDIT_LOG").is_some()
}

/// The bytes a copy or a cut takes from the file, and the edit a cut also makes.
pub(super) fn take(
    shown: &str, span: Range<usize>, cut: bool,
) -> Option<(String, Option<crate::configure::Command>)> {
    let text = shown.get(span.clone())?;
    if text.is_empty() {
        return None;
    }
    let edit = cut.then(|| crate::configure::Command::Edit {
        span: span.clone(),
        text: String::new(),
        run: crate::configure::EditRun::Alone,
    });
    Some((text.to_owned(), edit))
}

/// What the keyboard asked for, in the order the events arrived.
enum Op {
    /// An ordinary character event.
    Insert(String),
    /// A paste: one command, never joined to letters typed around it.
    Paste(String),
    /// A committed IME word: the only half of a composition the page ever stores.
    Commit(String),
    /// Enter: a new line, or a new item of the list the reader is writing in.
    Enter(bool),
    Backspace,
    Delete,
}

/// The typing the page takes for itself this frame: text, paste, Enter, Backspace and Delete, each
/// turned into one edit of the file. Taking the events (rather than leaving them to a focused
/// field) is what lets a reader click and type.
///
/// Every event of the frame is answered, not just the first: two letters can share a frame, and
/// taking one of them is how a word arrives with letters missing.
/// Whether the block the caret is in is drawn as its source text this frame.
///
/// A block being typed in shows its marks, so a Backspace there is aimed at a character the reader
/// can see: `**a**` loses one star, and the word it spells is not swallowed whole.
fn shown_as_written(literal: &Option<Range<usize>>, at: usize) -> bool {
    literal.as_ref().is_some_and(|lit| lit.start <= at && at <= lit.end)
}

pub(super) fn keystrokes(
    ui: &egui::Ui, shown: &str, source: &str, caret_in_source: usize, selected: Range<usize>,
    caret_at: usize, literal: Option<Range<usize>>,
) -> Vec<crate::configure::Command> {
    let mut ops: Vec<Op> = Vec::new();
    let mut composed = false;
    // Tab is not a character: it either makes the line deeper or shallower, and that is one edit
    // plus a caret, not something to mix with the letters of the same frame.
    let mut indent: Option<bool> = None;
    let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
    // A composed word arrives as an IME commit, not as text, and its pre-edit changes with
    // every key. The field underneath would keep that pre-edit in its own buffer and hand it
    // back each frame, which is how "ceshi" once landed as "ccece'sce'sh...测试". So the
    // pre-edit is dropped and only the commit is taken.
    facts.retain(|event| match event {
        crate::configure::input::InputEvent::ImeCommit(text) => {
            composed = true;
            if !text.is_empty() {
                ops.push(Op::Commit(text.clone()));
            }
            false
        }
        crate::configure::input::InputEvent::ImePreedit(_) => false,
        _ => true,
    });
    if !composed {
        facts.retain(|event| match event {
            crate::configure::input::InputEvent::Text(text) if !text.is_empty() => {
                ops.push(Op::Insert(text.clone()));
                false
            }
            crate::configure::input::InputEvent::Paste(text) if !text.is_empty() => {
                ops.push(Op::Paste(text.clone()));
                false
            }
            crate::configure::input::InputEvent::Key {
                key: crate::configure::input::Key::Enter,
                pressed: true,
                modifiers,
            } => {
                ops.push(Op::Enter(modifiers.shift));
                false
            }
            crate::configure::input::InputEvent::Key {
                key: crate::configure::input::Key::Backspace,
                pressed: true,
                ..
            } => {
                ops.push(Op::Backspace);
                false
            }
            crate::configure::input::InputEvent::Key {
                key: crate::configure::input::Key::Delete,
                pressed: true,
                ..
            } => {
                ops.push(Op::Delete);
                false
            }
            crate::configure::input::InputEvent::Key {
                key: crate::configure::input::Key::Tab,
                pressed: true,
                modifiers,
            } => {
                indent = Some(!modifiers.shift);
                false
            }
            _ => true,
        });
    }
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
        // Where the caret should end up, when the edit itself cannot say: a line opened above an
        // item leaves it after the new marker rather than at the start of the line pushed down.
        use crate::configure::EditRun;
        let (span, text, run, place) = match op {
            Op::Insert(text) => {
                let span = match selected.is_empty() {
                    true => at..at,
                    false => marks::selection(source, &std::mem::take(&mut selected)),
                };
                (span, text, EditRun::Typing, None)
            }
            Op::Paste(text) | Op::Commit(text) => {
                let span = match selected.is_empty() {
                    true => at..at,
                    false => marks::selection(source, &std::mem::take(&mut selected)),
                };
                (span, text, EditRun::Alone, None)
            }
            // Enter asks the line what it means: a list continues itself, a heading ends, prose
            // writes the break the source spells. Whatever it answers is one edit.
            Op::Enter(shift) => {
                if !selected.is_empty() {
                    let span = std::mem::take(&mut selected);
                    (span, String::new(), EditRun::Alone, None)
                } else {
                    match page_enter::enter(source, caret_in_source, shift) {
                        page_enter::Answer::Edit(span, text) => {
                            (span, text, EditRun::Alone, None)
                        }
                        page_enter::Answer::Open(span, text, caret) => {
                            (span, text, EditRun::Alone, Some(caret))
                        }
                        page_enter::Answer::Nothing => {
                            at = caret_in_source;
                            continue;
                        }
                    }
                }
            }
            // In front of the content the marker turns back into the text it was written from, so
            // the line stops being a list instead of losing a character.
            Op::Backspace => {
                // A mark is not on screen, so a key aimed at one is answered by the word it belongs
                // to rather than by the bytes beside it: `**bold**` loses a letter, not a star.
                // A block being typed in is drawn as written, so there the stars *are* on screen and
                // one key takes one of them.
                let mark = match (selected.is_empty(), shown_as_written(&literal, caret_in_source))
                {
                    (true, false) => marks::backspace(source, caret_in_source),
                    _ => marks::Answer::Ordinary,
                };
                match (selected.is_empty(), mark, prefix::backspace(source, caret_in_source)) {
                    (_, marks::Answer::Edit(span, text), _) => {
                        (span, text, EditRun::Deletion, None)
                    }
                    (_, marks::Answer::Nothing, _) => {
                        at = caret_in_source;
                        continue;
                    }
                    (true, _, Some((span, text))) => (span, text, EditRun::Deletion, None),
                    (true, _, None) => {
                        (caret::left(shown, at)..at, String::new(), EditRun::Deletion, None)
                    }
                    // A selected table row means the row: the span grows to its lines so the
                    // table loses a row instead of keeping an empty one.
                    (false, _, _) => (
                        prefix::whole_row(source, &selected)
                            .unwrap_or_else(|| marks::selection(source, &selected)),
                        String::new(),
                        EditRun::Deletion,
                        None,
                    ),
                }
            }
            Op::Delete => {
                let mark = match (selected.is_empty(), shown_as_written(&literal, caret_in_source))
                {
                    (true, false) => marks::delete(source, caret_in_source),
                    _ => marks::Answer::Ordinary,
                };
                match mark {
                    marks::Answer::Edit(span, text) => (span, text, EditRun::Deletion, None),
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
                        EditRun::Deletion,
                        None,
                    ),
                }
            }
        };
        at = span.start + text.len();
        commands.push(crate::configure::Command::Edit { span, text, run });
        if let Some(place) = place {
            at = place;
            commands.push(crate::configure::Command::Caret { at: place, extend: false });
        }
    }
    commands
}

#[cfg(test)]
#[path = "page_keys_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "page_keys_tab_tests.rs"]
mod tab_tests;
