//! The editing model: caret, selection, typing, and undo, all over one window of text.
//!
//! It is deliberately independent of egui. The viewer draws from this model, and the tests
//! below pin the behaviour that a text editor is expected to have (CJK included), so the
//! editing side can stop borrowing `TextEdit` without losing anything.
//!
//! Indices are **character** indices, not bytes: that is what a caret is, and it keeps
//! multi-byte text correct by construction.

/// One reversible edit, enough to undo and redo by replaying it backwards.
#[allow(dead_code)]
#[derive(Clone, Debug)]
enum Edit {
    Insert { at: usize, text: String },
    Remove { at: usize, text: String },
}

/// A window of text with a caret, an optional selection, and an undo history.
///
/// Not wired into the viewer yet: the widget step follows, and until then these methods
/// are exercised by the tests below rather than by the app.
#[derive(Default)]
pub(crate) struct Doc {
    text: String,
    /// Caret position, in characters.
    caret: usize,
    /// The other end of the selection; `None` when nothing is selected.
    anchor: Option<usize>,
    /// The IME composition string, drawn at the caret until it is committed.
    preedit: String,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

#[allow(dead_code)]
impl Doc {
    pub(crate) fn new(text: String) -> Self {
        Self { text, ..Self::default() }
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn caret(&self) -> usize {
        self.caret
    }

    /// The IME composition string, if one is in progress.
    pub(crate) fn preedit(&self) -> &str {
        &self.preedit
    }

    /// Set the composition string; empty text ends the composition.
    pub(crate) fn set_preedit(&mut self, text: String) {
        self.preedit = text;
    }

    /// Commit a composition: insert it and clear the pre-edit.
    pub(crate) fn commit(&mut self, text: &str) {
        self.preedit.clear();
        self.insert(text);
    }
    /// The current selection as a character range, if any.
    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        if anchor == self.caret {
            return None;
        }
        Some((anchor.min(self.caret), anchor.max(self.caret)))
    }

    pub(crate) fn selected_text(&self) -> Option<String> {
        let (from, to) = self.selection()?;
        Some(self.chars(from, to))
    }

    /// Insert text at the caret, replacing the selection.
    pub(crate) fn insert(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.delete_selection();
        let at = self.caret;
        let byte = self.byte_of(at);
        self.text.insert_str(byte, text);
        self.caret += text.chars().count();
        self.undo.push(Edit::Insert { at, text: text.to_owned() });
        self.redo.clear();
    }

    /// Delete the selection, or one character before the caret.
    pub(crate) fn backspace(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.caret == 0 {
            return;
        }
        let from = self.caret - 1;
        let text = self.chars(from, self.caret);
        self.remove(from, self.caret, text);
    }

    /// Delete the selection, or one character after the caret.
    pub(crate) fn delete_forward(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.caret >= self.len_chars() {
            return;
        }
        let text = self.chars(self.caret, self.caret + 1);
        self.remove(self.caret, self.caret + 1, text);
    }

    /// Undo the last edit. Returns `false` when there is nothing to undo.
    ///
    /// The stack keeps the *original* edit, not its inverse: undoing an insert means
    /// removing, and redoing it means inserting again, so the same record replays in both
    /// directions.
    pub(crate) fn undo(&mut self) -> bool {
        let Some(edit) = self.undo.pop() else {
            return false;
        };
        // The reverse of the recorded edit.
        match &edit {
            Edit::Insert { at, text } => {
                let end = at + text.chars().count();
                self.splice(*at, end, "");
                self.caret = *at;
            }
            Edit::Remove { at, text } => {
                self.splice(*at, *at, text);
                self.caret = at + text.chars().count();
            }
        }
        self.redo.push(edit);
        self.anchor = None;
        true
    }

    /// Redo the last undone edit. Returns `false` when there is nothing to redo.
    pub(crate) fn redo(&mut self) -> bool {
        let Some(edit) = self.redo.pop() else {
            return false;
        };
        match &edit {
            Edit::Insert { at, text } => {
                self.splice(*at, *at, text);
                self.caret = at + text.chars().count();
            }
            Edit::Remove { at, text } => {
                let end = at + text.chars().count();
                self.splice(*at, end, "");
                self.caret = *at;
            }
        }
        self.undo.push(edit);
        self.anchor = None;
        true
    }

    /// How many lines the buffer has; a trailing newline ends a line.
    pub(crate) fn line_count(&self) -> usize {
        super::doc_lines::line_count(&self.text)
    }

    /// Line `index` without its break, for drawing.
    pub(crate) fn line_text(&self, index: usize) -> &str {
        super::doc_lines::line_text(&self.text, index)
    }

    /// Line and column of a character index, both zero based.
    pub(crate) fn line_col(&self, index: usize) -> (usize, usize) {
        super::doc_lines::line_col(&self.text, index)
    }

    /// Character index of a line start, plus `column`, clamped to the line.
    pub(crate) fn index_of(&self, line: usize, column: usize) -> usize {
        super::doc_lines::index_of(&self.text, line, column)
    }
    /// Move the caret; `select` extends the selection.
    pub(crate) fn move_caret(&mut self, to: usize, select: bool) {
        let to = to.min(self.len_chars());
        if select {
            self.anchor.get_or_insert(self.caret);
        } else {
            self.anchor = None;
        }
        self.caret = to;
    }

    /// Select everything.
    pub(crate) fn select_all(&mut self) {
        self.anchor = Some(0);
        self.caret = self.len_chars();
    }

    /// Character index of the byte offset, rounding down.
    pub(crate) fn char_of_byte(&self, byte: usize) -> usize {
        let byte = byte.min(self.text.len());
        self.text[..byte].chars().count()
    }

    /// Byte offset of the character index.
    pub(crate) fn byte_of(&self, index: usize) -> usize {
        self.text.char_indices().nth(index).map_or(self.text.len(), |(offset, _)| offset)
    }

    /// Delete the selection if there is one; report whether anything was deleted.
    fn delete_selection(&mut self) -> bool {
        let Some((from, to)) = self.selection() else {
            return false;
        };
        let text = self.chars(from, to);
        self.remove(from, to, text);
        true
    }

    fn remove(&mut self, from: usize, to: usize, removed: String) {
        self.splice(from, to, "");
        self.caret = from;
        self.anchor = None;
        self.undo.push(Edit::Remove { at: from, text: removed });
        self.redo.clear();
    }

    /// Replace characters `from..to` with `text`.
    fn splice(&mut self, from: usize, to: usize, text: &str) {
        let start = self.byte_of(from);
        let end = self.byte_of(to);
        if start > end {
            return;
        }
        self.text.replace_range(start..end, text);
    }

    fn chars(&self, from: usize, to: usize) -> String {
        self.text.chars().skip(from).take(to.saturating_sub(from)).collect()
    }

    fn len_chars(&self) -> usize {
        self.text.chars().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Doc {
        Doc::new(text.to_owned())
    }

    #[test]
    fn typing_inserts_at_the_caret() {
        let mut doc = doc("");
        doc.insert("ab");
        doc.insert("c");
        assert_eq!(doc.text(), "abc");
        assert_eq!(doc.caret(), 3);
    }

    #[test]
    fn typing_inserts_chinese_without_breaking_the_caret() {
        let mut doc = doc("第行");
        doc.move_caret(1, false);
        doc.insert("中文");
        assert_eq!(doc.text(), "第中文行");
        assert_eq!(doc.caret(), 3, "caret counted in characters");
        assert_eq!(doc.byte_of(doc.caret()), "第中文".len());
    }

    #[test]
    fn backspace_removes_one_character_not_one_byte() {
        let mut doc = doc("中文");
        assert_eq!(doc.caret(), 0);
        doc.move_caret(2, false);
        doc.backspace();
        assert_eq!(doc.text(), "中");
        doc.backspace();
        assert_eq!(doc.text(), "");
        doc.backspace();
        assert_eq!(doc.text(), "", "nothing left to delete");
    }

    #[test]
    fn delete_forward_stops_at_the_end() {
        let mut doc = doc("ab");
        doc.move_caret(1, false);
        doc.delete_forward();
        assert_eq!(doc.text(), "a");
        doc.delete_forward();
        assert_eq!(doc.text(), "a");
    }

    #[test]
    fn a_selection_is_replaced_by_typing() {
        let mut doc = doc("hello world");
        doc.move_caret(0, false);
        doc.move_caret(5, true);
        assert_eq!(doc.selection(), Some((0, 5)));
        assert_eq!(doc.selected_text().as_deref(), Some("hello"));
        doc.insert("bye");
        assert_eq!(doc.text(), "bye world");
        assert_eq!(doc.selection(), None);
    }

    #[test]
    fn undo_and_redo_walk_the_history_both_ways() {
        let mut doc = doc("");
        doc.insert("abc");
        doc.backspace();
        assert_eq!(doc.text(), "ab");
        assert!(doc.undo());
        assert_eq!(doc.text(), "abc", "the deleted character comes back");
        assert!(doc.undo());
        assert_eq!(doc.text(), "");
        assert!(!doc.undo(), "nothing left to undo");
        assert!(doc.redo());
        assert_eq!(doc.text(), "abc");
        assert!(doc.redo());
        assert_eq!(doc.text(), "ab");
        assert!(!doc.redo());
    }

    #[test]
    fn deleting_a_selection_is_one_undo_step() {
        let mut doc = doc("one two");
        doc.move_caret(4, false);
        doc.move_caret(7, true);
        doc.backspace();
        assert_eq!(doc.text(), "one ");
        assert!(doc.undo());
        assert_eq!(doc.text(), "one two");
    }

    #[test]
    fn caret_moves_clamp_to_the_buffer() {
        let mut doc = doc("abc");
        doc.move_caret(99, false);
        assert_eq!(doc.caret(), 3);
        doc.move_caret(0, false);
        doc.move_caret(99, true);
        assert_eq!(doc.selection(), Some((0, 3)));
    }
}
