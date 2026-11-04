//! IME composition, as a range of the document.
//!
//! A composition is text the IME owns: it lives in the buffer and every event *replaces*
//! that range. That is what makes a repeated event harmless — there is nowhere for a
//! second copy to go — and why the composing text is drawn at its real position instead
//! of at an estimate beside the caret.

use super::doc::{Doc, Edit};

impl Doc {
    /// The range the IME is composing in, if any.
    pub(crate) fn composition(&self) -> Option<(usize, usize)> {
        self.composition
    }

    /// Show `text` as the composition: it replaces the previous composition text.
    ///
    /// This is the whole reason a composition is a range: a repeated or refined pre-edit
    /// replaces what is there, so no event can double the text.
    pub(crate) fn ime_preedit(&mut self, text: &str) {
        let at = match self.composition {
            Some((from, to)) => {
                self.replace_plain(from, to, text);
                from
            }
            None => {
                let at = self.caret;
                self.replace_plain(at, at, text);
                at
            }
        };
        let end = at + text.chars().count();
        self.composition = if text.is_empty() { None } else { Some((at, end)) };
        self.caret = end;
        self.anchor = None;
    }

    /// End the composition with `text`: the range is replaced and the IME lets go of it.
    pub(crate) fn ime_commit(&mut self, text: &str) {
        self.ime_preedit(text);
        if let Some((from, to)) = self.composition.take() {
            let committed = self.slice(from, to);
            self.undo.push(Edit::Insert { at: from, text: committed });
            self.redo.clear();
        }
        self.ime_commit = true;
    }

    /// Abandon the composition: the text the IME put there is removed.
    pub(crate) fn ime_cancel(&mut self) {
        if let Some((from, to)) = self.composition.take() {
            self.replace_plain(from, to, "");
            self.caret = from;
        }
    }

    /// Replace a range without touching the undo history (composition is transient).
    fn replace_plain(&mut self, from: usize, to: usize, text: &str) {
        let Some(source) = self.source.as_mut() else {
            return;
        };
        let total = source.char_count();
        let from = from.min(total);
        let to = to.min(total).max(from);
        if from < to {
            source.remove_range(from, to);
        }
        if !text.is_empty() {
            source.insert_at(from, text);
        }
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
        self.ime_commit || self.composition.is_some()
    }

    /// Called once per frame, after the input handlers have read it.
    pub(crate) fn end_input_frame(&mut self) {
        self.ime_commit = false;
    }
}
