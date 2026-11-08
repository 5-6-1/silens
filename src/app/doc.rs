//! The editing model: caret, selection, typing, and undo.
//!
//! A document has one of two bodies. The editable one is Zed's [`text::Buffer`] — a rope with
//! anchors, transactions and undo. The read-only one is a [`Mapped`] file: the bytes stay in the
//! operating system and the viewer renders rows straight out of the mapping, which is what lets a
//! 500 MB file open without building a rope character by character.
//!
//! Both speak **byte** offsets, and so does this file: mixing characters and bytes is what produced
//! a caret that ran off the end of Chinese text. A *column*, however, is counted in characters,
//! because that is what the painter needs, so the only conversion in the app lives in
//! [`Doc::line_col`] and [`Doc::index_of`].

use std::borrow::Cow;
use std::path::Path;

use super::editor_model::Editor;
use super::mapped::Mapped;

/// Where a document's text comes from.
enum Body {
    /// A rope: editable, with undo. Boxed because the editor is much larger than a mapping,
    /// and every `Doc` would otherwise be as big as the larger variant.
    Rope(Box<Editor>),
    /// A mapped file: read-only, paged in by the operating system.
    Mapped(Mapped),
}

/// A document with a caret, a selection, and an undo history.
pub(crate) struct Doc {
    body: Body,
    /// Caret and anchor for a mapped body. The rope keeps its own, with undo.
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
        Self { body: Body::Mapped(mapped), caret: 0, anchor: None }
    }

    /// The whole buffer. A copy, so call it for saving, not for painting.
    pub(crate) fn text(&self) -> Cow<'_, str> {
        match &self.body {
            Body::Rope(editor) => Cow::Owned(editor.text()),
            Body::Mapped(mapped) => {
                Cow::Owned(String::from_utf8_lossy(mapped.slice(0, mapped.len())).into_owned())
            }
        }
    }

    /// Bytes in the document.
    pub(crate) fn len(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.len(),
            Body::Mapped(mapped) => mapped.len() as usize,
        }
    }

    /// Caret position, in bytes.
    pub(crate) fn caret(&self) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.caret(),
            Body::Mapped(_) => self.caret,
        }
    }

    /// The selection, in bytes.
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
            Body::Mapped(_) => {
                let mut at = offset.min(self.len());
                loop {
                    if at == 0 {
                        return 0;
                    }
                    at -= 1;
                    if self.slice(at, at + 1).chars().next().is_some() {
                        return at;
                    }
                }
            }
        }
    }

    /// The byte offset of the next character, for a right arrow.
    pub(crate) fn next_char(&self, offset: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.next_char(offset),
            Body::Mapped(_) => {
                let len = self.len();
                let mut at = offset.min(len);
                while at < len {
                    at += 1;
                    if self.slice(at, (at + 4).min(len)).chars().next().is_some() {
                        return at;
                    }
                }
                len
            }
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
                let column = mapped
                    .slice(start as u64, index as u64)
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
                let text = mapped.line(line);
                // A column past the end of the row lands at the end, like a click beyond the text.
                text.char_indices()
                    .nth(column)
                    .map_or(start + text.len() as u64, |(offset, _)| start + offset as u64)
                    as usize
            }
        }
    }

    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        match &self.body {
            Body::Rope(editor) => editor.slice(from, to),
            Body::Mapped(mapped) => {
                String::from_utf8_lossy(mapped.slice(from as u64, to as u64)).into_owned()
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

    /// The word around a byte offset, as a byte range.
    ///
    /// The character under the offset decides: a word character selects its run, and anything
    /// else falls back to the run just before it (a caret at the end of a word still selects
    /// it). Between two non-word characters there is no word. On CJK text a run never ends, so
    /// it stops at punctuation, whitespace or the row edge.
    pub(crate) fn word_at(&self, offset: usize) -> Option<(usize, usize)> {
        let (row, _) = self.line_col(offset);
        let line = self.line_text(row);
        let start = self.index_of(row, 0);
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
