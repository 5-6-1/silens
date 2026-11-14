//! Where a visual line meets a document row.
//!
//! The screen shows visual lines; the document has rows. Soft wrap splits one row into several
//! visual lines and folding removes them, so both are the same kind of mapping. Keeping the
//! composition in one place is what stops the painter, the click, and the caret from disagreeing
//! about which row a y coordinate means — the class of bug where the caret lands a line above the
//! one clicked.
//!
//! Wrap and folding are exclusive for now: a folded view is not wrapped. That is a limit of this
//! version, not of the idea, and it is enforced here rather than in five call sites.

use super::folds::Folds;
use super::wrap_map::WrapMap;

/// The row/visual-line mapping for one frame.
#[derive(Clone, Copy)]
pub(crate) struct Mapping<'a> {
    wrap: Option<&'a WrapMap>,
    folds: Option<&'a Folds>,
}

impl<'a> Mapping<'a> {
    /// One visual line per row.
    #[cfg(test)]
    pub(crate) const fn plain() -> Self {
        Self { wrap: None, folds: None }
    }

    /// The mapping this frame paints: wrap when it is on, folds when they change the view.
    pub(crate) fn new(wrap: Option<&'a WrapMap>, folds: Option<&'a Folds>) -> Self {
        Self { wrap, folds: folds.filter(|folds| !folds.is_empty()) }
    }

    /// The wrap index, when the view is wrapped.
    pub(crate) fn wrap(&self) -> Option<&'a WrapMap> {
        self.wrap
    }

    /// How many visual lines a document of `rows` rows occupies.
    pub(crate) fn total(&self, rows: usize) -> usize {
        match self.wrap {
            Some(map) => map.total(),
            None => rows - self.folds.map_or(0, Folds::hidden_total),
        }
    }

    /// The row a visual line shows, and which wrapped chunk of that row.
    pub(crate) fn resolve(&self, visual: usize) -> (usize, usize) {
        match self.wrap {
            Some(map) => map.resolve(visual),
            None => (self.folds.map_or(visual, |folds| folds.row_at(visual)), 0),
        }
    }

    /// The row a visual line shows.
    pub(crate) fn row(&self, visual: usize) -> usize {
        self.resolve(visual).0
    }

    /// The visual line a caret position lands on, reading only as much of the row as wrap needs.
    ///
    /// A file can be one 500 MB line, so this reads the row up to the caret (plus a margin) and
    /// never copies the whole thing; a folded view has no use for the text at all.
    pub(crate) fn visual_of_doc(&self, doc: &super::doc::Doc, row: usize, column: usize) -> usize {
        match self.wrap {
            Some(map) => {
                let text = doc.line_prefix(row, column.saturating_add(64));
                map.visual_of(row, column, &text)
            }
            None => self.folds.map_or(row, |folds| folds.visible(row)),
        }
    }
}
