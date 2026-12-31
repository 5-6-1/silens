//! The width of one very long row, measured in steps.
//!
//! A row can be longer than any screen many times over: `big_code_one_line.rs` is 524 MB on a
//! single row. Three things need its geometry — how far the horizontal bar may travel, which
//! character is at the left edge after scrolling, and which column a click lands in — and none of
//! them may copy the row first.
//!
//! So the row is walked **once**, in steps of [`STEP`] characters, and the width of every step
//! boundary is kept. That is the same idea as `WrapMap`: an index built a budget at a time, so the
//! frame never blocks. The difference is what is stored — wrap counts visual lines per row, this
//! keeps a running width inside one row.
//!
//! Everything is exact at a step boundary, which is all the painter needs: it draws from the
//! boundary at or before the left edge, so scrolling by a pixel moves the text by a pixel. The
//! unmeasured tail of a row is estimated from the rate the measured part set, and the estimate
//! is replaced by measurements as the reader scrolls towards it.
//!
//! The table walks from an **anchor**, not from the start of the row, and the anchor moves when the
//! reader jumps somewhere the table has not walked: dragging the bar of a 500 MB row lands millions
//! of characters in, and walking there from column zero would take minutes. The rope converts a
//! column to a byte offset in logarithmic time, so the anchor is re-placed at the column the jump
//! asked for and the window is measured from there.

use super::wrap::Metrics;
use crate::doc_model::doc::Doc;

/// Characters per step. Small enough that the text drawn left of the viewport stays cheap
/// (512 wide characters is under two screens), large enough that a 500 MB row needs only a
/// million entries.
pub(crate) const STEP: usize = 512;

/// Wall time a frame may spend walking the row.
pub(crate) const BUDGET: std::time::Duration = std::time::Duration::from_millis(3);

/// Width of the first `k * STEP` characters of one row, for every `k` walked so far.
pub(crate) struct RowWidth {
    row: usize,
    metrics: Metrics,
    /// `steps[k]` is the width of the first `k * STEP` characters; `steps[0]` is zero.
    steps: Vec<f32>,
    /// `step_bytes[k]` is the byte offset of that same boundary, so the painter can take the
    /// window without walking the row from its start.
    step_bytes: Vec<usize>,
    /// Characters walked so far.
    chars: usize,
    /// Bytes walked so far, which is what "the whole row" is compared against.
    bytes: usize,
    /// Bytes in the whole row.
    total_bytes: usize,
    /// The column and byte offset of `steps[0]`, and its x position on the page.
    anchor_char: usize,
    anchor_byte: usize,
    anchor_x: f32,
}

impl RowWidth {
    /// A table for `row`, knowing only how long the row is in bytes.
    pub(crate) fn new(row: usize, total_bytes: usize, metrics: Metrics) -> Self {
        Self {
            row,
            metrics,
            steps: vec![0.0],
            step_bytes: vec![0],
            chars: 0,
            bytes: 0,
            total_bytes,
            anchor_char: 0,
            anchor_byte: 0,
            anchor_x: 0.0,
        }
    }

    /// Whether this table still describes this row at this size.
    pub(crate) fn matches(&self, row: usize, total_bytes: usize, metrics: Metrics) -> bool {
        self.row == row && self.total_bytes == total_bytes && self.metrics.same_as(&metrics)
    }

    /// Whether the whole row has been walked.
    pub(crate) fn is_complete(&self) -> bool {
        self.anchor_byte.saturating_add(self.bytes) >= self.total_bytes
    }

    /// Width of the whole row: exact once walked, estimated from the walked rate before that.
    ///
    /// The estimate is used for the scroll bar's travel, so it must never be *smaller* than the
    /// truth or the end of the line would stay out of reach. One byte of UTF-8 is at least one
    /// narrow advance and a wide character advances twice as much, so the walked rate is a lower
    /// bound for the tail too; the small slack covers mixed text.
    pub(crate) fn width(&self) -> f32 {
        let measured = self.steps.last().copied().unwrap_or(0.0);
        if self.is_complete() {
            return self.anchor_x + measured;
        }
        let left = self.total_bytes.saturating_sub(self.anchor_byte.saturating_add(self.bytes));
        let per_byte = if self.bytes == 0 {
            self.metrics.narrow
        } else {
            (measured / self.bytes as f32).max(0.01)
        };
        self.anchor_x + measured + left as f32 * per_byte * 1.05
    }

    /// The step boundary at or before `px`: `(character, byte, x)` to start drawing from.
    pub(crate) fn start_for(&self, px: f32) -> (usize, usize, f32) {
        let rel = px - self.anchor_x;
        if rel <= 0.0 {
            return (self.anchor_char, self.anchor_byte, self.anchor_x);
        }
        let measured = self.steps.last().copied().unwrap_or(0.0);
        if rel < measured && self.steps.len() >= 2 {
            // The last boundary at or before `px`.
            let index = self.steps.partition_point(|width| *width <= rel).saturating_sub(1);
            return (
                self.anchor_char + index * STEP,
                self.step_bytes[index],
                self.anchor_x + self.steps[index],
            );
        }
        // Past what has been walked: draw from the walked end, at the left edge, and let the walk
        // catch up. Guessing further would paint text this table cannot place, which reads as a
        // blank page over text the file has.
        (
            self.anchor_char + self.chars,
            self.anchor_byte + self.bytes,
            px.max(self.anchor_x + measured),
        )
    }

    /// Move the anchor to the column `px` points at, if the table does not cover it.
    ///
    /// The column is estimated from the width per character the walked part set; the byte offset
    /// for that column comes from the rope, which is why this is cheap. Returns whether the window
    /// moved, so the caller knows the measurements are not about the old place any more.
    pub(crate) fn seek(&mut self, doc: &Doc, px: f32, caret: Option<usize>) -> bool {
        // A caret that moved outside the walked window moves the window: the jump is what the
        // reader did, and walking there from the old place would take minutes. Inside it, the
        // window already describes the caret, so leave it to `reveal`.
        if let Some(column) = caret {
            if column >= self.anchor_char && column <= self.anchor_char + self.chars {
                return false;
            }
            return self.anchor_at(doc, column, px);
        }
        let measured = self.steps.last().copied().unwrap_or(0.0);
        let rel = px - self.anchor_x;
        // Inside the window, or just past its end where the walk catches up in a frame or two:
        // nothing to do. A jump of millions of characters is not a scroll, and the walk would
        // take minutes to arrive, so the window follows the bar instead.
        let far = rel - measured > self.metrics.narrow * 4_096.0;
        if rel >= 0.0 && !far {
            return false;
        }
        // A dragged bar only knows pixels; the rate the walked part set turns them into a column
        // that is close enough to walk from.
        let per_char = if self.chars == 0 {
            self.metrics.narrow
        } else {
            (measured / self.chars as f32).max(0.01)
        };
        let ahead = (rel / per_char).round();
        let column = if ahead >= 0.0 {
            self.anchor_char.saturating_add(ahead as usize)
        } else {
            self.anchor_char.saturating_sub((-ahead) as usize)
        };
        self.anchor_at(doc, column, px)
    }

    /// Put the window's first character at `column`, drawn at `px`.
    fn anchor_at(&mut self, doc: &Doc, column: usize, px: f32) -> bool {
        self.anchor_char = column;
        self.anchor_byte = doc.index_of(self.row, column).min(self.total_bytes);
        self.anchor_x = px.max(0.0);
        self.steps.clear();
        self.steps.push(0.0);
        self.step_bytes.clear();
        self.step_bytes.push(0);
        self.chars = 0;
        self.bytes = 0;
        true
    }

    /// Walk as much of the row as `budget` allows. Returns whether anything was walked.
    pub(crate) fn extend(&mut self, doc: &Doc, budget: std::time::Duration) -> bool {
        let started = std::time::Instant::now();
        let mut walked = false;
        while !self.is_complete() && started.elapsed() < budget {
            // Walked by bytes, not by skipping characters: skipping N characters one at a time is
            // a fresh trip over the rope's chunks on every call.
            let from = self.anchor_byte + self.bytes;
            let (text, bytes) = doc.row_chunk(self.row, from, STEP);
            if text.is_empty() {
                // The row ends here: remember its true size so the table stops asking.
                self.total_bytes = from;
                break;
            }
            let width: f32 = text.chars().map(|character| self.metrics.advance(character)).sum();
            let total = self.steps.last().copied().unwrap_or(0.0) + width;
            let taken = text.chars().count();
            self.steps.push(total);
            self.chars += taken;
            self.bytes += bytes;
            self.step_bytes.push(self.bytes);
            walked = true;
            if taken < STEP {
                // A short window is the last one, whatever the byte length said.
                self.total_bytes = self.anchor_byte + self.bytes;
                break;
            }
        }
        walked
    }
}

impl std::fmt::Debug for RowWidth {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RowWidth")
            .field("row", &self.row)
            .field("chars", &self.chars)
            .field("bytes", &self.bytes)
            .field("total_bytes", &self.total_bytes)
            .field("steps", &self.steps.len())
            .finish()
    }
}

/// The drawing window the frame needs for its longest visible row, if it has one.
///
/// The table belongs to the tab, so the walk continues across frames; the frame only asks where
/// to start drawing. `None` means every visible row is short enough to draw from its start.
pub(crate) fn window_for(
    slot: &mut Option<RowWidth>, doc: &Doc, first: crate::geometry::coords::Row,
    last: crate::geometry::coords::Row, metrics: Metrics, x_offset: f32, caret: Option<usize>,
) -> Option<(usize, usize, usize, f32)> {
    let (row, bytes) = super::viewer_xscroll::longest_row(doc, first, last)?;
    if !slot.as_ref().is_some_and(|table| table.matches(row, bytes, metrics)) {
        *slot = Some(RowWidth::new(row, bytes, metrics));
    }
    let table = slot.as_mut()?;
    table.seek(doc, x_offset, caret);
    table.extend(doc, BUDGET);
    let (start, bytes, px) = table.start_for(x_offset);
    Some((row, start, bytes, px))
}

/// The long row of this page, if there is one and the rows are not wrapped: a wrapped row is
/// drawn from its start, so it needs no boundary. Where it is drawn from is decided here, so
/// scrolling, clicking and the caret all agree on the column.
pub(crate) fn long_row(
    settings: &mut super::viewer_settings::ViewSettings<'_>, doc: &Doc,
    first: crate::geometry::coords::Visual, last: crate::geometry::coords::Visual,
    metrics: Metrics, x_offset: f32, caret: Option<(usize, usize)>,
) -> Option<(usize, usize, usize, f32)> {
    if settings.wrap_enabled {
        return None;
    }
    // The page is described in visual lines, the table in rows: convert once, here.
    let (first_row, last_row) = {
        let map = settings.mapping();
        (map.row(first), map.row(last))
    };
    let (row, _) = super::viewer_xscroll::longest_row(doc, first_row, last_row)?;
    // A caret on a different row was not placed by this table, so its column would move the
    // window to a place the reader never asked for.
    let caret = caret.filter(|(line, _)| *line == row).map(|(_, column)| column);
    window_for(
        settings.row_width.as_deref_mut()?,
        doc,
        first_row,
        last_row,
        metrics,
        x_offset,
        caret,
    )
}

#[cfg(test)]
#[path = "row_width_tests.rs"]
mod tests;
