//! The task box: a ring, and a tick inside it when the item is done.

use super::*;

/// The palette the page would draw with.
fn palette() -> crate::theme::Palette {
    *crate::theme::active()
}

fn rect() -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(18.0, 22.0))
}

#[test]
fn an_open_box_is_one_ring() {
    let shapes = shapes(rect(), false, &palette());
    assert_eq!(shapes.len(), 1, "an open box is a ring and nothing else");
    let egui::Shape::Circle(circle) = &shapes[0] else {
        panic!("the ring should be a circle, not a square: {:?}", shapes[0]);
    };
    assert!(
        (circle.radius - 7.0).abs() < 0.6,
        "the ring fills the bullet's room but keeps its air: {}",
        circle.radius
    );
    assert_eq!(circle.stroke.width, 1.2);
}

#[test]
fn a_done_box_adds_a_tick() {
    let shapes = shapes(rect(), true, &palette());
    assert_eq!(shapes.len(), 2, "a done box is a ring and a tick");
    let egui::Shape::Path(tick) = &shapes[1] else {
        panic!("the tick should be a path: {:?}", shapes[1]);
    };
    assert_eq!(tick.points.len(), 3, "the tick is two strokes: down, then up");
    assert_eq!(tick.stroke.width, 1.6);
    let ring = shapes[0].visual_bounding_rect();
    assert!(
        ring.contains(tick.points[1]),
        "the tick turns inside the ring: {:?} in {ring:?}",
        tick.points[1]
    );
}

#[test]
fn the_box_stays_a_circle_in_a_wide_bullet() {
    let wide = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(40.0, 16.0));
    let egui::Shape::Circle(circle) = &shapes(wide, false, &palette())[0] else {
        panic!("a wide bullet still shows a circle");
    };
    assert!(
        (circle.radius - 7.2).abs() < 0.6,
        "the ring follows the height, not the width: {}",
        circle.radius
    );
    assert!(
        (circle.center.x - 20.0).abs() < 0.1,
        "and it sits in the middle of the room it was given"
    );
}
