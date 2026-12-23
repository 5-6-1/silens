use super::{Directory, TOP_SLACK};
use egui::{Rect, pos2, vec2};

/// The layout reports a heading's place on the screen; when scrolled by `offset` that place moves.
fn marks(tops: [f32; 3], offset: f32, viewport_top: f32) -> Vec<(usize, Rect)> {
    tops.iter()
        .enumerate()
        .map(|(index, top)| {
            let shown = top - offset + viewport_top;
            (index, Rect::from_min_size(pos2(0.0, shown), vec2(100.0, 30.0)))
        })
        .collect()
}

#[test]
fn the_highlight_follows_the_last_heading_the_reader_passed() {
    let tops = [100.0, 500.0, 900.0];
    let viewport = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 700.0));
    let mut directory = Directory::default();

    directory.observe(&marks(tops, 0.0, 0.0), 0.0, viewport);
    assert_eq!(directory.active, Some(0));
    directory.observe(&marks(tops, 250.0, 0.0), 250.0, viewport);
    assert_eq!(directory.active, Some(0));
    directory.observe(
        &marks(tops, 500.0 - TOP_SLACK + 1.0, 0.0),
        500.0 - TOP_SLACK + 1.0,
        viewport,
    );
    assert_eq!(directory.active, Some(1));
    directory.observe(&marks(tops, 900.0, 0.0), 900.0, viewport);
    assert_eq!(directory.active, Some(2));
}

#[test]
fn a_section_follows_the_scroll_offset_not_the_screen_height() {
    let tops = [20.0, 420.0, 820.0];
    let viewport = Rect::from_min_size(pos2(0.0, 200.0), vec2(800.0, 700.0));
    let mut directory = Directory::default();

    directory.observe(&marks(tops, 100.0, 200.0), 100.0, viewport);
    assert_eq!(directory.active, Some(0));
    directory.observe(&marks(tops, 420.0, 200.0), 420.0, viewport);
    assert_eq!(directory.active, Some(1));
}

#[test]
fn a_jump_is_taken_once_and_clears_when_the_reader_takes_over() {
    let mut directory = Directory::default();
    assert_eq!(directory.take_jump(), None);
    directory.jump = Some(2);
    assert_eq!(directory.take_jump(), Some(2));
    assert_eq!(directory.take_jump(), None);
}
