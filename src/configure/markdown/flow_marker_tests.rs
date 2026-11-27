use super::*;

fn palette() -> crate::theme::Palette {
    *crate::theme::active()
}

/// A bullet is a shape the page draws, so it is the same dot whatever the font falls back to.
#[test]
fn a_bullet_is_a_round_dot_of_the_text_colour() {
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(16.0, 13.0));
    let shapes = shapes(rect, false, &palette());
    match shapes.as_slice() {
        [egui::Shape::Circle(dot)] => {
            assert_eq!(dot.fill, crate::theme::active().text, "the dot is the text's colour");
            assert!((dot.radius - 2.47).abs() < 0.05, "a fifth of the line: {}", dot.radius);
            assert!((dot.center.y - rect.center().y).abs() < 0.1, "the dot sits on the line");
        }
        other => panic!("one filled dot expected, got {other:?}"),
    }
}

/// A nested item shows a ring instead, so the two levels read apart at a glance.
#[test]
fn a_nested_bullet_is_a_ring() {
    let rect = egui::Rect::from_min_size(egui::pos2(24.0, 20.0), egui::vec2(16.0, 13.0));
    let shapes = shapes(rect, true, &palette());
    match shapes.as_slice() {
        [egui::Shape::Circle(ring)] => {
            assert_eq!(ring.fill, egui::Color32::TRANSPARENT, "a ring is not filled");
            assert!((ring.stroke.width - 1.1).abs() < 0.01, "a hairline: {}", ring.stroke.width);
            assert!(ring.radius > 2.9, "a ring shows its hole: {}", ring.radius);
        }
        other => panic!("one ring expected, got {other:?}"),
    }
}

/// The dot grows with the line it stands on, so a larger body size gets a larger bullet.
#[test]
fn the_dot_grows_with_the_line() {
    let small = shapes(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(16.0, 13.0)),
        false,
        &palette(),
    );
    let large = shapes(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(24.0, 20.0)),
        false,
        &palette(),
    );
    let radius = |shapes: &[egui::Shape]| match &shapes[0] {
        egui::Shape::Circle(dot) => dot.radius,
        other => panic!("a dot expected, got {other:?}"),
    };
    assert!(radius(&large) > radius(&small), "a larger line takes a larger dot");
}
