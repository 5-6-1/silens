//! hx's jumplist: `Ctrl-o` goes back to where the last jump started, `Ctrl-i` forward again.
//!
//! hx keeps one list per view (`helix-view/src/view.rs` `JumpList`), so an entry is a document
//! and a selection. This port's translator only sees the open document, so the window publishes
//! which tab it is showing and that index stands in for the document id.
//!
//! The three keys that push an entry are hx's: `gg` (`goto_file_start`), `ge`
//! (`goto_file_end`) and a counted `G` (`goto_line_impl`). A search does not push, which is
//! easy to get wrong: hx only pushes where its source calls `push_jump`.

use super::doc::Doc;
use super::helix::{Helix, Motion, Range, Step};

/// hx's `JUMP_LIST_CAPACITY`: the oldest entry falls out when the list is full.
const CAPACITY: usize = 100;

/// The entries, oldest first, and which of them the list is standing on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Jumps {
    entries: Vec<(usize, Range)>,
    current: usize,
}

fn jumps_id() -> egui::Id {
    egui::Id::unique("just-open/helix-jumps")
}

fn tab_id() -> egui::Id {
    egui::Id::unique("just-open/helix-tab-now")
}

fn tab_request_id() -> egui::Id {
    egui::Id::unique("just-open/helix-jump-tab")
}

/// Which tab the window is showing, published each frame by `viewer_body`.
pub(crate) fn set_tab(ctx: &egui::Context, tab: usize) {
    ctx.data_mut(|data| data.insert_temp(tab_id(), tab));
}

fn tab(ctx: &egui::Context) -> usize {
    ctx.data(|data| data.get_temp::<usize>(tab_id()).unwrap_or(0))
}

fn read(ctx: &egui::Context) -> Jumps {
    ctx.data(|data| data.get_temp::<Jumps>(jumps_id()).unwrap_or_default())
}

fn write(ctx: &egui::Context, jumps: Jumps) {
    ctx.data_mut(|data| data.insert_temp(jumps_id(), jumps));
}

/// hx's `push_impl`: drop everything after the current entry, skip an entry identical to the
/// newest, and let the oldest fall out once the list is full.
fn push(jumps: &mut Jumps, jump: (usize, Range)) -> usize {
    let mut removed = 0;
    jumps.entries.truncate(jumps.current);
    if jumps.entries.last() != Some(&jump) {
        while jumps.entries.len() >= CAPACITY {
            jumps.entries.remove(0);
            removed += 1;
        }
        jumps.entries.push(jump);
        jumps.current = jumps.entries.len();
    }
    removed
}

/// Remember where a jump started, if this step is one of hx's three.
pub(crate) fn remember(ctx: &egui::Context, helix: &Helix, step: &Step) {
    let (Step::Move { motion, .. } | Step::Extend { motion, .. }) = step else {
        return;
    };
    if !matches!(motion, Motion::FileStart | Motion::FileEnd | Motion::GotoLine(_)) {
        return;
    }
    let mut jumps = read(ctx);
    push(&mut jumps, (tab(ctx), helix.range));
    write(ctx, jumps);
}

/// hx's `save_selection` (`Ctrl-s`): the selection as it stands becomes a jump target, so a later
/// `Ctrl-o` comes back to this spot without any motion having pushed an entry.
pub(crate) fn save(ctx: &egui::Context, helix: &Helix) {
    let mut jumps = read(ctx);
    push(&mut jumps, (tab(ctx), helix.range));
    write(ctx, jumps);
}

/// Ask the window to show another tab; `viewer_body` takes the request the same frame.
fn request_tab(ctx: &egui::Context, tab: usize) {
    ctx.data_mut(|data| data.insert_temp(tab_request_id(), tab));
}

/// The tab a jump asked for, taken exactly once.
pub(crate) fn take_tab(ctx: &egui::Context) -> Option<usize> {
    ctx.data_mut(|data| data.remove_temp::<usize>(tab_request_id()))
}

/// `Ctrl-o` (backward) and `Ctrl-i` (forward), transcribed from `JumpList::backward`/`forward`.
pub(crate) fn keys(ctx: &egui::Context, doc: &mut Doc, helix: &mut Helix, forward: bool) -> bool {
    let mut jumps = read(ctx);
    let now = (tab(ctx), helix.range);
    let target = if forward {
        if jumps.current + 1 < jumps.entries.len() {
            jumps.current += 1;
            jumps.entries.get(jumps.current).copied()
        } else {
            None
        }
    } else {
        let Some(mut current) = jumps.current.checked_sub(1) else {
            return false;
        };
        if jumps.current == jumps.entries.len() {
            // Standing past the end of the list: remember where that was so `C-i` can come back.
            let removed = push(&mut jumps, now);
            current = current.saturating_sub(removed);
        }
        jumps.current = current;
        // hx refuses to jump to exactly the place it is already in.
        if jumps.entries.get(jumps.current) == Some(&now) {
            jumps.current = jumps.current.saturating_sub(1);
        }
        jumps.entries.get(jumps.current).copied()
    };
    write(ctx, jumps);
    let Some((wanted, range)) = target else {
        return false;
    };
    if wanted != tab(ctx) {
        request_tab(ctx, wanted);
    }
    helix.range = range;
    super::helix_apply::sync(doc, range);
    true
}

#[cfg(test)]
#[path = "helix_jump_tests.rs"]
mod tests;
