//! Text-changing operations on [`Doc`], and the revision every layout cache watches.

use super::{Body, Doc};

impl Doc {
    pub(crate) fn insert(&mut self, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.insert(text);
        }
        self.touch();
    }

    /// Insert text as a command of its own: a paste or menu action is never part of a typing run.
    pub(crate) fn insert_alone(&mut self, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.insert_alone(text);
        }
        self.touch();
    }

    /// Replace several byte ranges as one undo step, through the multi-cursor edit walk.
    pub(crate) fn apply_lsp_edits(&mut self, edits: &[(usize, usize, String)]) -> bool {
        if !matches!(&self.body, Body::Rope(_)) {
            return false;
        }
        let changed = crate::configure::plain::keys::multi::replace_many(self, edits);
        if changed {
            self.touch();
        }
        changed
    }

    pub(crate) fn backspace(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.backspace();
        }
        self.touch();
    }

    pub(crate) fn delete_forward(&mut self) {
        if let Body::Rope(editor) = &mut self.body {
            editor.delete_forward();
        }
        self.touch();
    }

    pub(crate) fn undo(&mut self) -> bool {
        match &mut self.body {
            Body::Rope(editor) => {
                let changed = editor.undo();
                if changed {
                    self.touch();
                }
                changed
            }
            Body::Mapped(_) => false,
        }
    }

    pub(crate) fn redo(&mut self) -> bool {
        match &mut self.body {
            Body::Rope(editor) => {
                let changed = editor.redo();
                if changed {
                    self.touch();
                }
                changed
            }
            Body::Mapped(_) => false,
        }
    }
}
