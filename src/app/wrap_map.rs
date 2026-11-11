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
}

impl WrapMap {
    /// An empty index for a document of `rows` rows.
    pub(crate) fn new(usable: f32, metrics: wrap::Metrics, rows: usize) -> Self {
        Self { starts: vec![0], usable, metrics, rows }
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
        self.measured() >= self.rows
    }

    /// Visual lines in the measured part of the document.
    pub(crate) fn total(&self) -> usize {
        self.starts.last().copied().unwrap_or(0)
    }

    /// Append visual-line counts measured on another thread.
    ///
    /// Same arithmetic as [`WrapMap::extend`], just computed elsewhere: a mapping can be walked
    /// by a worker without the model, which is what lets a 500 MB file become wrap-ready without
    /// stepping 256 rows per frame.
    pub(crate) fn push_counts(&mut self, from: usize, counts: &[usize]) {
        // A batch measured from a different row than the map reached is stale: the text
        // changed under the worker. Dropping it is cheaper than reconciling.
        if from != self.measured() {
            return;
        }
        let mut total = self.total();
        for count in counts {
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
            let text = doc.line_prefix(row, LINE_CAP);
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
    pub(crate) fn first_visual(&self, row: usize) -> usize {
        self.starts.get(row).copied().unwrap_or_else(|| self.total())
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

/// Measure every row of a mapping on its own thread, sending counts in batches.
///
/// The mapping is shared, not copied: `Mapped` holds an `Arc<Mmap>`, so the worker reads the same
/// pages the painter does. Results are identical to `extend` — the same `visual_lines` call over
/// the same prefix — only the clock they share with the frame is gone.
pub(crate) fn measure_mapping(
    mapped: std::sync::Arc<crate::app::mapped::Mapped>, usable: f32, metrics: wrap::Metrics,
    rows: usize, from: usize, done: &super::job::Batcher<(usize, Vec<usize>)>,
) {
    let mut counts = Vec::with_capacity(BATCH);
    for row in from..rows {
        let text = mapped.line_prefix(row, LINE_CAP);
        counts.push(wrap::visual_lines(&text, usable, metrics));
        if counts.len() == BATCH {
            let batch = std::mem::take(&mut counts);
            let start = row + 1 - batch.len();
            if !done.send((start, batch)) {
                return;
            }
            counts = Vec::with_capacity(BATCH);
        }
    }
    if !counts.is_empty() {
        let start = rows - counts.len();
        let _ = done.send((start, counts));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: f32 = 13.0;
    /// 10 ASCII characters fit one visual line at this width and size.
    const WIDTH: f32 = 78.0;

    fn measured(rows: &[&str]) -> WrapMap {
        let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), rows.len());
        let mut starts = vec![0];
        let mut total = 0;
        for row in rows {
            total += wrap::visual_lines(row, WIDTH, wrap::Metrics::estimate(SIZE));
            starts.push(total);
        }
        map.starts = starts;
        map
    }

    #[test]
    fn without_wrapped_rows_every_visual_line_is_a_row() {
        let map = measured(&["one", "two", "three"]);
        assert!(map.is_complete());
        assert_eq!(map.total(), 3);
        assert_eq!(map.resolve(0), (0, 0));
        assert_eq!(map.resolve(2), (2, 0));
    }

    #[test]
    fn a_wrapped_row_owns_several_visual_lines() {
        let long = "a".repeat(25);
        let map = measured(&["one", &long, "three"]);
        assert_eq!(map.total(), 5);
        assert_eq!(map.resolve(1), (1, 0));
        assert_eq!(map.resolve(3), (1, 2));
        assert_eq!(map.resolve(4), (2, 0));
    }

    #[test]
    fn a_column_maps_to_the_visual_line_that_holds_it() {
        let long = "a".repeat(25);
        let map = measured(&[&long]);
        assert_eq!(map.visual_of(0, 0, &long), 0);
        assert_eq!(map.visual_of(0, 10, &long), 1);
        assert_eq!(map.visual_of(0, 24, &long), 2);
    }

    #[test]
    fn the_map_reports_whether_it_still_matches() {
        let map = measured(&["one"]);
        assert!(map.matches(WIDTH, wrap::Metrics::estimate(SIZE)));
        assert!(!map.matches(100.0, wrap::Metrics::estimate(SIZE)), "a new width");
        assert!(!map.matches(WIDTH, wrap::Metrics::estimate(14.0)), "a new font size");
    }

    #[test]
    fn a_worker_measured_index_matches_the_one_the_frame_measures() {
        // The promise of moving the measurement off the frame: same numbers, different clock.
        let dir = std::env::temp_dir().join("just-open-wrap-worker");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("rows.txt");
        let line = "this row is long enough to wrap at a narrow width, twice over maybe\n";
        std::fs::write(&path, line.repeat(3_000)).expect("sample");

        let mapped = crate::app::mapped::Mapped::open(&path).expect("map");
        while mapped.progress().is_some() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let doc = Doc::from_mapped(std::sync::Arc::new(mapped));
        // The document owns the mapping; the worker reads the same pages through this handle.
        let handle = doc.mapped_arc().expect("a mapped body");

        // The frame's own path, used as the reference.
        let mut expected = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), doc.line_count());
        while expected.extend(&doc, 256) {}

        // The worker's path.
        let mut actual = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), doc.line_count());
        let mut batched = crate::app::job::Batch::spawn("wrap test", 0, move |sender, _| {
            measure_mapping(
                handle,
                WIDTH,
                wrap::Metrics::estimate(SIZE),
                doc.line_count(),
                0,
                &sender,
            )
        });
        while batched.drain(|(from, counts)| actual.push_counts(from, &counts)) {}

        assert_eq!(actual.measured(), expected.measured());
        assert_eq!(actual.total(), expected.total(), "same visual line count");
    }

    #[test]
    fn an_index_catches_up_in_batches() {
        let doc = Doc::new("one\ntwo\nthree\nfour\n".to_owned());
        let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 4);
        assert!(!map.is_complete());
        assert!(map.extend(&doc, 2));
        assert_eq!(map.measured(), 2, "only the budget was measured");
        assert!(!map.is_complete());
        assert!(map.extend(&doc, 2));
        assert!(map.is_complete());
        assert_eq!(map.total(), 4);
        assert!(!map.extend(&doc, 2), "nothing left to measure");
    }

    #[test]
    fn an_edit_to_one_row_shifts_the_rows_after_it() {
        let doc = Doc::new("one\ntwo\nthree\n".to_owned());
        let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 3);
        map.extend(&doc, 3);
        assert_eq!(map.first_visual(1), 1);

        let longer = Doc::new(format!("{}\ntwo\nthree\n", "a".repeat(25)));
        map.note_row_changed(&longer, 0);
        assert_eq!(map.resolve(0), (0, 0), "the row still starts where it did");
        assert_eq!(map.first_visual(1), 3, "the next row moved down two lines");
        assert_eq!(map.total(), 5);
    }

    #[test]
    fn an_edit_that_keeps_the_line_count_leaves_the_totals_alone() {
        let doc = Doc::new("one\ntwo\n".to_owned());
        let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 2);
        map.extend(&doc, 2);
        let before = map.total();
        let edited = Doc::new("1\n2\n".to_owned());
        map.note_row_changed(&edited, 0);
        assert_eq!(map.total(), before);
    }
}
