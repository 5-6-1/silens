//! Asking the frame to put the caret in the middle of the page.
//!
//! hx centres the page on a search hit (`/`, `?`, `n`, `N`); a port that left the hit at the
//! bottom edge made the reader scroll before they could read it. The request is parked in egui
//! temp data and consumed by `viewer_follow`, one frame later at most.

use egui::Id;

fn request_id() -> Id {
    Id::unique("just-open/helix-centre")
}

/// Ask for the next drawn frame to centre the caret.
pub(crate) fn request(ctx: &egui::Context) {
    ctx.data_mut(|data| data.insert_temp(request_id(), true));
}

/// True once, for the frame that asks.
pub(crate) fn take(ctx: &egui::Context) -> bool {
    ctx.data_mut(|data| data.remove_temp::<bool>(request_id()).unwrap_or(false))
}
