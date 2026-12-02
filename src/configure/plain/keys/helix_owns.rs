//! Which Ctrl chords hx keeps for itself while helix mode is on.
//!
//! The Ctrl row is the one place two key tables overlap: hx gives a dozen chords a meaning of its
//! own (paging, the number step, comments, the jumplist), and the window has saving, finding,
//! quick open and the tabs on the same row. Sharing it key by key is the only way both can live.
//! Switching the row off wholesale — what the classic table used to do in this mode — left a
//! helix user unable to save, open or search, which is a trap rather than a mode.
//!
//! The answer is read *before* the frame acts, because ownership is not "did it move": `C-f` on
//! the last page goes nowhere yet must still not fall through to find.
//!
//! `Ctrl-s` is the deliberate exception. hx spells `save_selection` on it, and that still runs,
//! but the window's save runs too: losing a file cannot be taken back, and the two meanings do
//! not collide (one pushes a jump, the other writes the bytes).

use super::helix::Mode;
use super::helix_state::{current_mode, enabled};
use super::{helix_chords, helix_insert_keys, helix_page};

/// Whether hx owns this key in the mode the editor is in.
pub(crate) fn owns(ctx: &egui::Context, key: egui::Key) -> bool {
    if !enabled(ctx) {
        return false;
    }
    if current_mode(ctx) == Mode::Insert {
        return helix_insert_keys::owns(key, ctx.input(|input| input.modifiers));
    }
    helix_chords::owns(key) || helix_page::owns(key)
}

#[cfg(test)]
#[path = "helix_owns_tests.rs"]
mod tests;
