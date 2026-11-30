//! Keeping the caret where the reader can see it.
//!
//! The page is taller than the window, so a caret that walks off the bottom would
//! type into a place nobody is looking at. Scrolling happens only when the caret
//! has come within one line of an edge, which leaves that line of context behind.
//! It also happens only when the caret has moved: a reader who scrolls away on
//! purpose is not dragged back by the frame that follows.

use super::flow::Drawn;

/// Whether the caret already sits inside what the reader can see, with a line to spare.
///
/// The line is what the reader gets to keep in view, so it is capped at half of
/// the room the caret has: a window shorter than the caret cannot afford it.
pub(super) fn shown(rect: egui::Rect, clip: egui::Rect, line: f32) -> bool {
    let margin = line.min((clip.height() - rect.height()) * 0.5).max(0.0);
    clip.shrink2(egui::vec2(0.0, margin)).contains_rect(rect)
}

/// Scroll the page the least it can, so the caret is a line away from either edge.
pub(super) fn follow(ui: &egui::Ui, drawn: &[Drawn], source: &str, caret: usize, line: f32) {
    // Only a caret that moved asks for the page to move with it: scrolling the wheel must not
    // be undone by the next frame, which would leave the reader unable to look anywhere else.
    let seen = ui.make_persistent_id("markdown-followed-caret");
    let moved = ui.ctx().data_mut(|data| data.get_temp::<usize>(seen) != Some(caret));
    if !moved {
        return;
    }
    ui.ctx().data_mut(|data| data.insert_temp(seen, caret));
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

#[cfg(test)]
#[path = "page_follow_tests.rs"]
mod tests;
