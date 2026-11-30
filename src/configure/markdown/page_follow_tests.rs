use super::shown;
use egui::{Rect, pos2, vec2};

const LINE: f32 = 20.0;

fn clip() -> Rect {
    Rect::from_min_max(pos2(0.0, 100.0), pos2(400.0, 300.0))
}

fn caret_at(y: f32) -> Rect {
    Rect::from_min_size(pos2(50.0, y), vec2(1.5, LINE))
}

#[test]
fn a_caret_in_the_middle_is_left_alone() {
    assert!(shown(caret_at(200.0), clip(), LINE));
}

#[test]
fn a_caret_one_line_from_the_bottom_asks_for_a_scroll() {
    assert!(!shown(caret_at(272.0), clip(), LINE));
}

#[test]
fn a_caret_one_line_from_the_top_asks_for_a_scroll() {
    assert!(!shown(caret_at(102.0), clip(), LINE));
}

#[test]
fn a_caret_below_the_window_asks_for_a_scroll() {
    assert!(!shown(caret_at(420.0), clip(), LINE));
}

#[test]
fn a_window_barely_taller_than_the_caret_keeps_only_the_room_it_has() {
    // Four points of slack for a twenty point line: half of it is all the margin can be,
    // so a caret that already sits two points in is shown rather than scrolled to.
    let tight = Rect::from_min_max(pos2(0.0, 100.0), pos2(400.0, 124.0));
    assert!(shown(caret_at(102.0), tight, LINE));
    assert!(!shown(caret_at(100.0), tight, LINE));
}
