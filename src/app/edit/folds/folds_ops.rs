//! Folding from the window's side: the gutter arrow, hx's `z` keys, and "open everything".
//!
//! The arithmetic lives in `folds.rs`; this is the part that has to find the caret's row and the
//! tab's state, which is the `App`'s business and not the model's.

use crate::App;

use super::FoldOp;

impl App {
    /// Fold or unfold the block on the caret's line: what the gutter arrow does.
    pub(crate) fn fold_at_caret(&mut self) {
        let Some(state) = self.state.get_mut(self.active) else {
            return;
        };
        let state = &mut state.state;
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        let row = doc.line_col(doc.caret()).0;
        state.view.folds.toggle(doc, row);
        self.refresh_instance();
    }

    /// hx's `z` fold keys, on the caret's line.
    ///
    /// `z c` closes the block the caret opens (and does nothing where there is none, which is
    /// what hx does too), `z o` opens the fold the caret is on or inside, and `z M` / `z R` are
    /// the whole file. The caret never moves: a fold hides rows, it does not select them.
    pub(crate) fn fold_op(&mut self, op: FoldOp) {
        let Some(state) = self.state.get_mut(self.active) else {
            return;
        };
        let state = &mut state.state;
        let (edit, view) = (&mut state.edit, &mut state.view);
        let Some(doc) = edit.editor.as_mut() else {
            return;
        };
        let row = doc.line_col(doc.caret()).0;
        match op {
            FoldOp::Close => {
                if let Some(end) = view.folds.block_end(doc, row) {
                    view.folds.fold(row, end);
                }
            }
            FoldOp::Open => view.folds.unfold(row),
            FoldOp::Toggle => view.folds.toggle(doc, row),
            FoldOp::All => {
                let rows = doc.line_count();
                view.folds.fold_every_block(doc, rows);
            }
            FoldOp::None => view.folds.clear(),
        }
        self.refresh_instance();
    }

    /// Open every folded block: what a reader wants after scrolling past a dozen of them.
    pub(crate) fn unfold_all(&mut self) {
        let Some(state) = self.state.get_mut(self.active) else {
            return;
        };
        state.view.folds.clear();
        self.refresh_instance();
    }
}
