//! The editing model: caret, selection, typing, and undo.
//!
//! A document has one of two bodies: Zed's [`text::Buffer`] (a rope, editable) or a [`Mapped`]
//! file (read-only, drawn straight from the mapping). Both speak **byte** offsets; a *column* is
//! counted in characters, and the only conversion lives in [`Doc::line_col`] and [`Doc::index_of`].

use std::borrow::Cow;
use std::path::Path;

use super::editor_model::Editor;
use super::mapped::Mapped;

/// Where a document's text comes from: a rope to edit, a mapping to read.
enum Body {
    /// Editable, with undo; boxed because the editor dwarfs a mapping.
    Rope(Box<Editor>),
    /// Read-only, paged in by the operating system; shared with background workers.
    Mapped(std::sync::Arc<Mapped>),
}

/// A document with a caret, a selection, and an undo history.
pub(crate) struct Doc {
    body: Body,
    /// Caret and anchor for a mapped body; the rope keeps its own, with undo.
    caret: usize,
    anchor: Option<usize>,
}

impl Doc {
    /// A document held whole in memory.
    pub(crate) fn new(text: String) -> Self {
        Self { body: Body::Rope(Box::new(Editor::from_text(text))), caret: 0, anchor: None }
    }

    /// A document read from disk.
    pub(crate) fn load(path: &Path) -> std::io::Result<Self> {
        Ok(Self { body: Body::Rope(Box::new(Editor::open(path)?)), caret: 0, anchor: None })
    }

    /// A document that is a mapping of `mapped`: read-only and never loaded whole.
    pub(crate) fn from_mapped(mapped: Mapped) -> Self {
        Self { body: Body::Mapped(std::sync::Arc::new(mapped)), caret: 0, anchor: None }
    }

    /// The mapping, for a worker that measures without the model.
    pub(crate) fn mapped_arc(&self) -> Option<std::sync::Arc<Mapped>> {
        match &self.body {
            Body::Rope(_) => None,
            Body::Mapped(mapped) => Some(mapped.clone()),
        }
    }

    /// How far the index scan got; `None` for a rope or a finished scan.
    pub(crate) fn mapped_progress(&self) -> Option<u8> {
        match &self.body {
            Body::Rope(_) => None,
            Body::Mapped(mapped) => mapped.progress(),
        }
    }

    /// The whole buffer. A copy: for saving, never for painting.
    pub(crate) fn text(&self) -> Cow<'_, str> {
        match &self.body {
            Body::Rope(editor) => Cow::Owned(editor.text()),
            Body::Mapped(mapped) => {
                Cow::Owned(String::from_utf8_lossy(&mapped.slice(0, mapped.len())).into_owned())
            }
        }
    }

    pub(crate) fn len(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.len(),
            Body::Mapped(mapped) => mapped.len() as usize,
        }
    }

    pub(crate) fn caret(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.caret(),
            Body::Mapped(_) => self.caret,
        }
    }

    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        match &self.body {
            Body::Rope(editor) => editor.selection(),
            Body::Mapped(_) => {
                self.anchor.map(|anchor| (anchor.min(self.caret), anchor.max(self.caret)))
            }
        }
    }

    pub(crate) fn selected_text(&self) -> Option<String> {
        let (from, to) = self.selection()?;
        Some(self.slice(from, to))
    }

    pub(crate) fn insert(&mut self, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.insert(text);
        }
    }

    pub(crate) fn backspace(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.backspace();
        }
    }

    pub(crate) fn delete_forward(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.delete_forward();
        }
    }

    pub(crate) fn undo(&mut self) -> bool {
        match &mut self.body {
            Body::Rope(editor) => editor.undo(),
            Body::Mapped(_) => false,
        }
    }

    pub(crate) fn redo(&mut self) -> bool {
        match &mut self.body {
            Body::Rope(editor) => editor.redo(),
            Body::Mapped(_) => false,
        }
    }

    pub(crate) fn move_caret(&mut self, to: usize, select: bool) {
        match &mut self.body {
            Body::Rope(editor) => editor.move_caret(to, select),
            Body::Mapped(_) => {
                let to = to.min(self.len());
                self.anchor = if select { Some(self.anchor.unwrap_or(self.caret)) } else { None };
                self.caret = to;
            }
        }
    }

    pub(crate) fn select_all(&mut self) {
        match &mut self.body {
            Body::Rope(editor) => editor.select_all(),
            Body::Mapped(_) => {
                self.anchor = Some(0);
                self.caret = self.len();
            }
        }
    }

    pub(crate) fn line_count(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.line_count(),
            Body::Mapped(mapped) => mapped.line_count(),
        }
    }

    /// The byte offset where the last row starts.
    pub(crate) fn offset_of_last_row(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.offset_at_column(editor.line_count().saturating_sub(1), 0),
            Body::Mapped(mapped) => {
                mapped.line_start(mapped.line_count().saturating_sub(1)) as usize
            }
        }
    }

    /// The byte offset of the previous character, for a left arrow.
    pub(crate) fn prev_char(&self, offset: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.prev_char(offset),
            Body::Mapped(_) => super::doc_mapped::prev_char(self, offset),
        }
    }

    /// The byte offset of the next character, for a right arrow.
    pub(crate) fn next_char(&self, offset: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.next_char(offset),
            Body::Mapped(_) => super::doc_mapped::next_char(self, offset),
        }
    }

    /// Replace a byte range with `text`.
    pub(crate) fn replace_range(&mut self, from: usize, to: usize, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.move_caret(from, false);
            editor.move_caret(to, true);
            if text.is_empty() {
                editor.backspace();
            } else {
                editor.insert(text);
            }
        }
    }

    /// Every match of `needle`, as byte ranges.
    pub(crate) fn find(&self, needle: &str, case: bool) -> Vec<(usize, usize)> {
        self.find_within(needle, case, usize::MAX)
    }

    /// Every match, reading at most `budget` bytes.
    pub(crate) fn find_within(
        &self, needle: &str, case: bool, budget: usize,
    ) -> Vec<(usize, usize)> {
        match &self.body {
            Body::Rope(editor) => editor.find_within(needle, case, budget),
            Body::Mapped(mapped) => super::doc_mapped::find(mapped, needle, case, budget),
        }
    }

    /// Bytes are the model's own unit now; the helpers remain for callers that think in both.
    pub(crate) fn byte_of_char(&self, index: usize) -> usize {
        index
    }

    pub(crate) fn char_of_byte(&self, byte: usize) -> usize {
        byte
    }

    /// Characters shown for a row, capped so a 1 MB line is never copied whole.
    pub(crate) fn line_prefix(&self, index: usize, max_chars: usize) -> String {
        match &self.body {
            Body::Rope(editor) => editor.line_prefix(index, max_chars),
            Body::Mapped(mapped) => mapped.line_prefix(index, max_chars),
        }
    }

    pub(crate) fn line_text(&self, index: usize) -> String {
        match &self.body {
            Body::Rope(editor) => editor.line_text(index),
            Body::Mapped(mapped) => mapped.line(index).to_owned(),
        }
    }

    /// Row and **character** column of a byte offset: the painter works in characters.
    pub(crate) fn line_col(&self, index: usize) -> (usize, usize) {
        match &self.body {
            Body::Rope(editor) => {
                let (row, _) = editor.line_col(index);
                (row, editor.char_column(row, index))
            }
            Body::Mapped(mapped) => {
                let row = mapped.row_of(index as u64);
                let start = mapped.line_start(row) as usize;
                // Counting the characters before a caret means reading from the row start. On a
                // file that is one 500 MB line a drag asked for 500 MB of that, per frame, and
                // the window stopped answering. Only what a column can show is ever needed.
                const COLUMN_WINDOW: usize = 200_000;
                let to = index.min(start.saturating_add(COLUMN_WINDOW));
                let column = mapped
                    .slice(start as u64, to as u64)
                    .iter()
                    .filter(|byte| (**byte & 0xC0) != 0x80)
                    .count();
                (row, column)
            }
        }
    }

    /// Byte offset of a row and character column: the only place a click becomes an offset.
    pub(crate) fn index_of(&self, line: usize, column: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => {
                if line >= editor.line_count() {
                    return self.offset_of_last_row();
                }
                editor.offset_at_column(line, column)
            }
            Body::Mapped(mapped) => {
                if line >= mapped.line_count() {
                    return self.offset_of_last_row();
                }
                let start = mapped.line_start(line);
                // Only the characters up to the column are needed. Asking for the row itself
                // copied it whole, which on a 500 MB single line froze the window on a click.
                let head = mapped.line_prefix(line, column.saturating_add(1));
                match head.char_indices().nth(column) {
                    Some((offset, _)) => start as usize + offset,
                    None => start as usize + head.len(),
                }
            }
        }
    }

    /// The bytes of a range, as text: what a stepping search reads one window at a time.
    pub(crate) fn bytes_in(&self, from: usize, to: usize) -> String {
        match &self.body {
            Body::Rope(editor) => editor.text_in(from, to),
            Body::Mapped(mapped) => {
                String::from_utf8_lossy(mapped.slice(from as u64, to as u64).as_slice())
                    .into_owned()
            }
        }
    }

    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        match &self.body {
            Body::Rope(editor) => editor.slice(from, to),
            Body::Mapped(mapped) => {
                String::from_utf8_lossy(&mapped.slice(from as u64, to as u64)).into_owned()
            }
        }
    }

    /// Whether the document changed since the last call.
    pub(crate) fn take_changed(&mut self) -> bool {
        match &mut self.body {
            Body::Rope(editor) => editor.take_changed(),
            Body::Mapped(_) => false,
        }
    }

    /// The IME composition range, in bytes.
    pub(crate) fn composition(&self) -> Option<(usize, usize)> {
        match &self.body {
            Body::Rope(editor) => editor.composition(),
            Body::Mapped(_) => None,
        }
    }

    pub(crate) fn ime_preedit(&mut self, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.ime_preedit(text);
        }
    }

    pub(crate) fn ime_commit(&mut self, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.ime_commit(text);
        }
    }

    pub(crate) fn ime_cancel(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.ime_cancel();
        }
    }

    pub(crate) fn ime_owns_text(&self) -> bool {
        match &self.body {
            Body::Rope(editor) => editor.ime_owns_text(),
            Body::Mapped(_) => false,
        }
    }

    pub(crate) fn end_input_frame(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.end_input_frame();
        }
    }
}

#[cfg(test)]
#[path = "doc_tests.rs"]
mod doc_tests;
