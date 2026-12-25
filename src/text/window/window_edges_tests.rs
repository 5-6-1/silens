use super::{PAINT_DUE, edge};
use std::sync::atomic::Ordering;

#[test]
fn a_corner_wins_over_an_edge() {
    let size = (800, 600);
    assert_eq!(edge(size, (2, 2), 8), Some(super::HTTOPLEFT));
    assert_eq!(edge(size, (797, 2), 8), Some(super::HTTOPRIGHT));
    assert_eq!(edge(size, (2, 597), 8), Some(super::HTBOTTOMLEFT));
    assert_eq!(edge(size, (797, 597), 8), Some(super::HTBOTTOMRIGHT));
}

#[test]
fn an_edge_away_from_the_corners_is_that_edge() {
    let size = (800, 600);
    assert_eq!(edge(size, (400, 1), 8), Some(super::HTTOP));
    assert_eq!(edge(size, (400, 598), 8), Some(super::HTBOTTOM));
    assert_eq!(edge(size, (1, 300), 8), Some(super::HTLEFT));
    assert_eq!(edge(size, (798, 300), 8), Some(super::HTRIGHT));
}

#[test]
fn the_middle_of_the_window_is_the_client() {
    assert_eq!(edge((800, 600), (400, 300), 8), None);
}

#[test]
fn the_grip_scales_with_the_display() {
    // At 200 % the reach doubles: 15 px is inside the 16 px grip, 17 px is not.
    assert_eq!(edge((800, 600), (15, 300), 16), Some(super::HTLEFT));
    assert_eq!(edge((800, 600), (17, 300), 16), None);
}

#[test]
fn one_replay_lets_exactly_one_paint_through() {
    PAINT_DUE.store(false, Ordering::Relaxed);
    assert!(!super::take_paint());
    PAINT_DUE.store(true, Ordering::Relaxed);
    assert!(super::take_paint());
    assert!(!super::take_paint(), "a second paint waits for the next replay");
}
