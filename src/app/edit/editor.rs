//! The text body: one guard for formats without an editor, and the hand-off to the viewer.
//!
//! The viewer owns layout, painting, and input, and it virtualises — so there is no longer a
//! size at which editing has to be refused. "Big file" used to mean "cannot edit here"; now it
//! simply means the document is roped.

use crate::*;

impl App {
    /// Whether input may change the active document: an edit-side configuration that is not
    /// read-only. A file over the threshold opens read-only, so this is false until the reader
    /// picks an editing configuration by hand.
    pub(crate) fn editable(&self) -> bool {
        self.active_aspect().edits() && !CONFIGURES[self.resolved_config()].read_only()
    }

    // The body is the configuration's: this file keeps only what the shell still answers for it,
    // which is whether the bytes may change at all.
}
