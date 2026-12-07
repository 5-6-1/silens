//! The source column beside a table: the record at the top of the grid is the line the column is
//! put at.
//!
//! A table row is 22 points and a source line is 18, so the two surfaces cannot scroll in step.
//! What they share is the record: whatever row the grid has brought to its top edge is the line
//! the column shows at the top, banded, so the two halves of the page name the same record.

/// A table long enough that its grid has to scroll.
fn long_table() -> String {
    let mut text = String::from("name,count\n");
    for index in 0..200 {
        text.push_str(&format!("item{index},{}\n", index * 7 % 23));
    }
    text
}

/// A tab of that table, with the table configuration in force.
fn open_table(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..Default::default()
        },
        ..Default::default()
    });
    app.active = 0;
    let table = crate::CONFIGURES
        .iter()
        .position(|configure| configure.name() == "表格")
        .expect("the table configuration");
    assert_eq!(app.chose_config(table), table, "the table was refused");
    app.set_parameter("compare", 1.0);
    app
}

/// One frame of the whole window, with the table page in force and the column showing.
fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

/// Settle the frames the column and the grid take to agree on where they are.
fn settle(ctx: &egui::Context, app: &mut crate::App, count: usize) {
    for _ in 0..count {
        frame(ctx, app, Vec::new());
    }
}

/// One wheel notch over the table, then the frames it takes the grid to stop moving.
fn wheel_over_table(ctx: &egui::Context, app: &mut crate::App, delta: f32) {
    let events = vec![
        egui::Event::PointerMoved(egui::pos2(700.0, 300.0)),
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
fn the_record_at_the_top_of_the_grid_is_the_line_the_column_shows() {
    let ctx = egui::Context::default();
    let mut app = open_table(&long_table());
    settle(&ctx, &mut app, 6);
    assert!(app.state[0].view.side.is_some(), "the source column is there");
    let row_height = crate::app::view::text_util::row_height(12.0);
    // The grid starts at its first record, so the column starts at the first line of the buffer
    // that holds one — the line after the header.
    let offset = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!((offset - row_height).abs() < 1.0, "the column starts at the first record: {offset}");
    wheel_over_table(&ctx, &mut app, -900.0);
    let moved = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!(moved > offset + row_height, "the column followed the grid down: {offset} -> {moved}");
    // A first notch lands the grid tens of records in, not at the top of the file and not past
    // its end: the column is put at the record the grid's top edge reached.
    let line = (moved / row_height).round() as usize;
    assert!((10..=60).contains(&line), "the column is at the record the grid reached: {line}");
    // A long scroll goes deep into the buffer: the column is not pinned near the top.
    wheel_over_table(&ctx, &mut app, -20_000.0);
    let deep = app.state[0].view.side.as_ref().expect("a column").offset / row_height;
    assert!(deep > 100.0, "the column went most of the way down the table: {deep}");
}
