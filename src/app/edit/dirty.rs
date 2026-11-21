//! "未保存": the mark, and the one judgement behind it.
//!
//! A different length is proof; the same length is what an undo produces, so the hash for that
//! case runs on a worker and `poll_hash_jobs` applies it. Hashing 150 MB on the UI thread is
//! what made an undo feel like half a second.

use super::job::Polled;
use crate::*;

impl App {
    pub(crate) fn recompute_dirty(&mut self, index: usize) {
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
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
                let dirty = match self.tabs.get(index).map(|doc| doc.data()) {
                    Some(Data::Text(text)) => text.text.len() != state.edit.saved.len,
                    _ => false,
                };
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
