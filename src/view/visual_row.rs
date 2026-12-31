//! The one answer to "which cells of a row does this visual line show?"
//!
//! The painter, the click and the in-row marks all work in character columns of a document
//! row, but wrap boundaries and a painted-width cap decide which of those columns a visual
//! line actually holds. Deriving that separately in each consumer let the preedit underline
//! use a different window from the text above it. [`VisualLayout`] now computes it once.
//!
//! This first layer owns the logical facts: the visual line, its document row and wrapped
//! chunk, and the character and byte cell range inside the fetched row text. Pixel positions
//! stay with the canvas, which adds scrolling and shaped glyph widths.

use std::ops::Range;

use crate::geometry::coords::{Column, Row, Visual};

use super::mapping::Mapping;
use super::wrap::Metrics;
use super::wrap_map::WrapMap;
use crate::doc_model::doc::Doc;

/// The cells of the fetched row text that one visual line shows.
///
/// Columns count characters in the fetched text (which may start at a long-row step boundary,
/// never in the middle of a character). Bytes are the safe slice indices for those columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RowCells {
    pub(crate) first: Column,
    pub(crate) end: Column,
    pub(crate) bytes: Range<usize>,
    /// `end` is the whole fetched row rather than a closed boundary in the chunk table.
    pub(crate) tail: bool,
}

impl RowCells {
    /// The cells for `chunk` in `row_text`.
    ///
    /// `usable` is the wrapping width; `None` is an unwrapped row, where the only limit is the
    /// painted-width `cap`. Wrapped rows keep the historical behaviour for an out-of-range
    /// chunk: they fall back to the whole row rather than hiding text from the painter.
    pub(crate) fn at(
        row_text: &str, chunk: usize, usable: Option<f32>, metrics: Metrics, cap: usize,
    ) -> Self {
        let columns = row_text.chars().count();
        let (first, end, tail) = match usable {
            None => {
                let end = columns.min(cap);
                (0, end, end == columns || end == cap)
            }
            Some(width) => {
                let starts = super::wrap::chunk_starts(row_text, width, metrics);
                let next = starts.get(chunk + 1).copied();
                (starts.get(chunk).copied().unwrap_or(0), next.unwrap_or(columns), next.is_none())
            }
        };
        let from = crate::text::columns::byte_of(row_text, first);
        let to = crate::text::columns::byte_of(row_text, end);
        Self { first: Column::of(first), end: Column::of(end), bytes: from..to, tail }
    }

    /// The slice of `row_text` these cells describe.
    pub(crate) fn slice<'a>(&self, row_text: &'a str) -> &'a str {
        &row_text[self.bytes.clone()]
    }
}

/// Everything that changes which cells a visual line shows.
///
/// A cached layout may be reused only while this key is equal. Document edits move
/// [`Doc::revision`]; a resize changes `usable`; a font change changes the two advance widths
/// or their size; and a different painted-width cap changes the unwrapped window. Fold changes
/// do not alter a row's cells: they change which visual line resolves to that row, through the
/// [`Mapping`] passed to [`VisualLayout::at`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LayoutKey {
    pub(crate) revision: u64,
    pub(crate) usable: Option<u32>,
    pub(crate) narrow: u32,
    pub(crate) wide: u32,
    pub(crate) cap: usize,
}

/// A layout for one document, wrapping width, metric and painted-width cap.
#[derive(Clone, Copy)]
pub(crate) struct VisualLayout {
    key: LayoutKey,
    metrics: Metrics,
}

/// One visible line: the mapping's answer plus the cells and text it shows.
#[derive(Clone, Debug)]
pub(crate) struct VisualRow<'a> {
    pub(crate) visual: Visual,
    pub(crate) row: Row,
    pub(crate) chunk: usize,
    pub(crate) cells: RowCells,
    pub(crate) text: &'a str,
}

/// Where the mapping puts a visual line, before its cells depend on any row text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VisualPlace {
    pub(crate) visual: Visual,
    pub(crate) row: Row,
    pub(crate) chunk: usize,
}

impl VisualLayout {
    /// Build the layout identity from the inputs that can change its answer.
    pub(crate) fn new(doc: &Doc, wrap: Option<&WrapMap>, metrics: Metrics, cap: usize) -> Self {
        let key = LayoutKey {
            revision: doc.revision(),
            usable: wrap.map(|map| map.usable().to_bits()),
            narrow: metrics.narrow.to_bits(),
            wide: metrics.wide.to_bits(),
            cap,
        };
        Self { key, metrics }
    }

    /// The invalidation key. Equal keys promise equal [`RowCells`] for the same row text.
    #[cfg(test)]
    pub(crate) fn key(&self) -> LayoutKey {
        self.key
    }

    /// The cells one wrapped chunk (or an unwrapped visual's row) shows.
    pub(crate) fn cells(&self, row_text: &str, chunk: usize) -> RowCells {
        RowCells::at(
            row_text,
            chunk,
            self.key.usable.map(f32::from_bits),
            self.metrics,
            self.key.cap,
        )
    }

    /// The chunk holding `column` of `row_text`, and the cells that chunk shows.
    pub(crate) fn chunk_at(&self, row_text: &str, column: usize) -> (usize, RowCells) {
        let Some(usable) = self.key.usable.map(f32::from_bits) else {
            return (0, self.cells(row_text, 0));
        };
        let starts = super::wrap::chunk_starts(row_text, usable, self.metrics);
        let chunk = super::wrap::chunk_at(&starts, column);
        (chunk, self.cells(row_text, chunk))
    }

    /// Resolve a visual line through `mapping` and describe the cells it shows.
    #[cfg(test)]
    pub(crate) fn at<'a>(
        &self, mapping: Mapping<'_>, visual: Visual, row_text: &'a str,
    ) -> VisualRow<'a> {
        self.at_place(self.place(mapping, visual), row_text)
    }

    /// The visual line's place in the document: its row and wrapped chunk.
    pub(crate) fn place(&self, mapping: Mapping<'_>, visual: Visual) -> VisualPlace {
        let (row, chunk) = mapping.resolve(visual);
        VisualPlace { visual, row, chunk }
    }

    /// Every place the mapping gives the visible lines `first..last`, in order.
    pub(crate) fn places(
        &self, mapping: Mapping<'_>, first: Visual, last: Visual,
    ) -> impl Iterator<Item = VisualPlace> {
        (first.get()..last.get()).map(move |index| self.place(mapping, Visual::of(index)))
    }

    /// The visual line a document position lands on through the same mapping as [`Self::places`].
    pub(crate) fn visual_of_doc(
        &self, mapping: Mapping<'_>, doc: &Doc, row: Row, column: Column,
    ) -> Visual {
        mapping.visual_of_doc(doc, row, column)
    }

    /// Describe the cells a resolved place shows; no second mapping lookup.
    pub(crate) fn at_place<'a>(&self, place: VisualPlace, row_text: &'a str) -> VisualRow<'a> {
        let VisualPlace { visual, row, chunk } = place;
        let cells = self.cells(row_text, chunk);
        let text = cells.slice(row_text);
        VisualRow { visual, row, chunk, cells, text }
    }
}

#[cfg(test)]
#[path = "visual_row_tests.rs"]
mod tests;
