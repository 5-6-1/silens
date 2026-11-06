//! The editor: a [`text::Buffer`] plus a caret and a selection.
//!
//! The hard part of a text editor is the model — a rope, anchors that survive edits,
//! transactions with causality, undo/redo, and change notifications. That part is Zed's
//! (vendored under `vendor/zed`, see its README); this file is the thin layer that remembers
//! where the caret is and turns a keystroke into one transaction.
//!
//! Offsets here are **byte** offsets, because that is what `text::Buffer` speaks. Line and
//! column are derived from them through the rope, which costs O(log n) instead of a scan.

use std::path::Path;

use text::{Buffer, BufferId, Point, ReplicaId};

/// One editable document.
pub(crate) struct Editor {
    buffer: Buffer,
    /// Caret, as a byte offset.
    caret: usize,
    /// The other end of the selection; `None` when nothing is selected.
    anchor: Option<usize>,
    /// A composition the IME owns: the byte range being composed.
    composition: Option<(usize, usize)>,
    /// Set by an IME commit this frame, so the platform's duplicate text event is dropped.
    ime_commit: bool,
    /// Whether the document was edited since the last `take_changed`.
    changed: bool,
}

// Some of these are the painter's and the input layer's future calls; the probe below
// already exercises the rest, and the allow goes away with the next commit.
#[allow(dead_code)]
impl Editor {
    /// An empty document.
    pub(crate) fn new() -> Self {
        Self::from_text(String::new())
    }

    /// A document held whole in memory.
    pub(crate) fn from_text(text: String) -> Self {
        let buffer = Buffer::new(ReplicaId::LOCAL, BufferId::new(1).expect("buffer id"), text);
        Self {
            buffer,
            caret: 0,
            anchor: None,
            composition: None,
            ime_commit: false,
            changed: false,
        }
    }

    /// A document read from disk.
    pub(crate) fn open(path: &Path) -> std::io::Result<Self> {
        let bytes = std::fs::read(path)?;
        // A move for valid UTF-8 (the common case); a copy only when the file is broken.
        let text = String::from_utf8(bytes)
            .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned());
        Ok(Self::from_text(text))
    }

    /// The whole text. A copy, so call it for saving, not for painting.
    pub(crate) fn text(&self) -> String {
        self.buffer.snapshot().text()
    }

    /// Bytes in the document.
    pub(crate) fn len(&self) -> usize {
        self.buffer.snapshot().len()
    }

    /// Rows in the document (at least one).
    pub(crate) fn line_count(&self) -> usize {
        // `row_count` is the number of rows, not the index of the last one.
        (self.buffer.snapshot().row_count() as usize).max(1)
    }

    /// Characters shown for a row, capped so a 1 MB line is never copied whole.
    pub(crate) fn line_prefix(&self, row: usize, max_chars: usize) -> String {
        self.row_range(row)
            .map(|(start, end)| {
                self.buffer.snapshot().chars_for_range(start..end).take(max_chars).collect()
            })
            .unwrap_or_default()
    }

    /// The whole text of a row, without the newline.
    pub(crate) fn line_text(&self, row: usize) -> String {
        self.row_range(row)
            .map(|(start, end)| self.buffer.snapshot().chars_for_range(start..end).collect())
            .unwrap_or_default()
    }

    /// Row and column of a byte offset.
    pub(crate) fn line_col(&self, offset: usize) -> (usize, usize) {
        let point = self.buffer.snapshot().offset_to_point(offset.min(self.len()));
        (point.row as usize, point.column as usize)
    }

    /// Byte offset of a row and column.
    pub(crate) fn offset_of(&self, row: usize, column: usize) -> usize {
        let snapshot = self.buffer.snapshot();
        let row = (row as u32).min(snapshot.row_count());
        let column = (column as u32).min(snapshot.line_len(row));
        snapshot.point_to_offset(Point::new(row, column))
    }

    pub(crate) fn caret(&self) -> usize {
        self.caret
    }

    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        (anchor != self.caret).then(|| (anchor.min(self.caret), anchor.max(self.caret)))
    }

    /// Move the caret, optionally extending the selection.
    pub(crate) fn move_caret(&mut self, offset: usize, extend: bool) {
        let offset = offset.min(self.len());
        if extend {
            self.anchor.get_or_insert(self.caret);
        } else {
            self.anchor = None;
        }
        self.composition = None;
        self.caret = offset;
    }

    /// Insert text at the caret, replacing the selection.
    pub(crate) fn insert(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let (start, end) = self.range();
        self.apply((start, end), text);
        self.caret = start + text.len();
        self.anchor = None;
    }

    pub(crate) fn backspace(&mut self) {
        let (start, end) = match self.selection() {
            Some(range) => range,
            None => {
                if self.caret == 0 {
                    return;
                }
                let rope = self.buffer.snapshot().as_rope().clone();
                (rope.floor_char_boundary(self.caret - 1), self.caret)
            }
        };
        self.apply((start, end), "");
        self.caret = start;
        self.anchor = None;
    }

    pub(crate) fn delete_forward(&mut self) {
        let (start, end) = match self.selection() {
            Some(range) => range,
            None => {
                let len = self.len();
                if self.caret >= len {
                    return;
                }
                let rope = self.buffer.snapshot().as_rope().clone();
                (self.caret, rope.ceil_char_boundary(self.caret + 1))
            }
        };
        self.apply((start, end), "");
        self.caret = start;
        self.anchor = None;
    }

    pub(crate) fn select_all(&mut self) {
        self.anchor = Some(0);
        self.caret = self.len();
    }

    pub(crate) fn undo(&mut self) -> bool {
        self.buffer.undo().is_some()
    }

    pub(crate) fn redo(&mut self) -> bool {
        self.buffer.redo().is_some()
    }

    /// Where a composition is being built.
    pub(crate) fn composition(&self) -> Option<(usize, usize)> {
        self.composition
    }

    /// Show `text` as the composition: it replaces the previous composition text.
    pub(crate) fn ime_preedit(&mut self, text: &str) {
        let at = match self.composition {
            Some((from, to)) => {
                self.apply((from, to), text);
                from
            }
            None => {
                let at = self.caret;
                self.apply((at, at), text);
                at
            }
        };
        let end = at + text.len();
        self.composition = (!text.is_empty()).then_some((at, end));
        self.caret = end;
    }

    /// End a composition with `text`.
    pub(crate) fn ime_commit(&mut self, text: &str) {
        self.ime_preedit(text);
        self.composition = None;
        self.ime_commit = true;
    }

    /// Abandon a composition: the text the IME put there is removed.
    pub(crate) fn ime_cancel(&mut self) {
        if let Some((from, to)) = self.composition.take() {
            self.apply((from, to), "");
            self.caret = from;
        }
    }

    /// Whether this frame's text came from the IME, so a duplicate text event is dropped.
    pub(crate) fn ime_owns_text(&self) -> bool {
        self.ime_commit || self.composition.is_some()
    }

    /// Reset the per-frame input provenance.
    pub(crate) fn end_input_frame(&mut self) {
        self.ime_commit = false;
    }

    /// Whether the document was edited since the last call.
    pub(crate) fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// Characters in a range, for the painter.
    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        self.buffer.snapshot().chars_for_range(from..to).collect()
    }

    /// The byte range of a row, without its newline.
    fn row_range(&self, row: usize) -> Option<(usize, usize)> {
        let snapshot = self.buffer.snapshot();
        if row as u32 > snapshot.row_count() {
            return None;
        }
        let start = snapshot.point_to_offset(Point::new(row as u32, 0));
        let end = snapshot.point_to_offset(Point::new(row as u32, snapshot.line_len(row as u32)));
        Some((start, end))
    }

    /// The byte range an edit would replace.
    fn range(&self) -> (usize, usize) {
        self.selection().unwrap_or((self.caret, self.caret))
    }

    /// Apply one edit as a single transaction.
    fn apply(&mut self, range: (usize, usize), text: &str) {
        let len = self.len();
        let start = range.0.min(len);
        let end = range.1.min(len).max(start);
        self.buffer.edit([(start..end, text.to_owned())]);
        self.changed = true;
        self.anchor = None;
    }
}

#[cfg(test)]
mod tests {
    use super::Editor;

    #[test]
    fn typing_inserts_at_the_caret() {
        let mut editor = Editor::new();
        editor.insert("abc");
        assert_eq!(editor.text(), "abc");
        assert_eq!(editor.caret(), 3);
    }

    #[test]
    fn a_chinese_character_is_one_character() {
        let mut editor = Editor::new();
        editor.insert("中文行");
        assert_eq!(editor.line_count(), 1);
        assert_eq!(editor.line_col(editor.caret()), (0, 9), "three bytes per character");
        editor.move_caret(3, false);
        editor.insert("第");
        assert_eq!(editor.text(), "中第文行");
    }

    #[test]
    fn backspace_removes_a_whole_character() {
        let mut editor = Editor::new();
        editor.insert("第中");
        editor.backspace();
        assert_eq!(editor.text(), "第");
        assert_eq!(editor.caret(), 3);
    }

    #[test]
    fn a_newline_makes_a_row() {
        let mut editor = Editor::new();
        editor.insert("a\nb");
        assert_eq!(editor.line_count(), 2);
        assert_eq!(editor.line_text(0), "a");
        assert_eq!(editor.line_text(1), "b");
        assert_eq!(editor.line_col(editor.caret()), (1, 1));
    }

    #[test]
    fn undo_restores_the_previous_text() {
        let mut editor = Editor::new();
        editor.insert("hello");
        assert!(editor.undo());
        assert_eq!(editor.text(), "");
        assert!(editor.redo());
        assert_eq!(editor.text(), "hello");
    }

    #[test]
    fn a_repeated_pre_edit_replaces_the_composition() {
        let mut editor = Editor::new();
        editor.ime_preedit("z");
        editor.ime_preedit("zh");
        editor.ime_preedit("zhong");
        assert_eq!(editor.text(), "zhong", "refining a composition never appends");
        assert_eq!(editor.composition(), Some((0, 5)));
    }

    #[test]
    fn a_commit_keeps_the_text_once() {
        let mut editor = Editor::new();
        editor.ime_preedit("zhong");
        editor.ime_commit("中");
        assert_eq!(editor.text(), "中");
        assert_eq!(editor.composition(), None);
        assert!(editor.ime_owns_text());
        editor.end_input_frame();
        assert!(!editor.ime_owns_text());
    }

    #[test]
    fn a_cancelled_composition_leaves_nothing_behind() {
        let mut editor = Editor::new();
        editor.ime_preedit("zhong");
        editor.ime_cancel();
        assert_eq!(editor.text(), "");
        assert_eq!(editor.composition(), None);
    }
}
