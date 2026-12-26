//! Hashing a rope-backed [`Editor`] without copying it.
//!
//! `text()` allocates the whole buffer, and SipHash walks it slowly; together they made an undo
//! on a 150 MB file feel like half a second. These two walk the rope's chunks instead, and the
//! worker one keeps the window painting. A mapped body is not a rope `Editor`: `Doc::hash` hashes
//! a copy of the whole file, so callers must not run that path on the UI thread.

use super::editor_model::Editor;
use super::job::Job;

impl Editor {
    /// A hash on a worker thread: the snapshot is an Arc clone, so the hand-over is free.
    pub(crate) fn spawn_hash(&self) -> Job<u64> {
        let snapshot = self.snapshot();
        let total = snapshot.as_rope().len() as u64;
        Job::spawn("hash", total, move |progress| {
            crate::app::text_util::hash_chunks_reported(snapshot.as_rope().chunks(), progress)
        })
    }

    pub(crate) fn hash(&self) -> u64 {
        let snapshot = self.snapshot();
        let rope = snapshot.as_rope();
        crate::app::text_util::hash_chunks(rope.chunks())
    }
}
