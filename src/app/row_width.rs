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

use super::doc::Doc;
use super::wrap::Metrics;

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
    /// Characters walked so far.
    chars: usize,
    /// Bytes walked so far, which is what "the whole row" is compared against.
    bytes: usize,
    /// Bytes in the whole row.
    total_bytes: usize,
}

impl RowWidth {
    /// A table for `row`, knowing only how long the row is in bytes.
    pub(crate) fn new(row: usize, total_bytes: usize, metrics: Metrics) -> Self {
        Self { row, metrics, steps: vec![0.0], chars: 0, bytes: 0, total_bytes }
    }

    /// Whether this table still describes this row at this size.
    pub(crate) fn matches(&self, row: usize, total_bytes: usize, metrics: Metrics) -> bool {
        self.row == row && self.total_bytes == total_bytes && self.metrics.same_as(&metrics)
    }

    /// Whether the whole row has been walked.
    pub(crate) fn is_complete(&self) -> bool {
        self.bytes >= self.total_bytes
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
            return measured;
        }
        let left = self.total_bytes.saturating_sub(self.bytes);
        let per_byte = if self.bytes == 0 {
            self.metrics.narrow
        } else {
            (measured / self.bytes as f32).max(0.01)
        };
        measured + left as f32 * per_byte * 1.05
    }

    /// The step boundary at or before `px`: the character to start drawing from, and its x.
    pub(crate) fn start_for(&self, px: f32) -> (usize, f32) {
        if px <= 0.0 {
            return (0, 0.0);
        }
        let measured = self.steps.last().copied().unwrap_or(0.0);
        if px < measured && self.steps.len() >= 2 {
            // The last boundary at or before `px`.
            let index = self.steps.partition_point(|width| *width <= px).saturating_sub(1);
            return (index * STEP, self.steps[index]);
        }
        // Past what has been walked, or nothing walked yet: estimate how many characters the
        // remainder is from the rate the walked part set. The caller draws from there, and the
        // walk catches up on the next frames.
        let per_char =
            if self.chars == 0 { self.metrics.narrow } else { measured / self.chars as f32 };
        let extra = ((px - measured) / per_char.max(0.01)) as usize;
        let steps = (extra / STEP) * STEP;
        (self.chars + steps, measured + steps as f32 * per_char)
    }

    /// Walk as much of the row as `budget` allows. Returns whether anything was walked.
    pub(crate) fn extend(&mut self, doc: &Doc, budget: std::time::Duration) -> bool {
        let started = std::time::Instant::now();
        let mut walked = false;
        while !self.is_complete() && started.elapsed() < budget {
            let text = doc.line_window(self.row, self.chars, STEP);
            if text.is_empty() {
                // The row ends here: remember its true size so the table stops asking.
                self.total_bytes = self.bytes;
                break;
            }
            let width: f32 = text.chars().map(|character| self.metrics.advance(character)).sum();
            let total = self.steps.last().copied().unwrap_or(0.0) + width;
            let taken = text.chars().count();
            self.steps.push(total);
            self.chars += taken;
            self.bytes += text.len();
            walked = true;
            if taken < STEP {
                // A short window is the last one, whatever the byte length said.
                self.total_bytes = self.bytes;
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
    slot: &mut Option<RowWidth>, doc: &Doc, first: usize, last: usize, metrics: Metrics,
    x_offset: f32,
) -> Option<(usize, usize, f32)> {
    let (row, bytes) = super::viewer_xscroll::longest_row(doc, first, last)?;
    if !slot.as_ref().is_some_and(|table| table.matches(row, bytes, metrics)) {
        *slot = Some(RowWidth::new(row, bytes, metrics));
    }
    let table = slot.as_mut()?;
    table.extend(doc, BUDGET);
    let (start, px) = table.start_for(x_offset);
    Some((row, start, px))
}

#[cfg(test)]
#[path = "row_width_tests.rs"]
mod tests;
