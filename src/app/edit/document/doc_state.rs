//! Change counters and mapped-file handles on [`Doc`].

use super::{Body, Doc, Mapped};

impl Doc {
    /// Counts text edits; layouts key their cached cells on this.
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn mapped_arc(&self) -> Option<std::sync::Arc<Mapped>> {
        match &self.body {
            Body::Rope(_) => None,
            Body::Mapped(mapped) => Some(mapped.clone()),
        }
    }

    /// How far the index scan got; `None` for a rope or a finished scan.
    pub(crate) fn mapped_progress(&self) -> Option<u8> {
        match &self.body {
            Body::Rope(_) => None,
            Body::Mapped(mapped) => mapped.progress(),
        }
    }
}
