//! "未保存": the mark, and the central recomputation behind it.
//!
//! A mapped body cannot be edited in place and is never unsaved, so it short-circuits below. For
//! a rope, a different length is proof. The same length is what an undo produces, so the hash
//! for that case runs on a worker and `poll_hash_jobs` applies it. The plain view has an inline
//! copy of the rule because its model is already borrowed; the two copies must stay in step.

use super::job::Polled;
use crate::*;

impl App {
    /// Recompute whether tab `index` is unsaved after its bytes may have changed.
    ///
    /// Editing paths call this so the unsaved flag, any pending hash job and the page's relayout
    /// request stay in step. The rule itself is repeated inline in `configure::plain::body`
    /// where the model is already borrowed; that copy and this one must agree.
    pub(crate) fn note_edit_changed(&mut self, index: usize) {
        if !self.lsp.history_replaying {
            self.lsp.workspace_redo.clear();
        }
        let fallback_dirty = match self.state.tabs.get(index).map(|doc| doc.data()) {
            Some(Data::Text(text)) => Some(text.text.len()),
            _ => None,
        };
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        // A mapped body cannot be edited in place — every write method ignores it — so nothing
        // of it can be unsaved. Asking anyway ran `Doc::spawn_hash`, which for a mapping is
        // `Job::ready(self.hash())`: a decode, a copy and a hash of the whole file on this
        // thread, which is the freeze the worker below exists to prevent.
        if state.edit.editor.as_ref().is_some_and(|doc| doc.mapped_arc().is_some()) {
            state.edit.dirty = false;
            state.edit.hash_job = None;
            state.view.edit_pending = true;
            return;
        }
        // A different length is proof. The same length is what an undo produces, and hashing
        // 150 MB is long enough to be felt, so that case goes to a worker and the frame keeps
        // painting; `poll_hash_jobs` applies the answer when it arrives.
        match state.edit.editor.as_ref() {
            Some(doc) if doc.len() != state.edit.saved.len => {
                state.edit.dirty = true;
                state.edit.hash_job = None;
            }
            Some(doc) => {
                if state.edit.hash_job.is_none() {
                    state.edit.hash_job = Some(doc.spawn_hash());
                }
            }
            None => {
                let dirty = fallback_dirty.is_some_and(|len| len != state.edit.saved.len);
                state.edit.dirty = dirty;
                state.edit.hash_job = None;
            }
        }
        state.view.edit_pending = true;
    }

    /// Apply a finished hash job: the one place a same-length change is judged.
    pub(crate) fn poll_hash_jobs(&mut self) -> bool {
        let mut running = false;
        for index in 0..self.state.len() {
            let Some(state) = self.state.get_mut(index) else {
                continue;
            };
            let Some(job) = state.edit.hash_job.as_mut() else {
                continue;
            };
            match job.poll() {
                Polled::Done(hash) => {
                    // Only trust it if the model still has the length it was hashed at.
                    let len = state.edit.editor.as_ref().map_or(0, |doc| doc.len());
                    if len == state.edit.saved.len {
                        state.edit.dirty = hash != state.edit.saved.hash;
                    }
                    state.edit.hash_job = None;
                }
                Polled::Running => running = true,
                Polled::Lost => state.edit.hash_job = None,
            }
        }
        running
    }
}

#[cfg(test)]
#[path = "dirty_tests.rs"]
mod dirty_tests;
