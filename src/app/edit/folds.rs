//! Folded blocks: which rows a fold hides, and the row/visual-line arithmetic that follows.
//!
//! A fold hides the rows *after* its header and includes the row that closes the block:
//! `Fold { start: 10, end: 21 }` keeps row 10 on screen and hides rows 11..21, so the closing
//! brace goes with the body. That is what "collapse a function to one line" means, and it is
//! the one rule every reader in here relies on.
//!
//! Folds are kept sorted, non-overlapping, and each hides at least one row; an empty fold is
//! dropped rather than stored, so `is_empty` answers "does this change the mapping at all".

/// Rows `start + 1 .. end` are hidden. `start` is the header line that stays on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fold {
    pub(crate) start: usize,
    pub(crate) end: usize,
}

impl Fold {
    /// How many rows this fold hides.
    pub(crate) fn hidden(&self) -> usize {
        self.end.saturating_sub(self.start + 1)
    }
}

/// The folds of one tab, with the prefix sums the mapping needs.
pub(crate) struct Folds {
    /// What the reader collapsed, including blocks that sit inside another collapsed block.
    /// Unfolding the outer one has to give the inner ones back exactly as they were.
    wanted: Vec<Fold>,
    /// The outermost of `wanted`: the only folds that are hiding rows right now.
    ranges: Vec<Fold>,
    /// `prefix[i]` is how many rows `ranges[0..=i]` hide altogether.
    prefix: Vec<usize>,
    scan: super::fold_scan::Scan,
    /// The line count the ranges were last reconciled with.
    rows_seen: usize,
    /// What counts as a block in this tab's file; braces until the suffix says otherwise.
    rule: super::fold_rule::Rule,
}

impl Default for Folds {
    fn default() -> Self {
        Self {
            wanted: Vec::new(),
            ranges: Vec::new(),
            prefix: Vec::new(),
            scan: super::fold_scan::Scan::default(),
            rows_seen: 0,
            rule: super::fold_rule::Rule::Braces,
        }
    }
}

impl Folds {
    /// Read this tab's blocks by another rule, dropping what the old one decided.
    ///
    /// A block found by counting braces means nothing in a file read by indentation, so a rule
    /// change starts over: the cached ends go, and so do the folds that were made from them.
    pub(crate) fn use_rule(&mut self, rule: super::fold_rule::Rule) {
        if self.rule == rule {
            return;
        }
        self.rule = rule;
        self.scan.clear();
        self.wanted.clear();
        self.ranges.clear();
        self.prefix.clear();
    }

    /// Fold the block that `start` opens and that closes at `end`.
    ///
    /// A block inside an already folded one is remembered rather than dropped: opening the
    /// outer block has to bring the inner one back the way the reader left it. Only the
    /// outermost folds hide rows, so the arithmetic below still sees plain, disjoint ranges.
    pub(crate) fn fold(&mut self, start: usize, end: usize) {
        if end <= start + 1 {
            return;
        }
        // A block that only partly overlaps this one is not a nesting: it is the old shape of
        // the same region, and keeping both would draw two headers over the same rows.
        self.wanted.retain(|other| {
            let inside = start <= other.start && other.end <= end;
            let holds = other.start <= start && end <= other.end;
            let apart = other.end <= start || other.start >= end;
            apart || inside || holds
        });
        self.wanted.retain(|fold| fold.start != start);
        self.wanted.push(Fold { start, end });
        self.wanted.sort_by_key(|fold| fold.start);
        self.rebuild();
    }

    /// Unfold the block whose header is `row`, or the one that hides it.
    ///
    /// Blocks the reader folded inside it stay folded: they were never part of this decision,
    /// and they reappear when the page does.
    pub(crate) fn unfold(&mut self, row: usize) {
        let target = self
            .ranges
            .iter()
            .find(|fold| fold.start == row || (fold.start < row && row < fold.end))
            .map(|fold| fold.start);
        let Some(start) = target else {
            return;
        };
        let before = self.wanted.len();
        self.wanted.retain(|fold| fold.start != start);
        if self.wanted.len() != before {
            self.rebuild();
        }
    }

    /// Unfold everything the reader had closed.
    pub(crate) fn clear(&mut self) {
        self.wanted.clear();
        self.ranges.clear();
        self.prefix.clear();
        self.scan.clear();
    }

    /// Every fold the reader made, as a pair of rows, for whoever remembers them across
    /// sessions: a block folded inside another has to come back folded too.
    pub(crate) fn pairs(&self) -> Vec<(usize, usize)> {
        self.wanted.iter().map(|fold| (fold.start, fold.end)).collect()
    }

    /// Put remembered folds back, keeping only those the document still has room for.
    ///
    /// The file may have changed while it was closed: a pair that no longer names two real rows
    /// is dropped rather than clamped into a block the reader never collapsed.
    pub(crate) fn restore(&mut self, pairs: &[(usize, usize)], rows: usize) {
        self.clear();
        for (start, end) in pairs {
            if *start < *end && *end < rows {
                self.fold(*start, *end);
            }
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    pub(crate) fn len(&self) -> usize {
        self.ranges.len()
    }

    /// The `i`th fold, in document order.
    pub(crate) fn at(&self, i: usize) -> Fold {
        self.ranges[i]
    }

    /// The folds that are hiding rows right now, outermost first.
    ///
    /// The mapping composes these with the wrap index: a block's rows may each hold several
    /// visual lines once the view is wrapped, so subtracting rows is not enough.
    pub(crate) fn ranges(&self) -> &[Fold] {
        &self.ranges
    }

    /// Whether `row` is the header of a fold.
    pub(crate) fn is_header(&self, row: usize) -> bool {
        self.ranges.binary_search_by_key(&row, |fold| fold.start).is_ok()
    }

    /// The fold whose header is `row`.
    pub(crate) fn header(&self, row: usize) -> Option<Fold> {
        self.ranges.binary_search_by_key(&row, |fold| fold.start).ok().map(|i| self.ranges[i])
    }

    /// The fold hiding `row`, if any.
    pub(crate) fn covering(&self, row: usize) -> Option<Fold> {
        self.ranges.iter().find(|fold| fold.start < row && row < fold.end).copied()
    }

    /// Rows hidden before `row`.
    pub(crate) fn hidden_before(&self, row: usize) -> usize {
        let count = self.ranges.partition_point(|fold| fold.start < row);
        if count == 0 {
            return 0;
        }
        let fold = self.ranges[count - 1];
        // Everything before the last fold is hidden in full; the last one may only reach `row`,
        // so its own count is taken out of the sum and the part above `row` added back.
        let earlier = self.prefix[count - 1] - fold.hidden();
        earlier + row.saturating_sub(fold.start + 1).min(fold.hidden())
    }

    /// How many rows the folds hide altogether.
    pub(crate) fn hidden_total(&self) -> usize {
        self.prefix.last().copied().unwrap_or(0)
    }

    /// The visual line a row is drawn on. A hidden row answers with its header's line, which
    /// callers only use for rows that are on screen.
    pub(crate) fn visible(&self, row: usize) -> usize {
        row - self.hidden_before(row)
    }

    /// The row drawn on a visual line.
    ///
    /// Every visual line after a header is shifted by the whole block the header hides, which
    /// is why this only has to add up the blocks that start above the line.
    pub(crate) fn row_at(&self, visual: usize) -> usize {
        let mut row = visual;
        let mut passed = 0;
        for fold in &self.ranges {
            if fold.start - passed >= visual {
                break;
            }
            row += fold.hidden();
            passed += fold.hidden();
        }
        row
    }

    /// Reconcile with a document of `rows` rows: a range past the end is clipped, and one that
    /// no longer hides anything is dropped. A reload changes the count under the folds.
    pub(crate) fn sync(&mut self, rows: usize) {
        if rows == self.rows_seen {
            return;
        }
        self.rows_seen = rows;
        let before = self.wanted.len();
        self.wanted.retain_mut(|fold| {
            fold.end = fold.end.min(rows);
            fold.hidden() > 0
        });
        if self.wanted.len() != before {
            self.rebuild();
        }
    }

    /// Keep the folds where they point after an edit that added or removed `delta` lines at
    /// `row`.
    ///
    /// An edit inside a folded block opens it: the reader cannot see what they are typing, so
    /// leaving the block closed would hide the change. An edit after the whole block (the
    /// common case, typing at the end of the file) leaves it alone.
    pub(crate) fn after_edit(&mut self, row: usize, delta: i64, rows: usize) {
        // A line above a block can change where that block ends, so every answer is stale.
        self.scan.clear();
        self.rows_seen = rows;
        if delta == 0 {
            return;
        }
        self.wanted.retain_mut(|fold| {
            if row <= fold.start {
                fold.start = shift(fold.start, delta);
                fold.end = shift(fold.end, delta);
            } else if row < fold.end {
                return false;
            }
            fold.hidden() > 0 && fold.end <= rows
        });
        self.rebuild();
    }

    /// Where the block a candidate row opens ends, when it can be folded at all.
    pub(crate) fn block_end(&mut self, doc: &super::doc::Doc, row: usize) -> Option<usize> {
        let end = self.scan.end_of(doc, row, self.rule)?;
        (end > row + 1).then_some(end)
    }

    /// Whether a click on `row` would fold or unfold something.
    pub(crate) fn can_toggle(&mut self, doc: &super::doc::Doc, row: usize) -> bool {
        self.is_header(row) || self.covering(row).is_some() || self.block_end(doc, row).is_some()
    }

    /// Fold the block on `row`, or unfold it when it is already folded.
    ///
    /// The one entry point the gutter, the command channel and the menu share, so all three
    /// agree on what a second click means.
    pub(crate) fn toggle(&mut self, doc: &super::doc::Doc, row: usize) {
        if self.is_header(row) {
            self.unfold(row);
            return;
        }
        // A row inside a folded block is not on screen, so there is nothing to fold: this used
        // to unfold the outer block instead, which read as "asking to fold threw my folds away".
        if self.covering(row).is_some() {
            return;
        }
        if let Some(end) = self.block_end(doc, row) {
            self.fold(row, end);
        }
    }

    fn rebuild(&mut self) {
        // Only the outermost folds hide anything; the rest wait inside them.
        self.ranges.clear();
        for fold in &self.wanted {
            let hidden_inside = self
                .ranges
                .last()
                .is_some_and(|outer| outer.start < fold.start && fold.start < outer.end);
            if !hidden_inside {
                self.ranges.push(*fold);
            }
        }
        self.prefix.clear();
        let mut total = 0;
        for fold in &self.ranges {
            total += fold.hidden();
            self.prefix.push(total);
        }
    }
}

use crate::App;

/// A row moved by an edit, never above the first line.
fn shift(row: usize, delta: i64) -> usize {
    (row as i64 + delta).max(0) as usize
}

impl App {
    /// Fold or unfold the block on the caret's line: what the gutter arrow does.
    pub(crate) fn fold_at_caret(&mut self) {
        let Some(state) = self.state.get_mut(self.active) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        let row = doc.line_col(doc.caret()).0;
        state.view.folds.toggle(doc, row);
        self.render = None;
    }

    /// Open every folded block: what a reader wants after scrolling past a dozen of them.
    pub(crate) fn unfold_all(&mut self) {
        let Some(state) = self.state.get_mut(self.active) else {
            return;
        };
        state.view.folds.clear();
        self.render = None;
    }
}

#[cfg(test)]
#[path = "folds_tests.rs"]
mod folds_tests;
