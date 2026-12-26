//! The text body: one guard for formats without an editor, and the hand-off to the viewer.
//!
//! The viewer owns layout, painting, and input, and it virtualises, so editing no longer needs a
//! text model over the whole file. Size still matters at the door: files over the opening
//! threshold start in a read-only configuration and stay there until the reader switches by hand.

use crate::*;

impl App {
    /// Whether input may change the active document: an edit-side configuration that is not
    /// read-only. A file over the threshold opens read-only, so this is false until the reader
    /// picks an editing configuration by hand.
    pub(crate) fn editable(&self) -> bool {
        self.active_aspect().edits() && !configure(self.resolved_config()).read_only()
    }

    // The body is the configuration's: this file keeps only what the shell still answers for it,
    // which is whether the bytes may change at all.
}
