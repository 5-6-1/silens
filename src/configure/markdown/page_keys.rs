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
            // In front of the content the marker turns back into the text it was written from, so
            // the line stops being a list instead of losing a character.
            Op::Backspace => {
                match (selected.is_empty(), prefix::backspace(source, caret_in_source)) {
                    (true, Some((span, text))) => (span, text),
                    (true, None) => (caret::left(shown, at)..at, String::new()),
                    // A selected table row means the row: the span grows to its lines so the
                    // table loses a row instead of keeping an empty one.
                    (false, _) => (
                        prefix::whole_row(source, &selected)
                            .unwrap_or_else(|| std::mem::take(&mut selected)),
                        String::new(),
                    ),
                }
            }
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

    #[test]
    fn typing_into_prose_shows_only_the_typed_bytes_as_characters() {
        // The reader typed `xy` at the end of this line: the bold word must keep being bold.
        let source = "一 **粗** 二xy";
        let mut blocks = super::super::map::blocks(source);
        let at = source.len() - 2;
        crate::configure::markdown::literal::literal_span(&mut blocks, source, at..source.len());
        let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
        assert!(
            runs.iter().any(|run| run.text == "粗" && run.style == super::super::map::Style::Bold)
        );
        assert!(
            runs.iter().any(|run| run.text == "xy" && run.style == super::super::map::Style::Plain)
        );
        // And the marks that were already rendered are still not on screen.
        assert!(!runs.iter().any(|run| run.text.contains("**")));
    }

    #[test]
    fn the_character_typed_inside_a_link_is_not_part_of_it_yet() {
        // The reader is in the middle of a link's text. The character they just wrote has to show,
        // and it is not a link until 「刷新」 makes it one.
        let source = "[链x接](u)";
        let mut blocks = super::super::map::blocks(source);
        let at = source.find('x').expect("the typed byte");
        crate::configure::markdown::literal::literal_span(&mut blocks, source, at..at + 1);
        let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
        let typed = runs.iter().find(|run| run.text == "x").expect("the typed character");
        assert_eq!(typed.url, None, "the typo is not a link yet");
        assert!(
            runs.iter().any(|run| run.text == "链" && run.url.is_some()),
            "its neighbours still are"
        );
    }

    #[test]
    fn the_marks_of_a_word_being_typed_are_characters() {
        // The reader just wrote `**a**` in one go. It is not bold yet: 「刷新」 decides that, and
        // rendering it early would decide a sentence they are still writing.
        let source = "**a**";
        let mut blocks = super::super::map::blocks(source);
        crate::configure::markdown::literal::literal_span(&mut blocks, source, 0..source.len());
        let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
        assert!(
            runs.iter()
                .any(|run| run.text == "**a**" && run.style == super::super::map::Style::Plain),
            "the typed bytes are drawn as written: {runs:?}"
        );
        assert!(
            !runs.iter().any(|run| run.style == super::super::map::Style::Bold),
            "nothing of it is bold yet: {runs:?}"
        );
    }

    #[test]
    fn a_word_written_before_the_edit_is_still_bold() {
        // A bold word the reader already wrote stays a bold word while they type after it.
        let source = "**粗体** 和x";
        let mut blocks = super::super::map::blocks(source);
        let at = source.len() - 1;
        crate::configure::markdown::literal::literal_span(&mut blocks, source, at..source.len());
        let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
        assert!(
            runs.iter()
                .any(|run| run.text == "粗体" && run.style == super::super::map::Style::Bold),
            "the earlier word keeps its style: {runs:?}"
        );
    }
}

#[cfg(test)]
#[path = "page_keys_tab_tests.rs"]
mod tab_tests;
