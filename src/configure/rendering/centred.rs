//! Where a block of content sits on a wide window.
//!
//! A table or a hex dump is a *block*: it has a width of its own, and hanging it on the top-left
//! corner of a 1400-point window leaves the reader's eye with a slab of content and a desert
//! beside it. These helpers put the block in a column of its own width, centred in the space it
//! was given, with a little air above. The CSV table and hex dump use them today.
//!
//! A column that would be wider than the space is not narrowed below it: it simply fills the
//! space, and scrolls if the content cannot shrink.

use cpui::Ui;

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
    let width = fit(ui.available_width(), wanted);
    let mut outer = ui.column().w_fill().items_center();
    if air > 0.0 {
        outer = outer.pt(air);
    }
    // The block keeps its own width and fills the height that is left, so a scroll container
    // inside it still scrolls over the remaining space.
    outer.children(|ui| {
        ui.column().w(width).h_fill().children(add);
    });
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
