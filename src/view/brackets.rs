//! Rainbow brackets: the depth a bracket sits at, and the colours that say so.
//!
//! The colour of a bracket is decided by how deep it is, so the painter needs the depth at the
//! start of the row and every bracket's depth inside it. Both come from one scan that skips what
//! is not code — a `(` inside a string would shift every colour after it on the row and, worse,
//! every row below.
//!
//! The depth of a row depends on every row above it, so it is built forward, one budgeted slice
//! per frame, and remembered. A row whose depth is not known yet paints its brackets in the
//! syntax colours, which is what the reader sees anyway while the index fills in.

use crate::doc_model::doc::Doc;

/// How long a frame may spend extending the depth index.
pub(crate) const BUDGET: std::time::Duration = std::time::Duration::from_millis(3);

/// One bracket in a row: where it is, and how deep the code is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mark {
    /// Byte offset in the row's text.
    pub(crate) at: usize,
    /// Byte length of the bracket itself.
    pub(crate) len: usize,
    /// Depth of the bracket: the opening one sits at the depth it opens.
    pub(crate) depth: i32,
}

/// The state a scan carries from one row to the next.
#[derive(Clone, Copy, Default)]
pub(crate) struct Lexer {
    block_comment: bool,
}

impl Lexer {
    /// A scanner starting in the state a row begins in.
    pub(crate) fn start(entry: Entry) -> Self {
        Self { block_comment: entry.comment }
    }

    /// Every bracket on the row, with its depth, and the depth the row ends at.
    pub(crate) fn marks(&mut self, text: &str, depth: i32) -> (Vec<Mark>, i32) {
        let bytes = text.as_bytes();
        let mut marks = Vec::new();
        let mut depth = depth;
        let mut quote: Option<u8> = None;
        let mut i = 0;
        while i < bytes.len() {
            let byte = bytes[i];
            if let Some(closing) = quote {
                if byte == b'\\' {
                    i += 2;
                    continue;
                }
                if byte == closing {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if self.block_comment {
                if byte == b'*' && bytes.get(i + 1) == Some(&b'/') {
                    self.block_comment = false;
                    i += 2;
                    continue;
                }
                i += 1;
                continue;
            }
            match byte {
                b'/' if bytes.get(i + 1) == Some(&b'/') => break,
                b'/' if bytes.get(i + 1) == Some(&b'*') => {
                    self.block_comment = true;
                    i += 2;
                }
                b'"' | b'`' => {
                    quote = Some(byte);
                    i += 1;
                }
                b'\'' if closes_within_three(bytes, i) => {
                    quote = Some(b'\'');
                    i += 1;
                }
                b'(' | b'[' | b'{' => {
                    marks.push(Mark { at: i, len: 1, depth });
                    depth = depth.saturating_add(1);
                    i += 1;
                }
                b')' | b']' | b'}' => {
                    depth = depth.saturating_sub(1);
                    marks.push(Mark { at: i, len: 1, depth });
                    i += 1;
                }
                _ => i += 1,
            }
        }
        (marks, depth)
    }
}

/// Whether the apostrophe at `at` opens a character literal rather than a lifetime or prose.
fn closes_within_three(bytes: &[u8], at: usize) -> bool {
    match bytes.get(at + 1) {
        Some(b'\\') => bytes.get(at + 3) == Some(&b'\''),
        Some(_) => bytes.get(at + 2) == Some(&b'\''),
        None => false,
    }
}

/// The bracket depth at the start of each row, as far as it has been walked.
#[derive(Default)]
pub(crate) struct Depths {
    /// `starts[row]` is the state the row begins in; index `0` is the top of the file.
    starts: Vec<Entry>,
    /// The row count the walk was started for.
    rows: usize,
}

/// What a row begins with: how deep the code is, and whether a comment is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) depth: i32,
    pub(crate) comment: bool,
}

impl Depths {
    /// An index for a document of `rows` rows, starting at depth zero.
    pub(crate) fn new(rows: usize) -> Self {
        Self { starts: vec![Entry { depth: 0, comment: false }], rows }
    }

    /// The state a row starts in, once the walk has reached it.
    pub(crate) fn entry_of(&self, row: usize) -> Option<Entry> {
        self.starts.get(row).copied()
    }

    /// Walk forward until the budget runs out or the document ends.
    ///
    /// The row count is told here rather than at construction: the index is made before the tab
    /// is drawn, and a reload changes the count under it. A different count starts over, because
    /// every depth below the change is about text that moved.
    pub(crate) fn grow(&mut self, doc: &Doc, rows: usize, budget: std::time::Duration) {
        if rows != self.rows {
            *self = Depths::new(rows);
        }
        let deadline = std::time::Instant::now() + budget;
        while self.starts.len() < self.rows {
            let row = self.starts.len().saturating_sub(1);
            let entry = *self.starts.last().unwrap_or(&Entry { depth: 0, comment: false });
            let mut lexer = Lexer { block_comment: entry.comment };
            let text = doc.line_prefix(row, super::wrap_map::LINE_CAP);
            let (_, depth) = lexer.marks(&text, entry.depth);
            self.starts.push(Entry { depth, comment: lexer.block_comment });
            if std::time::Instant::now() >= deadline {
                break;
            }
        }
    }
}

#[cfg(test)]
#[path = "brackets_tests.rs"]
mod tests;
