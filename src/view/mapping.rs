//! Where a visual line meets a document row.
//!
//! The screen shows visual lines; the document has rows. Soft wrap splits one row into several
//! visual lines and folding removes them, so both are the same kind of mapping. Keeping the
//! composition in one place is what stops the painter, the click, and the caret from disagreeing
//! about which row a y coordinate means — the class of bug where the caret lands a line above the
//! one clicked.
//!
//! Wrap and folding compose: a wrapped view can fold too. The wrap index counts chunks per row,
//! the folds remove rows, so the mapping subtracts the chunks of the hidden rows from the wrap
//! positions. Doing that arithmetic in one place is what keeps the painter and the click
//! agreeing when both are on — the same lesson as above, one layer deeper.

use super::wrap_map::WrapMap;
use crate::doc_model::doc::Doc;
use crate::folds::Folds;
use crate::geometry::coords::{Column, Row, Visual};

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
    pub(crate) fn total(&self, rows: Row) -> usize {
        let rows = rows.get();
        match self.wrap {
            // A half-walked index still has to describe the whole file: the scroll range and
            // the scroll bar grow from the top otherwise, and a jump past the walked part gets
            // clamped to where the walk happened to stop.
            Some(map) => map.total_estimate().saturating_sub(self.hidden_chunks_before(map, rows)),
            None => rows - self.folds.map_or(0, Folds::hidden_total),
        }
    }

    /// The row a visual line shows, and which wrapped chunk of that row.
    pub(crate) fn resolve(&self, visual: Visual) -> (Row, usize) {
        let visual = visual.get();
        match self.wrap {
            Some(map) => {
                // The first row whose visible chunks run past `visual`. Bisection over rows keeps
                // this O(log rows) even when the wrap index holds millions of chunks.
                let mut low = 0;
                let mut high = map.rows() + 1;
                while low < high {
                    let middle = (low + high) / 2;
                    if self.visible_chunks_before(map, middle) <= visual {
                        low = middle + 1;
                    } else {
                        high = middle;
                    }
                }
                let row = low.saturating_sub(1).min(map.rows().saturating_sub(1));
                let first = self.visible_chunks_before(map, row);
                (Row::of(row), visual.saturating_sub(first))
            }
            None => (Row::of(self.folds.map_or(visual, |folds| folds.row_at(visual))), 0),
        }
    }

    /// The row a visual line shows.
    pub(crate) fn row(&self, visual: Visual) -> Row {
        self.resolve(visual).0
    }

    /// The visual line a caret position lands on, reading only as much of the row as wrap needs.
    ///
    /// A file can be one 500 MB line, so this reads the row up to the caret (plus a margin) and
    /// never copies the whole thing; a folded view has no use for the text at all.
    pub(crate) fn visual_of_doc(&self, doc: &Doc, row: Row, column: Column) -> Visual {
        let (row, column) = (row.get(), column.get());
        match self.wrap {
            Some(map) => {
                let text = doc.line_prefix(row, column.saturating_add(64));
                let chunk = map.visual_of(row, column, &text).saturating_sub(map.first_visual(row));
                Visual::of(self.visible_chunks_before(map, row) + chunk)
            }
            None => Visual::of(self.folds.map_or(row, |folds| folds.visible(row))),
        }
    }

    /// How many of `row`'s wrapped chunks are still on screen when the folds above it are closed.
    fn visible_chunks_before(&self, map: &WrapMap, row: usize) -> usize {
        map.first_visual_estimate(row).saturating_sub(self.hidden_chunks_before(map, row))
    }

    /// How many wrapped chunks the folds hide above `row`.
    ///
    /// A fold hides rows `start + 1 .. end`, so the chunks it takes away are exactly the ones
    /// between the first chunk of the first hidden row and the first chunk of the row after the
    /// block — clipped at `row` so this can be asked about any position.
    fn hidden_chunks_before(&self, map: &WrapMap, row: usize) -> usize {
        let Some(folds) = self.folds else {
            return 0;
        };
        // Only a fold that starts above `row` can hide anything there, and the ranges are kept
        // sorted, so the scan stops at the first fold at or below the query instead of walking
        // every fold: `resolve` calls this once per bisection probe.
        let ranges = folds.ranges();
        let above = ranges.partition_point(|fold| fold.start < row);
        let mut hidden = 0;
        for fold in &ranges[..above] {
            let first_hidden = fold.start + 1;
            let last = fold.end.min(row);
            if last <= first_hidden {
                continue;
            }
            let from = map.first_visual_estimate(first_hidden);
            let to = map.first_visual_estimate(last);
            hidden += to.saturating_sub(from);
        }
        hidden
    }
}

#[cfg(test)]
#[path = "mapping_tests.rs"]
mod tests;
