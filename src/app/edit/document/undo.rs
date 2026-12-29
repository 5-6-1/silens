//! Undo, redo and undo groups.
//!
//! A child module on purpose: `Editor` keeps its fields private to `editor_model`, and Rust
//! lets a descendant module reach them, so the split does not need `pub(crate)` on the model.
//!
//! There are two ways a group opens. An explicit session is one the caller brackets (`i` … Escape,
//! a toolbar command, a control write). An automatic run belongs to the editor: consecutive typing
//! or deleting joins one transaction, a structural edit stands alone, and one IME composition is
//! one transaction from its first pre-edit to its commit or cancellation. Both are real Zed
//! transactions held open across frames, so a group becomes one undo step without a time window.

use super::Editor;
use text::TransactionId;

/// What an automatic undo run is made of.
///
/// Explicit sessions (`i` … Escape, a toolbar command, a control write) are boundaries set by the
/// caller. Ordinary editing has no such caller, so the editor opens and closes its own runs around
/// the kinds of change that belong together. `Structural` never joins a neighbour: one Enter is
/// one step even when several land back to back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunKind {
    Typing,
    Deletion,
    Structural,
    Ime,
}

impl RunKind {
    fn coalesces(self) -> bool {
        !matches!(self, Self::Structural)
    }
}

/// The undo transaction currently collecting edits, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    None,
    Explicit,
    Auto(RunKind),
}

impl Editor {
    /// One step back or forward; the caret goes to what the step changed, as hx's does.
    pub(crate) fn undo(&mut self) -> bool {
        // An open group makes `pop_undo` assert `transaction_depth == 0` and skip the frame.
        self.end_group();
        let Some((id, _)) = self.buffer.undo() else {
            return false;
        };
        self.changed = true;
        self.follow_change(id, false);
        true
    }

    pub(crate) fn redo(&mut self) -> bool {
        self.end_group();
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

    /// Open or close the explicit undo group a command fills: `i` … Escape is one step.
    pub(crate) fn session(&mut self, open: bool) {
        if open {
            match self.group {
                Group::Explicit => return,
                Group::Auto(_) => self.end_group(),
                Group::None => {}
            }
            self.buffer.start_transaction();
            self.group = Group::Explicit;
        } else {
            self.end_group();
        }
    }

    /// Whether an explicit undo session is currently open.
    pub(crate) fn session_open(&self) -> bool {
        self.group == Group::Explicit
    }

    /// Close the transaction that is collecting edits, whichever kind it is.
    pub(super) fn end_group(&mut self) {
        if self.group == Group::None {
            return;
        }
        self.group = Group::None;
        self.buffer.end_transaction();
    }

    /// End an automatic run without closing an explicit session.
    pub(crate) fn break_auto(&mut self) {
        if matches!(self.group, Group::Auto(_)) {
            self.end_group();
        }
    }

    /// End an automatic typing or deleting run without touching a composition or an explicit
    /// session. A pointer press or a focus change arrives before the IME events of the same
    /// frame, so it must not seal a half-typed pre-edit into its own undo step.
    pub(crate) fn break_typing(&mut self) {
        if matches!(self.group, Group::Auto(RunKind::Typing | RunKind::Deletion)) {
            self.end_group();
        }
    }

    /// Put an edit into the automatic run `kind` names, opening or switching the run as needed.
    pub(super) fn join_run(&mut self, kind: RunKind) {
        match self.group {
            Group::Explicit => return,
            Group::Auto(open) if open == kind && kind.coalesces() => return,
            Group::Auto(_) => self.end_group(),
            Group::None => {}
        }
        self.buffer.start_transaction();
        self.group = Group::Auto(kind);
    }

    /// Apply one edit to the automatic run `kind` names.
    pub(super) fn apply_run(&mut self, kind: RunKind, range: (usize, usize), text: &str) {
        let (start, end) = self.clamp_range(range);
        if start == end && text.is_empty() {
            return;
        }
        self.join_run(kind);
        self.buffer.edit([(start..end, text.to_owned())]);
        self.changed = true;
        self.anchor = None;
    }

    /// Apply one edit as a command of its own, or inside an explicit session when one is open.
    pub(super) fn apply_alone(&mut self, range: (usize, usize), text: &str) {
        let (start, end) = self.clamp_range(range);
        if start == end && text.is_empty() {
            return;
        }
        if self.group == Group::Explicit {
            self.apply_run(RunKind::Structural, (start, end), text);
            return;
        }
        self.break_auto();
        self.buffer.edit([(start..end, text.to_owned())]);
        self.changed = true;
        self.anchor = None;
    }

    /// Replace a byte range as one automatic run of `kind`, leaving the caret after the new text.
    pub(crate) fn replace_range_run(&mut self, from: usize, to: usize, text: &str, kind: RunKind) {
        let (start, end) = self.clamp_range((from, to));
        self.apply_run(kind, (start, end), text);
        if start != end || !text.is_empty() {
            self.caret = start + text.len();
            self.anchor = None;
            self.composition = None;
        }
    }

    /// Replace a byte range as one command of its own (or inside an open explicit session).
    pub(crate) fn replace_range_alone(&mut self, from: usize, to: usize, text: &str) {
        let (start, end) = self.clamp_range((from, to));
        self.apply_alone((start, end), text);
        self.caret = start + text.len();
        self.anchor = None;
        self.composition = None;
    }

    /// Replace several disjoint byte ranges as one command: one buffer transaction, one undo
    /// entry. Inside an open explicit session the batch joins that session instead.
    pub(crate) fn replace_many_alone(&mut self, edits: &[(usize, usize, &str)]) {
        let Some((first_from, _, first_text)) = edits.first() else {
            return;
        };
        if self.group != Group::Explicit {
            self.break_auto();
        }
        let batch: Vec<(std::ops::Range<usize>, String)> =
            edits.iter().map(|(from, to, text)| (*from..*to, (*text).to_owned())).collect();
        self.buffer.edit(batch);
        self.changed = true;
        self.caret = first_from + first_text.len();
        self.anchor = None;
        self.composition = None;
    }

    fn clamp_range(&self, range: (usize, usize)) -> (usize, usize) {
        let len = self.len();
        let start = range.0.min(len);
        let end = range.1.min(len).max(start);
        (start, end)
    }

    /// Close an automatic IME run; `discard` takes an all-empty transaction out of history again.
    pub(super) fn finish_ime(&mut self, discard: bool) {
        if self.group != Group::Auto(RunKind::Ime) {
            return;
        }
        self.end_group();
        if discard && let Some((id, _)) = self.buffer.undo() {
            let _ = self.buffer.forget_transaction(id);
            self.changed = true;
        }
    }
}
