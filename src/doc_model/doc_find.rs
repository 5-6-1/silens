//! Searching, on either body: a rope walks itself, a mapping reads its bytes.
//!
//! A child module of `doc`, so it can see the body without widening the field's visibility.

use super::*;

impl Doc {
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
            Body::Mapped(mapped) => super::super::doc_mapped::find(mapped, needle, case, budget),
        }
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

    /// Bytes in a row, terminator included. Cheap on both bodies: the rope's sum tree knows it,
    /// the mapping's index has the next row's start.
    pub(crate) fn line_bytes(&self, index: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.line_bytes(index),
            Body::Mapped(mapped) => mapped.line_bytes(index),
        }
    }

    /// Byte offset where a row starts.
    pub(crate) fn row_start(&self, index: usize) -> usize {
        match &self.body {
            Body::Rope(editor) => editor.row_start(index),
            Body::Mapped(mapped) => mapped.line_start(index) as usize,
        }
    }

    /// Up to `max_chars` characters from a byte offset inside a row, and how many bytes they took.
    ///
    /// The step table walks a long row by bytes: skipping N characters one at a time is a walk
    /// over the rope's chunks on every call, so a 500 MB row never catches up with the reader.
    pub(crate) fn row_chunk(
        &self, index: usize, from_byte: usize, max_chars: usize,
    ) -> (String, usize) {
        let room = self.line_bytes(index).saturating_sub(from_byte);
        if room == 0 {
            return (String::new(), 0);
        }
        let start = self.row_start(index) + from_byte;
        let end = start + room.min(4 * max_chars + 4);
        let slice = self.slice(start, end);
        let taken: String =
            slice.chars().take_while(|ch| !matches!(ch, '\n' | '\r')).take(max_chars).collect();
        let bytes = taken.len();
        (taken, bytes)
    }
}
