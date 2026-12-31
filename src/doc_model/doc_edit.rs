//! Text-changing operations on [`Doc`], and the revision every layout cache watches.

use super::doc_tool::TextEdit;
use super::{Body, Doc};

impl Doc {
    /// Seeds text in tests; production edits go through the document tool.
    #[cfg(test)]
    pub(crate) fn insert(&mut self, text: &str) {
        if let Body::Rope(editor) = &mut self.body {
            editor.insert(text);
        }
        self.touch();
    }

    /// Replace several byte ranges as one undo step, through the document tool.
    pub(crate) fn apply_lsp_edits(&mut self, edits: &[(usize, usize, String)]) -> bool {
        if !matches!(&self.body, Body::Rope(_)) {
            return false;
        }
        let len = self.len();
        let mut clean: Vec<TextEdit> = edits
            .iter()
            .filter_map(|(from, to, text)| {
                let start = (*from).min(len);
                let end = (*to).min(len).max(start);
                (start != end || !text.is_empty()).then(|| TextEdit::new(start, end, text.clone()))
            })
            .collect();
        if clean.is_empty() {
            return false;
        }
        clean.sort_by(|a, b| a.from.cmp(&b.from).then(a.to.cmp(&b.to)));
        if clean.windows(2).any(|pair| pair[0].to > pair[1].from) {
            return false;
        }
        let before = self.version();
        matches!(self.commit(before, &clean), Ok(after) if after != before)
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
