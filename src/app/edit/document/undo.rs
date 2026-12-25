//! Undo, redo and the insert-session group.
//!
//! A child module on purpose: `Editor` keeps its fields private to `editor_model`, and Rust
//! lets a descendant module reach them, so the split does not need `pub(crate)` on the model.

use super::Editor;
use text::TransactionId;

impl Editor {
    /// One step back or forward; the caret goes to what the step changed, as hx's does.
    pub(crate) fn undo(&mut self) -> bool {
        // An open session makes `pop_undo` assert `transaction_depth == 0` and skip the frame.
        self.session(false);
        let Some((id, _)) = self.buffer.undo() else {
            return false;
        };
        self.changed = true;
        self.follow_change(id, false);
        true
    }

    pub(crate) fn redo(&mut self) -> bool {
        self.session(false);
        let Some((id, _)) = self.buffer.redo() else {
            return false;
        };
        self.changed = true;
        self.follow_change(id, true);
        true
    }

    /// Put the caret on the change `id` made.
    fn follow_change(&mut self, id: TransactionId, forward: bool) {
        let mut ranges: Vec<std::ops::Range<usize>> =
            self.buffer.edited_ranges_for_transaction_id::<usize>(id).collect();
        ranges.sort_by_key(|range| range.start);
        let at =
            if forward { ranges.last().map(|r| r.end) } else { ranges.first().map(|r| r.start) };
        if let Some(at) = at {
            self.caret = at.min(self.len());
            self.anchor = None;
        }
    }

    /// Open or close the undo group an insert session fills: `i` … Escape is one step.
    pub(crate) fn session(&mut self, open: bool) {
        if open == self.session_open {
            return;
        }
        if open {
            self.buffer.start_transaction();
        } else {
            self.buffer.end_transaction();
        }
        self.session_open = open;
    }
}
