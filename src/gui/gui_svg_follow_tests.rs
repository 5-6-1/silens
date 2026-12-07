//! The source column beside a picture: the shape at the top edge of the drawing is the element the
//! column points at.
//!
//! A rasterised picture has no rectangle per byte, so the page keeps two readings of the file: the
//! bytes each named element was written from, and the box it occupies in the file's own units.
//! Laying those boxes over the drawn picture is what turns "the shape under the edge" into a line.

/// An SVG tall enough to scroll, with twenty named rectangles in a column.
fn tall_svg() -> String {
    // Short enough that the raster stays inside what a texture may be: a taller file would be
    // refused by the painter long before the column could be asked about it.
    let mut text = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"300\" height=\"600\" \
         viewBox=\"0 0 300 600\">\n",
    );
    for index in 0..20 {
        text.push_str(&format!(
            "  <rect id=\"box{index:02}\" x=\"20\" y=\"{}\" width=\"260\" height=\"25\"/>\n",
            index * 30
        ));
    }
    text.push_str("</svg>\n");
    text
}

/// A tab of that drawing, with the compare column showing.
///
/// Each case writes its own file: tests run side by side, and two cases sharing one path would
/// rasterise whichever of them happened to write last.
fn open_svg(name: &str, text: &str) -> crate::App {
    let dir = std::env::temp_dir().join("just-open-svg-follow");
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    let path = dir.join(name);
    std::fs::write(&path, text).expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    app.set_parameter("compare", 1.0);
    app
}

/// One frame of the whole window.
fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn settle(ctx: &egui::Context, app: &mut crate::App, count: usize) {
    for _ in 0..count {
        frame(ctx, app, Vec::new());
    }
}

/// One wheel notch over the picture, then the frames it takes it to stop moving.
fn wheel_over_picture(ctx: &egui::Context, app: &mut crate::App, delta: f32) {
    let events = vec![
        egui::Event::PointerMoved(egui::pos2(650.0, 300.0)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, delta),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::default(),
        },
    ];
    frame(ctx, app, events);
    settle(ctx, app, 10);
}

#[test]
fn the_shape_at_the_top_of_the_drawing_is_the_line_the_column_shows() {
    let ctx = egui::Context::default();
    let mut app = open_svg("tall.svg", &tall_svg());
    settle(&ctx, &mut app, 6);
    assert!(app.state[0].view.side.is_some(), "the source column is there");
    let row_height = crate::app::view::text_util::row_height(12.0);
    // The first rectangle is written on the second line, below the `<svg>` line.
    let offset = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!((offset - row_height).abs() < 1.0, "the column starts at the first shape: {offset}");
    wheel_over_picture(&ctx, &mut app, -400.0);
    let moved = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!(moved > offset + row_height, "the column followed the drawing: {offset} -> {moved}");
    let line = (moved / row_height).round() as usize;
    assert!((2..=20).contains(&line), "the column is at a shape further down: {line}");
}

#[test]
fn a_drawing_that_does_not_scroll_leaves_the_column_at_its_first_shape() {
    let ctx = egui::Context::default();
    // One rectangle only: nothing to scroll past, so the column keeps naming it.
    let mut text = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"300\" height=\"60\" \
         viewBox=\"0 0 300 60\">\n",
    );
    text.push_str("  <rect id=\"only\" x=\"0\" y=\"0\" width=\"300\" height=\"60\"/>\n</svg>\n");
    let mut app = open_svg("one.svg", &text);
    settle(&ctx, &mut app, 6);
    let offset = app.state[0].view.side.as_ref().expect("a column").offset;
    wheel_over_picture(&ctx, &mut app, -400.0);
    let after = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!((after - offset).abs() < 1.0, "the column stayed: {offset} -> {after}");
}
