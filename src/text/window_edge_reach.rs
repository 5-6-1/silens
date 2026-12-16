//! How close the pointer is to an edge the window manager lets the reader drag.
//!
//! A moving pointer near a border is about to start a resize: the frame loop stays warm while it
//! is there so the first `WM_SIZE` lands while the window is still on the frame it asked for.
//! Nothing is painted while the pointer is parked, which is why movement is tested too.

/// How close to a border, in logical pixels, a pointer can be while it is about to drag one.
pub(crate) const REACH: f32 = 12.0;

/// Whether `pointer` is within [`REACH`] of one of `rect`'s four borders.
pub(crate) fn near_edge(pointer: egui::Pos2, rect: egui::Rect) -> bool {
    let left = (pointer.x - rect.left()).abs();
    let right = (rect.right() - pointer.x).abs();
    let top = (pointer.y - rect.top()).abs();
    let bottom = (rect.bottom() - pointer.y).abs();
    left.min(right).min(top).min(bottom) < REACH
}

#[cfg(test)]
mod test {
    use super::{REACH, near_edge};
    use egui::{Pos2, Rect};

    #[test]
    fn sees_every_border_and_nothing_far_away() {
        let rect = Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(500.0, 400.0));
        assert!(near_edge(Pos2::new(100.0 + REACH - 1.0, 200.0), rect));
        assert!(near_edge(Pos2::new(500.0 - REACH + 1.0, 200.0), rect));
        assert!(near_edge(Pos2::new(300.0, 100.0 + REACH - 1.0), rect));
        assert!(near_edge(Pos2::new(300.0, 400.0 - REACH + 1.0), rect));
        assert!(!near_edge(Pos2::new(300.0, 250.0), rect));
        assert!(!near_edge(Pos2::new(100.0 + REACH, 200.0), rect));
    }
}
