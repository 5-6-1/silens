//! The prompt row under the status strip, driven the way the frame drives it.
//!
//! hx parks a half-typed command in a row of its own (`2g`, `f`); the failure this guards against
//! is the row being drawn but never fed, so a reader typing `2g` sees nothing and assumes the key
//! was lost. The keys go through `helix_run::keys`, not straight into the state, so the test
//! covers the path that a real frame takes.

use egui::{Pos2, Rect, vec2};

pub(super) fn texts(output: &egui::FullOutput) -> Vec<String> {
    fn walk(shape: &egui::epaint::Shape, words: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => words.push(text.galley.text().to_owned()),
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    walk(shape, words);
                }
            }
            _ => {}
        }
    }
    let mut words = Vec::new();
    for clipped in &output.shapes {
        walk(&clipped.shape, &mut words);
    }
    words
}

pub(super) fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        events,
        ..Default::default()
    }
}

#[test]
fn the_status_bar_shows_the_keys_a_command_is_waiting_for() {
    let ctx = egui::Context::default();
    let mut app = crate::gui::harness::app_with("one two three\n");
    app.ensure_instance();
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());

    let keys = input(vec![egui::Event::Text("2".to_owned()), egui::Event::Text("g".to_owned())]);
    let output = crate::test_frame::run(&ctx, keys, |ui| {
        let session = app.session_mut().expect("a mode session");
        crate::app::helix_run::publish(session, true);
        crate::app::helix_run::keys(ui.ctx(), session, &mut doc);
        let rect = ui.max_rect();
        app.status_strip(ui.ctx(), rect);
    });
    let words = texts(&output);
    assert!(
        words.iter().any(|word| word == "2g"),
        "the count and the prefix are not shown as typed: {words:?}"
    );
}

#[test]
fn a_finished_command_leaves_the_prompt_row_empty() {
    let ctx = egui::Context::default();
    let mut app = crate::gui::harness::app_with("one two three\n");
    app.ensure_instance();
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());

    // The whole command in one frame: `2` and `l` move two characters and nothing is left over.
    let keys = input(vec![egui::Event::Text("2".to_owned()), egui::Event::Text("l".to_owned())]);
    let output = crate::test_frame::run(&ctx, keys, |ui| {
        let session = app.session_mut().expect("a mode session");
        crate::app::helix_run::publish(session, true);
        crate::app::helix_run::keys(ui.ctx(), session, &mut doc);
        let rect = ui.max_rect();
        app.hints_strip(ui.ctx(), rect);
    });
    assert!(texts(&output).is_empty(), "a completed command left a hint behind");
}
