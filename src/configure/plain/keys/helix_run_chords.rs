//! The Ctrl/Alt chords the translator runs itself, kept apart so the key loop stays readable.

use super::doc::Doc;
use super::helix::Helix;
use super::helix_chords::Chords;
use super::helix_search::set_message;

/// Runs the chords that act on the document or the view instead of on the selection.
pub(super) fn run(ctx: &egui::Context, doc: &mut Doc, state: &mut Helix, chords: &Chords) -> bool {
    let mut changed = false;
    if let Some(delta) = chords.bump {
        changed |= super::helix_number::keys(doc, state, delta);
    }
    if let Some(forward) = chords.jump {
        changed |= super::helix_jump::keys(ctx, doc, state, forward);
    }
    if chords.save_selection {
        super::helix_jump::save(ctx, state);
        set_message(ctx, "Selection saved to jumplist".to_owned());
    }
    if chords.comment {
        changed |= super::helix_comment::keys(ctx, doc, state);
    }
    // `Ctrl-e` / `Ctrl-y`: the view moves a row, the caret keeps its seat.
    if let Some(rows) = chords.scroll {
        crate::app::view::viewer_scroll::ask(ctx, rows);
        ctx.request_repaint();
    }
    changed
}
