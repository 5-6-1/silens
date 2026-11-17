//! The prompt row under the status strip, driven the way the frame drives it.
//!
//! hx parks a half-typed command in a row of its own (`2g`, `f`); the failure this guards against
//! is the row being drawn but never fed, so a reader typing `2g` sees nothing and assumes the key
//! was lost. The keys go through `helix_run::keys`, not straight into the state, so the test
//! covers the path that a real frame takes.

use egui::{Pos2, Rect, vec2};

fn texts(output: &egui::FullOutput) -> Vec<String> {
    let mut words = Vec::new();
    for clipped in &output.shapes {
        if let egui::epaint::Shape::Text(text) = &clipped.shape {
            words.push(text.galley.text().to_owned());
        }
    }
    words
}

fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        events,
        ..Default::default()
    }
}

#[test]
fn the_prompt_row_shows_the_keys_a_command_is_waiting_for() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());

    let keys = input(vec![egui::Event::Text("2".to_owned()), egui::Event::Text("g".to_owned())]);
    let output = crate::test_frame::run(&ctx, keys, |ui| {
        crate::app::helix_run::publish(ui.ctx(), true);
        crate::app::helix_run::keys(ui, &mut doc);
        let rect = ui.max_rect();
        app.hints_strip(ui.ctx(), rect);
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
    let mut app = crate::App::new();
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());

    // The whole command in one frame: `2` and `l` move two characters and nothing is left over.
    let keys = input(vec![egui::Event::Text("2".to_owned()), egui::Event::Text("l".to_owned())]);
    let output = crate::test_frame::run(&ctx, keys, |ui| {
        crate::app::helix_run::publish(ui.ctx(), true);
        crate::app::helix_run::keys(ui, &mut doc);
        let rect = ui.max_rect();
        app.hints_strip(ui.ctx(), rect);
    });
    assert!(texts(&output).is_empty(), "a completed command left a hint behind");
}
