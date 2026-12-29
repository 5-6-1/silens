//! Keeping the caret where the reader can see it.
//!
//! The page is taller than the window, so a caret that walks off the bottom would
//! type into a place nobody is looking at. Scrolling happens only when the caret
//! has come within one line of an edge, which leaves that line of context behind.
//! It also happens only when the caret has moved: a reader who scrolls away on
//! purpose is not dragged back by the frame that follows.

use super::flow::Drawn;

/// How wide the band at each edge of the window is that asks the page to keep walking.
///
/// It is also the fastest the page walks: the pointer has to leave the band before it can go any
/// quicker, so a reader holding still on the edge gets a slow crawl rather than a jump.
const EDGE: f32 = 24.0;

/// Whether the caret already sits inside what the reader can see, with a line to spare.
///
/// The line is what the reader gets to keep in view, so it is capped at half of
/// the room the caret has: a window shorter than the caret cannot afford it.
pub(super) fn shown(rect: egui::Rect, clip: egui::Rect, line: f32) -> bool {
    let margin = line.min((clip.height() - rect.height()) * 0.5).max(0.0);
    clip.shrink2(egui::vec2(0.0, margin)).contains_rect(rect)
}

/// How far the page should walk this frame while a selection is being dragged.
///
/// A drag only ever reaches the bytes it can see: the page answers a pointer inside its own
/// column, and past the edge of the window there is no column left to answer with. The band
/// inside each edge is therefore a request to keep walking, and how far past the edge the
/// pointer has gone sets the pace — resting on the edge creeps, dragging beyond the window runs.
///
/// The sign is the one `Ui::scroll_with_delta` wants: a positive value moves the content down,
/// which is what a pointer held above the top edge is asking for. Zero means "the pointer is
/// somewhere in the middle, leave the page where it is".
pub(super) fn dragged(pointer: egui::Pos2, clip: egui::Rect) -> f32 {
    // A window no taller than the two bands has no middle to be in, and no room to walk in.
    if clip.height() <= EDGE * 2.0 {
        return 0.0;
    }
    let past = if pointer.y < clip.top() + EDGE {
        pointer.y - (clip.top() + EDGE)
    } else if pointer.y > clip.bottom() - EDGE {
        pointer.y - (clip.bottom() - EDGE)
    } else {
        return 0.0;
    };
    (-past).clamp(-EDGE, EDGE)
}

/// The page's scroll bookkeeping: where it was drawn, how far a drag asked it to walk, and which
/// caret it followed last. It lives on the page, so it is dropped with the configuration session.
#[derive(Default)]
pub(super) struct Follow {
    /// Where the scrolling area's window was this frame.
    ///
    /// The page answers presses after the scrolling area has closed, so it cannot read the viewport
    /// from its own `Ui`: the drawing pass records the rectangle here for it to pick up.
    viewport: Option<egui::Rect>,
    /// How far the drag asked the page to walk, waiting for the next drawing pass to move it.
    walk: f32,
    /// The caret that was followed last, so scrolling away by hand is not undone by the next frame.
    seen_caret: Option<usize>,
}

impl Follow {
    /// Record the window the page is drawn into, for the press handling that runs after it.
    pub(super) fn remember(&mut self, viewport: egui::Rect) {
        self.viewport = Some(viewport);
    }

    /// Take what the last frame's drag asked for, and move the page by it.
    ///
    /// The scrolling area reads this before it draws, so the request is one frame old: the press
    /// that asked for it was answered after the page had already been laid out.
    pub(super) fn walk(&mut self, ui: &egui::Ui) {
        let delta = std::mem::take(&mut self.walk);
        if delta != 0.0 {
            ui.scroll_with_delta(egui::vec2(0.0, delta));
        }
    }

    /// A drag that has reached the edge of the window asks the page to keep walking.
    ///
    /// Nothing else would: the pointer is holding still, so no event arrives and no frame is drawn,
    /// and the selection would stop at the last line that happened to be on screen.
    pub(super) fn keep_walking(&mut self, ui: &egui::Ui, pointer: egui::Pos2) {
        let Some(viewport) = self.viewport else {
            return;
        };
        let delta = dragged(pointer, viewport);
        if delta == 0.0 {
            return;
        }
        self.walk = delta;
        ui.ctx().request_repaint();
    }

    /// Scroll the page the least it can, so the caret is a line away from either edge.
    pub(super) fn follow(
        &mut self, ui: &egui::Ui, drawn: &[Drawn], source: &str, caret: usize, line: f32,
    ) {
        // Only a caret that moved asks for the page to move with it: scrolling the wheel must not
        // be undone by the next frame, which would leave the reader unable to look anywhere else.
        let moved = self.seen_caret != Some(caret);
        if !moved {
            return;
        }
        self.seen_caret = Some(caret);
        let Some(rect) = super::caret::caret(drawn, source, caret) else {
            return;
        };
        if shown(rect, ui.clip_rect(), line) {
            return;
        }
        // `None` asks for the smallest move that brings the rectangle in, and the one line added
        // around it is what the reader gets to keep in view. The move is not animated: an animation
        // only advances while the window keeps repainting, and a page that has gone quiet would
        // stop halfway down.
        ui.scroll_to_rect_animation(
            rect.expand2(egui::vec2(0.0, line)),
            None,
            egui::style::ScrollAnimation::none(),
        );
    }
}

impl super::page::Page {
    /// Follow the caret after this frame's layout, using the page's own scroll bookkeeping.
    pub(super) fn follow_caret(&mut self, ui: &egui::Ui, source: &str, caret: usize, line: f32) {
        self.follow.follow(ui, &self.drawn, source, caret, line);
    }
}

#[cfg(test)]
#[path = "page_follow_tests.rs"]
mod tests;
