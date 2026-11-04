//! The editing model: caret, selection, typing, and undo over a [`TextSource`].
//!
//! It is deliberately independent of egui. The viewer draws from this model, and the tests
//! below pin the behaviour a text editor is expected to have (CJK included).
//!
//! Indices are **character** indices, not bytes: that is what a caret is, and it keeps
//! multi-byte text correct by construction. The source decides whether the buffer is a
//! `String` or a rope, so a small file really is just a special case of a large one.

use std::borrow::Cow;

use super::text_source::{Roped, TextSource, Whole, should_use};

/// One reversible edit, enough to undo and redo by replaying the same record both ways.
#[derive(Clone, Debug)]
enum Edit {
    Insert { at: usize, text: String },
    Remove { at: usize, text: String },
}

/// A document with a caret, an optional selection, and an undo history.
#[derive(Default)]
pub(crate) struct Doc {
    /// `None` only before the first load; a document always has a source.
    source: Option<Box<dyn TextSource>>,
    /// Caret position, in characters.
    caret: usize,
    /// The other end of the selection; `None` when nothing is selected.
    anchor: Option<usize>,
    /// The IME composition string, drawn at the caret until it is committed.
    preedit: String,
    /// Set by a commit this frame; the platform's duplicate text event is then ignored.
    ime_commit: bool,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl Doc {
    /// A document held whole in memory.
    pub(crate) fn new(text: String) -> Self {
        Self { source: Some(Box::new(Whole::new(text))), ..Self::default() }
    }

    /// A document read from a file: whole when it is small, roped when it is not.
    pub(crate) fn load(path: &std::path::Path) -> std::io::Result<Self> {
        let size = std::fs::metadata(path)?.len();
        let source: Box<dyn TextSource> = if should_use(size) {
            Box::new(Roped::load(path)?)
        } else {
            Box::new(Whole::load(path)?)
        };
        Ok(Self { source: Some(source), ..Self::default() })
    }

    /// The whole buffer, for saving or comparing. A rope copies here, so call it rarely.
    pub(crate) fn text(&self) -> Cow<'_, str> {
        match &self.source {
            Some(source) => source.text(),
            None => Cow::Borrowed(""),
        }
    }

    pub(crate) fn caret(&self) -> usize {
        self.caret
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
        Some(self.slice(from, to))
    }

    /// The IME composition string, if one is in progress.
    pub(crate) fn preedit(&self) -> &str {
        &self.preedit
    }

    /// Set the composition string; empty text ends the composition.
    pub(crate) fn set_preedit(&mut self, text: String) {
        self.preedit = text;
    }

    /// Whether this frame's text came from the IME rather than from the keyboard.
    ///
    /// The platform delivers one composition twice: `Ime(Commit)` carries the characters,
    /// and the same characters also arrive as a plain text event. Applying both is what
    /// produced "测试测试", so a frame with an IME commit (or an open composition) owns
    /// its text and the plain text event is ignored. This is a fact about *where* the
    /// text came from, not about its content, so no timing window or string comparison
    /// is involved.
    pub(crate) fn ime_owns_text(&self) -> bool {
        self.ime_commit || !self.preedit.is_empty()
    }

    /// Called once per frame, after the input handlers have read it.
    pub(crate) fn end_input_frame(&mut self) {
        self.ime_commit = false;
    }

    /// Commit a composition: insert it and clear the pre-edit.
    pub(crate) fn commit(&mut self, text: &str) {
        self.preedit.clear();
        self.ime_commit = true;
        self.insert(text);
    }

    /// Insert text at the caret, replacing the selection.
    pub(crate) fn insert(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.delete_selection();
        let at = self.caret;
        if let Some(source) = self.source.as_mut() {
            source.insert_at(at, text);
        }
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
        let removed = self.slice(self.caret - 1, self.caret);
        self.remove(self.caret - 1, self.caret, removed);
    }

    /// Delete the selection, or one character after the caret.
    pub(crate) fn delete_forward(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.caret >= self.len_chars() {
            return;
        }
        let removed = self.slice(self.caret, self.caret + 1);
        self.remove(self.caret, self.caret + 1, removed);
    }

    /// Undo the last edit. Returns `false` when there is nothing to undo.
    ///
    /// The stack keeps the *original* edit, not its inverse: undoing an insert means
    /// removing, and redoing it means inserting again, so one record replays both ways.
    pub(crate) fn undo(&mut self) -> bool {
        let Some(edit) = self.undo.pop() else {
            return false;
        };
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

    pub(crate) fn line_count(&self) -> usize {
        self.source.as_ref().map_or(1, |source| source.line_count())
    }

    /// Replace characters `from..to` with `text`, as one undoable edit.
    pub(crate) fn replace_range(&mut self, from: usize, to: usize, text: &str) {
        self.move_caret(from, false);
        self.move_caret(to, true);
        if text.is_empty() {
            self.backspace();
        } else {
            self.insert(text);
        }
        self.move_caret(from + text.chars().count(), false);
    }

    /// Byte ranges of every match in the whole document.
    pub(crate) fn find(&self, needle: &str, case: bool) -> Vec<(usize, usize)> {
        self.find_within(needle, case, usize::MAX)
    }

    /// The same search, bounded to the first `budget` bytes.
    pub(crate) fn find_within(
        &self, needle: &str, case: bool, budget: usize,
    ) -> Vec<(usize, usize)> {
        const LIMIT: usize = 20_000;
        self.source
            .as_ref()
            .map_or_else(Vec::new, |source| source.find(needle, case, LIMIT, budget))
    }

    /// Byte offset of a character index, for mapping a hit onto a row.
    pub(crate) fn byte_of_char(&self, index: usize) -> usize {
        self.source.as_ref().map_or(0, |source| source.byte_of_char(index))
    }

    /// Character index of a byte offset, for moving the caret to a match.
    pub(crate) fn char_of_byte(&self, byte: usize) -> usize {
        self.source.as_ref().map_or(0, |source| source.char_of_byte(byte))
    }

    /// At most `max_chars` characters of a line: what the viewport can show.
    pub(crate) fn line_prefix(&self, index: usize, max_chars: usize) -> String {
        self.source.as_ref().map_or(String::new(), |source| source.line_prefix(index, max_chars))
    }

    /// Line `index` without its break, for drawing.
    pub(crate) fn line_text(&self, index: usize) -> String {
        self.source.as_ref().map_or(String::new(), |source| source.line(index))
    }

    /// Line and column of a character index, both zero based.
    pub(crate) fn line_col(&self, index: usize) -> (usize, usize) {
        self.source.as_ref().map_or((0, 0), |source| source.line_col(index))
    }

    /// Character index of a line start plus `column`, clamped to the line.
    pub(crate) fn index_of(&self, line: usize, column: usize) -> usize {
        self.source.as_ref().map_or(0, |source| source.index_of(line, column))
    }

    /// Characters `from..to`, for copying.
    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        let Some(source) = self.source.as_ref() else {
            return String::new();
        };
        let from = from.min(self.len_chars());
        let to = to.min(self.len_chars());
        if to <= from {
            return String::new();
        }
        // A rope slice is a copy; a string slice is a borrow, so this stays cheap by using
        // the line cache when both ends land on one line.
        source.text()[source.byte_of_char(from)..source.byte_of_char(to)].to_owned()
    }

    fn len_chars(&self) -> usize {
        self.source.as_ref().map_or(0, |source| source.char_count())
    }

    /// Delete the selection if there is one; report whether anything was deleted.
    fn delete_selection(&mut self) -> bool {
        let Some((from, to)) = self.selection() else {
            return false;
        };
        let removed = self.slice(from, to);
        self.remove(from, to, removed);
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
        let Some(source) = self.source.as_mut() else {
            return;
        };
        if from > to {
            return;
        }
        source.remove_range(from, to);
        if !text.is_empty() {
            source.insert_at(from, text);
        }
    }
}

#[cfg(test)]
#[path = "doc_tests.rs"]
mod tests;
