//! Asking the frame to put the caret in the middle of the page.
//!
//! hx centres the page on a search hit (`/`, `?`, `n`, `N`); a port that left the hit at the
//! bottom edge made the reader scroll before they could read it. The request is parked in egui
//! the tab's plain session and consumed by `viewer_follow`, one frame later at most.

use crate::configure::plain::session;

/// Ask for the next drawn frame to centre the caret.
pub(crate) fn request(ctx: &egui::Context) {
    session::with(ctx, |session| session.centre_request = true);
}

/// True once, for the frame that asks.
pub(crate) fn take(ctx: &egui::Context) -> bool {
    session::with(ctx, |session| std::mem::take(&mut session.centre_request))
}
