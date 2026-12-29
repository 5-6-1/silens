//! The text body: one guard for formats without an editor, and the hand-off to the viewer.
//!
//! The viewer owns layout, painting, and input, and it virtualises, so editing no longer needs a
//! text model over the whole file. Size still matters at the door: files over the opening
//! threshold start in a read-only configuration and stay there until the reader switches by hand.

use crate::*;

impl App {
    /// End an automatic typing or deleting run on the tab that is leaving the foreground.
    pub(crate) fn break_active_typing(&mut self) {
        if let Some(editor) =
            self.state.get_mut(self.active).and_then(|state| state.edit.editor.as_mut())
        {
            editor.end_automatic_run();
        }
    }

    /// Drop a composition the tab can no longer receive events for. Leaving it open in the
    /// background would let a later keystroke join the abandoned composition or leave its
    /// pre-edit as a separate undo step.
    pub(crate) fn cancel_active_composition(&mut self) {
        if let Some(editor) =
            self.state.get_mut(self.active).and_then(|state| state.edit.editor.as_mut())
        {
            editor.ime_cancel();
        }
    }

    /// Put a tab in the foreground. Switching documents ends the old tab's automatic undo run.
    pub(crate) fn focus_tab(&mut self, index: usize) {
        if index != self.active {
            self.break_active_typing();
            self.cancel_active_composition();
        }
        self.active = index;
    }

    /// Whether input may change the active document: an edit-side configuration that is not
    /// read-only. A file over the threshold opens read-only, so this is false until the reader
    /// picks an editing configuration by hand.
    pub(crate) fn editable(&self) -> bool {
        self.active_aspect().edits() && !configure(self.resolved_config()).read_only()
    }

    // The body is the configuration's: this file keeps only what the shell still answers for it,
    // which is whether the bytes may change at all.
}
