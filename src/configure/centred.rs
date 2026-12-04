//! Where a block of content sits on a wide window.
//!
//! A table, a hex dump or a picture is a *block*: it has a width of its own, and hanging it on
//! the top-left corner of a 1400-point window leaves the reader's eye with a slab of content and
//! a desert beside it. These helpers put the block in a column of its own width, centred in the
//! space it was given, with a little air above — the way every other viewer of a picture or a
//! table shows it.
//!
//! A column that would be wider than the space is not narrowed below it: it simply fills the
//! space, and scrolls if the content cannot shrink.

use egui::Ui;

/// Air above a block, so a table is not glued to the top edge of the window.
pub(crate) const AIR: f32 = 18.0;

/// The width the block occupies: its own width, but never more than the space it was given.
pub(crate) fn fit(available: f32, wanted: f32) -> f32 {
    if !wanted.is_finite() || wanted <= 0.0 {
        return available.max(1.0);
    }
    wanted.min(available.max(1.0))
}

/// The left edge of a column of `width` centred in `available`, never negative.
pub(crate) fn left(available: f32, width: f32) -> f32 {
    ((available - width) * 0.5).max(0.0)
}

/// Draw `add` in a column of `wanted` width, centred, above `air` of empty space.
///
/// The vertical scroll of the caller is kept: the column is as tall as what is left of the space,
/// so a `ScrollArea` inside it still scrolls the whole remaining height.
pub(crate) fn column(ui: &mut Ui, wanted: f32, air: f32, add: impl FnOnce(&mut Ui)) {
    let available = ui.available_size();
    if air > 0.0 {
        ui.add_space(air);
    }
    let space = egui::vec2(available.x.max(1.0), (available.y - air).max(1.0));
    let width = fit(space.x, wanted);
    let rect = egui::Rect::from_min_size(
        egui::pos2(ui.cursor().min.x + left(space.x, width), ui.cursor().min.y),
        egui::vec2(width, space.y),
    );
    // Top-down whatever the caller's layout is: a caption above a table has to stack, and a
    // page wrapped in a horizontal row would otherwise put them side by side.
    let mut child = ui.new_child(
        egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(rect));
    add(&mut child);
}

#[cfg(test)]
mod centred_tests {
    use super::*;

    #[test]
    fn a_narrow_block_keeps_its_own_width_and_sits_in_the_middle() {
        assert_eq!(fit(1000.0, 400.0), 400.0);
        assert_eq!(left(1000.0, 400.0), 300.0);
    }

    #[test]
    fn a_wide_block_fills_the_space_and_has_no_left_margin() {
        assert_eq!(fit(600.0, 2400.0), 600.0);
        assert_eq!(left(600.0, 600.0), 0.0);
    }

    #[test]
    fn an_unmeasured_block_fills_the_space_rather_than_collapsing() {
        assert_eq!(fit(800.0, f32::INFINITY), 800.0);
        assert_eq!(fit(800.0, 0.0), 800.0);
    }
}
