//! Extra cursors belong to the editable document, not to one configuration's frame session.

use super::{Doc, Range};

impl Doc {
    /// The extra cursors the ordinary key table and a live rename edit at together.
    pub(crate) fn multi(&self) -> &[Range] {
        &self.multi
    }

    /// Replace the extra cursors; the primary one stays the document's own caret/selection.
    pub(crate) fn set_multi(&mut self, ranges: Vec<Range>) {
        self.multi = ranges;
    }

    /// Fold back to the document's own single caret/selection.
    pub(crate) fn clear_multi(&mut self) {
        self.multi.clear();
    }
}
