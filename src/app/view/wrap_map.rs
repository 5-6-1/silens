//! The wrap index: which visual line belongs to which part of which row.
//!
//! With wrap off, visual line `i` is row `i`. With it on, a row can occupy several visual lines,
//! so everything that used to index rows — the scroll range, the visible range, the caret, a
//! click — has to index visual lines instead. That mapping lives here, in one place, so the
//! painter and the hit-test cannot disagree about where a character is on screen.
//!
//! The index is built **incrementally**: a 500 MB file has four million rows and measuring them
//! takes seconds (4.0 s for 1.7 million rows on the development machine), so the work is spread
//! over frames and the view paints unwrapped until the index covers the document. Editing does
//! not throw the index away either — only the row that changed is re-measured, and only when the
//! row count stayed the same.

use super::doc::Doc;
use super::wrap;

/// Longest row the index reads.
///
/// The painter must fetch exactly the same amount: if it fetched less, the visual lines beyond
/// its cut were painted empty, which is the blank tail a wrapped long row showed.
pub(crate) const LINE_CAP: usize = 20_000;

/// The row whose length first stopped the index, if any.
///
/// A row past `LINE_CAP` cannot be wrapped honestly: the index would cover its first 20 000
/// characters and the page would quietly drop the rest — a minified JSON on one line losing
/// everything after the first screenful. The index therefore stops there, remembers which row
/// did it, and the caller puts that tab back on horizontal scrolling and names the row.
type LongRow = Option<usize>;

/// Time a frame may spend measuring the index.
///
/// A row costs about 2.3 µs, so a fixed row count is the wrong unit: 20 000 rows would be a
/// 46 ms frame, while an 8 ms slice keeps the window at sixty frames a second whatever the
/// file is.
pub(crate) const INDEX_BUDGET: std::time::Duration = std::time::Duration::from_millis(8);

/// Visual lines, grouped by the row they belong to.
pub(crate) struct WrapMap {
    /// `starts[row]` is the index of that row's first visual line; the last entry is the running
    /// total, and `starts.len() - 1` is how many rows have been measured.
    starts: Vec<usize>,
    /// Width available for text, in points.
    usable: f32,
    /// Character widths the chunks were computed for.
    metrics: wrap::Metrics,
    /// Rows in the document this index targets.
    rows: usize,
    /// The row that made the index give up, if any.
    long_row: LongRow,
    /// The width the view offered last frame.
    seen: f32,
    /// How many frames in a row offered this width. A drag changes it every frame, and an index
    /// measured for a width that is still moving is thrown away by the next pixel — so the map
    /// waits for the width to hold still instead of rebuilding per frame.
    steady: u8,
}

impl WrapMap {
    /// An empty index for a document of `rows` rows.
    pub(crate) fn new(usable: f32, metrics: wrap::Metrics, rows: usize) -> Self {
        Self { starts: vec![0], usable, metrics, rows, long_row: None, seen: usable, steady: 2 }
    }

    /// Whether the view's width is still moving, so this index should stay as it is.
    ///
    /// Called once a frame with the width the view offers now. A width that keeps changing is a
    /// window edge under the pointer: the index on screen is the one for the old width, and the
    /// rows are drawn with it until the drag stops. Two frames at the same width (about 33 ms at
    /// sixty frames a second) count as stopped.
    pub(crate) fn settling(&mut self, usable: f32) -> bool {
        let same = (self.seen - usable).abs() < 0.5;
        self.seen = usable;
        self.steady = if same { self.steady.saturating_add(1) } else { 0 };
        self.steady < 2 && (self.usable - usable).abs() >= 0.5
    }

    /// The row that stopped the index for being longer than [`LINE_CAP`], if any.
    pub(crate) fn long_row(&self) -> LongRow {
        self.long_row
    }

    /// Whether this index still describes the text at this width and size.
    pub(crate) fn matches(&self, usable: f32, metrics: wrap::Metrics) -> bool {
        // The widths are part of the identity: the same size in a wider family wraps earlier.
        (self.usable - usable).abs() < 0.5 && self.metrics.same_as(&metrics)
    }

    /// Width the chunks were computed for.
    pub(crate) fn usable(&self) -> f32 {
        self.usable
    }

    /// Character widths the chunks were computed for.
    pub(crate) fn metrics(&self) -> wrap::Metrics {
        self.metrics
    }

    /// Rows the index targets.
    pub(crate) fn rows(&self) -> usize {
        self.rows
    }

    /// Rows measured so far.
    pub(crate) fn measured(&self) -> usize {
        self.starts.len() - 1
    }

    /// Whether every row has been measured.
    pub(crate) fn is_complete(&self) -> bool {
        self.measured() >= self.rows || self.long_row.is_some()
    }

    /// Visual lines in the measured part of the document.
    pub(crate) fn total(&self) -> usize {
        self.starts.last().copied().unwrap_or(0)
    }

    /// Visual lines in the whole document, as far as the index can tell.
    ///
    /// Rows the walk has not reached yet are counted at the density it has measured so far: a
    /// file whose rows wrap three times is three times as tall everywhere, so assuming one line
    /// per unmeasured row made the scroll range grow from the top as the walk filled in. A jump
    /// to the middle of a half-walked file was then clamped to the walked part, and the reader's
    /// page moved under them every time the index was rebuilt for a new width.
    pub(crate) fn total_estimate(&self) -> usize {
        let measured = self.measured();
        let rest = self.rows.saturating_sub(measured);
        if measured == 0 || rest == 0 {
            return self.total() + rest;
        }
        // The rows still to be walked are counted at the density the walk has already seen:
        // assuming one line per row collapsed the scroll range of a wrapped file to a quarter
        // of its real height, which pulled the page up on every rebuild.
        let density = self.total() as f64 / measured as f64;
        self.total() + (rest as f64 * density).ceil() as usize
    }

    /// The visual line a row starts on, if the walk has measured it.
    pub(crate) fn measured_visual(&self, row: usize) -> Option<usize> {
        if row < self.measured() { self.starts.get(row).copied() } else { None }
    }

    /// Append visual-line counts measured on another thread.
    ///
    /// Same arithmetic as [`WrapMap::extend`], just computed elsewhere: a mapping can be walked
    /// by a worker without the model, which is what lets a 500 MB file become wrap-ready without
    /// stepping 256 rows per frame.
    /// Take one message from the measuring worker.
    pub(crate) fn push_measured(&mut self, batch: Measured) {
        let (from, counts) = match batch {
            Measured::Long(row) => {
                self.long_row = Some(row);
                return;
            }
            Measured::Counts { from, counts } => (from, counts),
        };
        // A batch measured from a different row than the map reached is stale: the text
        // changed under the worker. Dropping it is cheaper than reconciling.
        if from != self.measured() {
            return;
        }
        let mut total = self.total();
        for count in &counts {
            if self.measured() >= self.rows {
                return;
            }
            total += *count;
            self.starts.push(total);
        }
    }

    /// Measure the next `budget` rows. Returns whether anything was measured.
    pub(crate) fn extend(&mut self, doc: &Doc, budget: usize) -> bool {
        let from = self.measured();
        let to = (from + budget).min(self.rows);
        if from >= to {
            return false;
        }
        let mut total = self.total();
        for row in from..to {
            // One character past the cap is enough to tell "exactly at the cap" from "longer":
            // the row that crosses it is why this index stops, and the caller scrolls instead.
            let text = doc.line_prefix(row, LINE_CAP + 1);
            if text.chars().count() > LINE_CAP {
                self.long_row = Some(row);
                return false;
            }
            total += wrap::visual_lines(&text, self.usable, self.metrics);
            self.starts.push(total);
        }
        true
    }

    /// Measure rows until `budget` of wall time is spent. Returns whether it measured any.
    pub(crate) fn extend_within(&mut self, doc: &Doc, budget: std::time::Duration) -> bool {
        let started = std::time::Instant::now();
        let mut measured = false;
        while !self.is_complete() && started.elapsed() < budget {
            if !self.extend(doc, 256) {
                break;
            }
            measured = true;
        }
        measured
    }

    /// Re-measure one row after an edit that did not change the row count.
    ///
    /// The rows after it keep their order but their visual positions move by the difference, so
    /// the tail is shifted rather than recomputed: one pass of additions, about a millisecond for
    /// a four-million-row file.
    pub(crate) fn note_row_changed(&mut self, doc: &Doc, row: usize) {
        if row >= self.measured() {
            return;
        }
        // The same fetch as `extend`: a row that grew past the cap after an edit is measured to
        // the cap here, and the edit is not allowed to change the map's identity.
        let text = doc.line_prefix(row, LINE_CAP);
        let now = wrap::visual_lines(&text, self.usable, self.metrics);
        let before = self.starts[row + 1].saturating_sub(self.starts[row]);
        if now == before {
            return;
        }
        let delta = now as isize - before as isize;
        for start in &mut self.starts[row + 1..] {
            *start = (*start as isize + delta).max(0) as usize;
        }
    }

    /// The row a visual line belongs to, and which of that row's visual lines it is.
    #[cfg(test)]
    pub(crate) fn resolve(&self, visual: usize) -> (usize, usize) {
        let visual = visual.min(self.total().saturating_sub(1));
        let row = match self.starts.binary_search(&visual) {
            Ok(found) => found.min(self.starts.len().saturating_sub(2)),
            Err(insert) => insert.saturating_sub(1),
        };
        let first = self.starts.get(row).copied().unwrap_or(0);
        (row, visual.saturating_sub(first))
    }

    /// The first visual line of a row.
    ///
    /// Past the measured part this estimates instead of clamping to the end: jumping to row
    /// 3 000 000 of a file whose index is half built used to land at whatever row the index
    /// had reached, because the clamp answered "the last line I know" — a jump that stops
    /// 2.9 million rows short.
    pub(crate) fn first_visual(&self, row: usize) -> usize {
        self.first_visual_estimate(row)
    }

    /// The first visual line of a row, as far as the index knows it.
    ///
    /// Rows past the measured part are counted at the density measured so far, the same way
    /// [`WrapMap::total_estimate`] is. Assuming one line per unmeasured row instead put the top of
    /// a file that wraps three times almost three times too far down: the page painted rows
    /// hundreds away from the reader's place until the walk reached it.
    pub(crate) fn first_visual_estimate(&self, row: usize) -> usize {
        let measured = self.measured();
        if row < measured {
            return self.starts[row];
        }
        let rest = row - measured;
        if measured == 0 {
            return self.total() + rest;
        }
        let density = self.total() as f64 / measured as f64;
        self.total() + (rest as f64 * density).ceil() as usize
    }

    /// The visual line that holds `column` of `row`.
    pub(crate) fn visual_of(&self, row: usize, column: usize, line: &str) -> usize {
        let first = self.first_visual(row);
        let chunks = wrap::chunk_starts(line, self.usable, self.metrics);
        let chunk = chunks.iter().rposition(|start| *start <= column).unwrap_or(0);
        first + chunk
    }

    /// The chunk a column falls in, and the character index that chunk starts at.
    pub(crate) fn chunk_of(&self, column: usize, line: &str) -> (usize, usize) {
        let chunks = wrap::chunk_starts(line, self.usable, self.metrics);
        let chunk = chunks.iter().rposition(|start| *start <= column).unwrap_or(0);
        (chunk, chunks.get(chunk).copied().unwrap_or(0))
    }
}

/// How many rows one message carries.
const BATCH: usize = 8192;

/// One message from the measuring worker: counts for a run of rows, or the row that stopped it.
pub(crate) enum Measured {
    Counts {
        from: usize,
        counts: Vec<usize>,
    },
    /// The index cannot cover this row: it is longer than [`LINE_CAP`].
    Long(usize),
}

/// Measure every row of a mapping on its own thread, sending counts in batches.
///
/// The mapping is shared, not copied: `Mapped` holds an `Arc<Mmap>`, so the worker reads the same
/// pages the painter does. Results are identical to `extend` — the same `visual_lines` call over
/// the same prefix — only the clock they share with the frame is gone. A row past the cap is
/// reported rather than measured to the cap: a worker that quietly shortened it would put the
/// silent truncation back on the path the frame never sees.
pub(crate) fn measure_mapping(
    mapped: std::sync::Arc<crate::app::mapped::Mapped>, usable: f32, metrics: wrap::Metrics,
    rows: usize, from: usize, done: &super::job::Batcher<Measured>,
) {
    let mut counts = Vec::with_capacity(BATCH);
    for row in from..rows {
        let text = mapped.line_prefix(row, LINE_CAP + 1);
        if text.chars().count() > LINE_CAP {
            if !counts.is_empty() {
                let start = row - counts.len();
                let _ = done.send(Measured::Counts { from: start, counts });
            }
            let _ = done.send(Measured::Long(row));
            return;
        }
        counts.push(wrap::visual_lines(&text, usable, metrics));
        if counts.len() == BATCH {
            let batch = std::mem::take(&mut counts);
            let start = row + 1 - batch.len();
            if !done.send(Measured::Counts { from: start, counts: batch }) {
                return;
            }
            counts = Vec::with_capacity(BATCH);
        }
    }
    if !counts.is_empty() {
        let start = rows - counts.len();
        let _ = done.send(Measured::Counts { from: start, counts });
    }
}

#[cfg(test)]
#[path = "wrap_map_tests.rs"]
mod tests;
