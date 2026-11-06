//! The editing model: caret, selection, typing, and undo.
//!
//! The storage underneath is Zed's [`text::Buffer`] — a rope with anchors, transactions and
//! undo (vendored under `vendor/zed`). It speaks **byte** offsets, and so does this file:
//! mixing characters and bytes is what produced a caret that ran off the end of Chinese text.
//! A *column*, however, is counted in characters, because that is what the painter needs, so
//! the only conversion in the app lives in [`Doc::line_col`] and [`Doc::index_of`].

use std::borrow::Cow;
use std::path::Path;

use super::editor_model::Editor;

/// A document with a caret, a selection, and an undo history.
pub(crate) struct Doc {
    editor: Editor,
}

impl Doc {
    /// A document held whole in memory.
    pub(crate) fn new(text: String) -> Self {
        Self { editor: Editor::from_text(text) }
    }

    /// A document read from disk.
    pub(crate) fn load(path: &Path) -> std::io::Result<Self> {
        Ok(Self { editor: Editor::open(path)? })
    }

    /// The whole buffer. A copy, so call it for saving, not for painting.
    pub(crate) fn text(&self) -> Cow<'_, str> {
        Cow::Owned(self.editor.text())
    }

    /// Bytes in the document.
    pub(crate) fn len(&self) -> usize {
        self.editor.len()
    }

    /// Caret position, in bytes.
    pub(crate) fn caret(&self) -> usize {
        self.editor.caret()
    }

    /// The selection, in bytes.
    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        self.editor.selection()
    }

    pub(crate) fn selected_text(&self) -> Option<String> {
        let (from, to) = self.selection()?;
        Some(self.slice(from, to))
    }

    pub(crate) fn insert(&mut self, text: &str) {
        self.editor.insert(text);
    }

    pub(crate) fn backspace(&mut self) {
        self.editor.backspace();
    }

    pub(crate) fn delete_forward(&mut self) {
        self.editor.delete_forward();
    }

    pub(crate) fn undo(&mut self) -> bool {
        self.editor.undo()
    }

    pub(crate) fn redo(&mut self) -> bool {
        self.editor.redo()
    }

    pub(crate) fn move_caret(&mut self, to: usize, select: bool) {
        self.editor.move_caret(to, select);
    }

    pub(crate) fn select_all(&mut self) {
        self.editor.select_all();
    }

    pub(crate) fn line_count(&self) -> usize {
        self.editor.line_count()
    }

    /// The byte offset where the last row starts.
    pub(crate) fn offset_of_last_row(&self) -> usize {
        self.editor.offset_at_column(self.editor.line_count().saturating_sub(1), 0)
    }

    /// The byte offset of the previous character, for a left arrow.
    pub(crate) fn prev_char(&self, offset: usize) -> usize {
        self.editor.prev_char(offset)
    }

    /// The byte offset of the next character, for a right arrow.
    pub(crate) fn next_char(&self, offset: usize) -> usize {
        self.editor.next_char(offset)
    }

    /// Replace a byte range with `text`.
    pub(crate) fn replace_range(&mut self, from: usize, to: usize, text: &str) {
        self.editor.move_caret(from, false);
        self.editor.move_caret(to, true);
        if text.is_empty() {
            self.editor.backspace();
        } else {
            self.editor.insert(text);
        }
    }

    /// Every match of `needle`, as byte ranges.
    pub(crate) fn find(&self, needle: &str, case: bool) -> Vec<(usize, usize)> {
        self.editor.find_within(needle, case, usize::MAX)
    }

    /// Every match, reading at most `budget` bytes.
    pub(crate) fn find_within(
        &self, needle: &str, case: bool, budget: usize,
    ) -> Vec<(usize, usize)> {
        self.editor.find_within(needle, case, budget)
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
        self.editor.line_prefix(index, max_chars)
    }

    pub(crate) fn line_text(&self, index: usize) -> String {
        self.editor.line_text(index)
    }

    /// Row and **character** column of a byte offset: the painter works in characters.
    pub(crate) fn line_col(&self, index: usize) -> (usize, usize) {
        let (row, _) = self.editor.line_col(index);
        (row, self.editor.char_column(row, index))
    }

    /// Byte offset of a row and character column: the only place a click becomes an offset.
    pub(crate) fn index_of(&self, line: usize, column: usize) -> usize {
        if line >= self.line_count() {
            return self.offset_of_last_row();
        }
        self.editor.offset_at_column(line, column)
    }

    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        self.editor.slice(from, to)
    }

    /// Whether the document changed since the last call.
    pub(crate) fn take_changed(&mut self) -> bool {
        self.editor.take_changed()
    }

    /// The IME composition range, in bytes.
    pub(crate) fn composition(&self) -> Option<(usize, usize)> {
        self.editor.composition()
    }

    pub(crate) fn ime_preedit(&mut self, text: &str) {
        self.editor.ime_preedit(text);
    }

    pub(crate) fn ime_commit(&mut self, text: &str) {
        self.editor.ime_commit(text);
    }

    pub(crate) fn ime_cancel(&mut self) {
        self.editor.ime_cancel();
    }

    pub(crate) fn ime_owns_text(&self) -> bool {
        self.editor.ime_owns_text()
    }

    pub(crate) fn end_input_frame(&mut self) {
        self.editor.end_input_frame();
    }
    /// The word around a byte offset, as a byte range.
    ///
    /// The character under the offset decides: a word character selects its run, and anything
    /// else falls back to the run just before it (a caret at the end of a word still selects
    /// it). Between two non-word characters there is no word. On CJK text a run never ends, so
    /// it stops at punctuation, whitespace or the row edge.
    pub(crate) fn word_at(&self, offset: usize) -> Option<(usize, usize)> {
        let (row, _) = self.editor.line_col(offset);
        let line = self.editor.line_text(row);
        let start = self.editor.offset_of(row, 0);
        let local = offset.clamp(start, start + line.len()) - start;
        let is_word = |character: char| character.is_alphanumeric() || character == '_';
        let head = line[..local].chars().rev().take_while(|c| is_word(*c)).count();
        let tail = line[local..].chars().take_while(|c| is_word(*c)).count();
        if head == 0 && tail == 0 {
            return None;
        }
        let head_bytes: usize = line[..local].chars().rev().take(head).map(|c| c.len_utf8()).sum();
        let tail_bytes: usize = line[local..].chars().take(tail).map(|c| c.len_utf8()).sum();
        Some((start + local - head_bytes, start + local + tail_bytes))
    }
}

#[cfg(test)]
#[path = "doc_tests.rs"]
mod doc_tests;
