//! Folding every block at once: hx's `zM`, one pass over the file.
//!
//! A separate file because the model above is about a handful of folds the reader made, and this
//! is the one operation that asks the file where all its blocks are and takes them in one go.

use super::Fold;

impl super::Folds {
    /// Fold every block the file has, outermost first: hx's `zM`.
    ///
    /// Only blocks that are really blocks are taken (`end > start + 1`), and a block found
    /// inside one already taken is skipped, so a function with a nested block folds to one row
    /// rather than to a stack of overlapping ranges.
    pub(crate) fn fold_every_block(&mut self, doc: &crate::app::edit::doc::Doc, rows: usize) {
        let mut pairs: Vec<Fold> = Vec::new();
        let mut row = 0;
        while row < rows {
            match self.scan.end_of(doc, row, self.rule) {
                Some(end) if end > row + 1 => {
                    pairs.push(Fold { start: row, end });
                    row = end;
                }
                _ => row += 1,
            }
        }
        if pairs.is_empty() {
            return;
        }
        // The reader's own inner folds are kept when the block that held them is one of these:
        // `rebuild` hides them again, and unfolding the outer one gives them back as they were.
        self.wanted.retain(|fold| {
            pairs.iter().any(|pair| pair.start <= fold.start && fold.end <= pair.end)
        });
        self.wanted.extend(pairs);
        self.wanted.sort_by_key(|fold| fold.start);
        self.rebuild();
    }
}
