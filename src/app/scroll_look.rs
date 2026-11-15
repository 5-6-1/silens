//! How thick the scrollbars are: a hairline at rest, a grabbable bar near the pointer.
//!
//! A 12-point track on every frame is a permanent stripe down the edge of a page that is mostly
//! empty, and the reader asked for the opposite: quiet until wanted. Both bars share this look,
//! and both widen when the pointer comes near the edge they live on, so the bar is already fat
//! by the time the reader reaches it.
//!
//! The width is eased rather than switched: a jump from 4 to 12 points reads as a flicker, and
//! 90 points per second is slow enough to be seen as the bar growing, fast enough to feel direct.

use egui::{Rect, Ui};

/// Width of the bar when nothing is near it, in points.
pub(crate) const IDLE: f32 = 4.0;

/// Width of the bar under the pointer: the width it has always had.
pub(crate) const ACTIVE: f32 = 12.0;

/// A pointer this close to an edge counts as "near the bar".
pub(crate) const EDGE: f32 = 18.0;

/// Points of growth per second while the pointer is near.
const SPEED: f32 = 90.0;

/// The eased widths of the two bars of one view.
#[derive(Clone, Copy, Default)]
pub(crate) struct Look {
    vertical: f32,
    horizontal: f32,
}

impl Look {
    /// The widths to draw with this frame: `(vertical, horizontal)`.
    pub(crate) fn update(&mut self, ui: &Ui, clip: Rect) -> (f32, f32) {
        let pointer = ui.input(|input| input.pointer.interact_pos());
        let near = |point: egui::Pos2| clip.contains(point);
        let hot_vertical =
            pointer.is_some_and(|point| near(point) && point.x >= clip.right() - EDGE);
        let hot_horizontal =
            pointer.is_some_and(|point| near(point) && point.y >= clip.bottom() - EDGE);
        let dt = ui.input(|input| input.stable_dt).min(0.1);
        let vertical = approach(self.vertical.max(IDLE), target(hot_vertical), dt);
        let horizontal = approach(self.horizontal.max(IDLE), target(hot_horizontal), dt);
        self.vertical = vertical;
        self.horizontal = horizontal;
        (vertical, horizontal)
    }
}

/// The eased widths for the view with this id, kept between frames in egui's temp store.
///
/// The viewer already has an id per document; the bar widths belong to that view and outlive a
/// frame, and the temp store is where a per-view scrap of state belongs when nothing else needs
/// to see it.
pub(crate) fn widths(ui: &Ui, clip: Rect, id: egui::Id) -> (f32, f32) {
    let key = id.with("scroll-look");
    let mut look = ui.ctx().data(|data| data.get_temp::<Look>(key)).unwrap_or_default();
    let widths = look.update(ui, clip);
    ui.ctx().data_mut(|data| data.insert_temp(key, look));
    widths
}

fn target(hot: bool) -> f32 {
    if hot { ACTIVE } else { IDLE }
}

/// Move from `current` toward `wanted`, never overshooting and never stalling below the idle
/// width (a bar that faded to nothing could not be found again).
fn approach(current: f32, wanted: f32, dt: f32) -> f32 {
    let step = SPEED * dt.max(0.0);
    let current = current.max(IDLE);
    if (wanted - current).abs() <= step {
        wanted
    } else if wanted > current {
        current + step
    } else {
        (current - step).max(IDLE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_grows_toward_the_pointer_and_stops_there() {
        let mut width = IDLE;
        for _ in 0..20 {
            width = approach(width, ACTIVE, 0.016);
        }
        assert!((width - ACTIVE).abs() < 0.01, "the bar reached its hover width, got {width}");
    }

    #[test]
    fn a_bar_shrinks_back_but_never_below_the_hairline() {
        let mut width = ACTIVE;
        for _ in 0..200 {
            width = approach(width, IDLE, 0.016);
        }
        assert!((width - IDLE).abs() < 0.01, "the bar came back to idle, got {width}");
    }

    #[test]
    fn one_frame_never_jumps_the_whole_way() {
        assert!(approach(IDLE, ACTIVE, 0.016) < ACTIVE, "growth is eased, not switched");
    }
}
