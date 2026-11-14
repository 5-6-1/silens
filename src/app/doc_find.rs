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
            Body::Mapped(mapped) => crate::app::doc_mapped::find(mapped, needle, case, budget),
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

    /// A window into a row: `max_chars` characters starting at `from`, without copying the row.
    pub(crate) fn line_window(&self, index: usize, from: usize, max_chars: usize) -> String {
        match &self.body {
            Body::Rope(editor) => editor.line_window(index, from, max_chars),
            Body::Mapped(mapped) => mapped.line_window(index, from, max_chars),
        }
    }
}
