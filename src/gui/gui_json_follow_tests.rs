//! The source column beside a JSON tree: the node at the top of the tree is the line the column is
//! put at.
//!
//! The tree is drawn from parsed values, so there is no rectangle per byte of the source. What the
//! page has is the path of every node it drew and a scan of the text that says which bytes each
//! path came from; putting the two together is what lets the column name the same node the tree's
//! top edge reaches.

/// An object with enough keys that its tree has to scroll.
fn long_json() -> String {
    let mut text = String::from("{\n");
    for index in 0..200 {
        let comma = if index == 199 { "" } else { "," };
        text.push_str(&format!("  \"k{index:03}\": {index}{comma}\n"));
    }
    text.push_str("}\n");
    text
}

/// A tab of that JSON, with the JSON configuration in force and the column showing.
fn open_json(text: &str) -> crate::App {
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
    let json = crate::CONFIGURES
        .iter()
        .position(|configure| configure.name() == "JSON")
        .expect("the JSON configuration");
    assert_eq!(app.chose_config(json), json, "the JSON was refused");
    app.set_parameter("compare", 1.0);
    app
}

/// One frame of the whole window, with the JSON page in force and the column showing.
fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

/// Settle the frames the column and the tree take to agree on where they are.
fn settle(ctx: &egui::Context, app: &mut crate::App, count: usize) {
    for _ in 0..count {
        frame(ctx, app, Vec::new());
    }
}

/// One wheel notch over the tree, then the frames it takes the tree to stop moving.
fn wheel_over_tree(ctx: &egui::Context, app: &mut crate::App, delta: f32) {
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
fn the_node_at_the_top_of_the_tree_is_the_line_the_column_shows() {
    let ctx = egui::Context::default();
    let mut app = open_json(&long_json());
    settle(&ctx, &mut app, 6);
    assert!(app.state[0].view.side.is_some(), "the source column is there");
    let row_height = crate::app::view::text_util::row_height(12.0);
    // The tree starts at its root, which is written on the first line of the buffer.
    let offset = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!(offset < 1.0, "the column starts at the root: {offset}");
    wheel_over_tree(&ctx, &mut app, -600.0);
    let moved = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!(moved > offset + row_height, "the column followed the tree down: {offset} -> {moved}");
    // The tree is one key per line starting at the second line, so the line the column went to is
    // the key the tree's top edge reached.
    let line = (moved / row_height).round() as usize;
    assert!((5..=80).contains(&line), "the column is at the key the tree reached: {line}");
    // A long scroll goes deep into the buffer: the column is not pinned near the top.
    for _ in 0..8 {
        wheel_over_tree(&ctx, &mut app, -600.0);
    }
    let deep = app.state[0].view.side.as_ref().expect("a column").offset / row_height;
    assert!(deep > 120.0, "the column went most of the way down the tree: {deep}");
}

#[test]
fn the_column_stays_where_a_reader_put_it_while_the_tree_stands_still() {
    let ctx = egui::Context::default();
    let mut app = open_json(&long_json());
    settle(&ctx, &mut app, 6);
    wheel_over_tree(&ctx, &mut app, -600.0);
    let moved = app.state[0].view.side.as_ref().expect("a column").offset;
    // The reader scrolls the column itself: the tree has not moved, so the column must not be
    // dragged back to the node its top edge still names.
    let events = vec![
        egui::Event::PointerMoved(egui::pos2(150.0, 300.0)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::default(),
        },
    ];
    frame(&ctx, &mut app, events);
    settle(&ctx, &mut app, 10);
    let after = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!(after > moved + 100.0, "the column scrolled on its own: {moved} -> {after}");
}
