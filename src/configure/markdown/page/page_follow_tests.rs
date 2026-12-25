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

#[test]
fn a_pointer_in_the_middle_does_not_move_the_page() {
    assert_eq!(super::dragged(pos2(200.0, 200.0), clip()), 0.0);
}

#[test]
fn a_pointer_past_the_bottom_edge_walks_the_page_down() {
    // Negative, because `scroll_with_delta` moves the content up for a negative value.
    assert!(super::dragged(pos2(200.0, 299.0), clip()) < 0.0);
    assert_eq!(super::dragged(pos2(200.0, 310.0), clip()), -24.0);
}

#[test]
fn a_pointer_above_the_top_edge_walks_the_page_up() {
    assert!(super::dragged(pos2(200.0, 101.0), clip()) > 0.0);
    assert_eq!(super::dragged(pos2(200.0, 90.0), clip()), 24.0);
}

#[test]
fn the_further_past_the_edge_the_pointer_goes_the_faster_it_walks() {
    let edge = super::dragged(pos2(200.0, 299.0), clip()).abs();
    let beyond = super::dragged(pos2(200.0, 320.0), clip()).abs();
    assert!(beyond > edge);
}

#[test]
fn a_window_with_no_middle_to_stand_in_never_walks() {
    let flat = Rect::from_min_max(pos2(0.0, 100.0), pos2(400.0, 140.0));
    assert_eq!(super::dragged(pos2(200.0, 101.0), flat), 0.0);
    assert_eq!(super::dragged(pos2(200.0, 139.0), flat), 0.0);
}
