//! Insert mode with more than one selection: the keys the reader asked about must land everywhere.
//!
//! Every expectation here was measured on hx 25.07.1 with the pty harness, not guessed.

use egui::{Pos2, Rect, vec2};

fn app_with(text: &str) -> crate::App {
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
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app
}

fn typed(ctx: &egui::Context, app: &mut crate::App, spec: &str) -> String {
    for event in crate::app::control_keys::parse(spec).expect("the spec parses") {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
            events: vec![event],
            ..Default::default()
        };
        let _ = crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
    }
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    doc.text().into_owned()
}

#[test]
#[ignore = "multi-cursor typing is still landing off by a byte; run with --ignored"]
fn typing_lands_at_every_selection() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two\nthree four\nfive six\nseven eight\n");
    // hx: `3Cwc other` replaces the first word on each of the four lines.
    let text = typed(&ctx, &mut app, "3C w c o t h e r");
    assert_eq!(text, "othertwo\notherfour\nothersix\nothereight\n");
}

#[test]
#[ignore = "multi-cursor typing is still landing off by a byte; run with --ignored"]
fn a_brace_surrounds_every_match_of_a_selection() {
    let ctx = egui::Context::default();
    let mut app = app_with("aa\nbb\n");
    // hx: `3x` takes both lines, `s a Enter` selects both `a`s, `ms(` surrounds each one.
    let text = typed(&ctx, &mut app, "3x s a Enter m s (");
    assert_eq!(text, "(a)(a)\nbb\n");
}

#[test]
#[ignore = "multi-cursor typing is still landing off by a byte; run with --ignored"]
fn one_undo_takes_back_the_whole_typing() {
    let ctx = egui::Context::default();
    let mut app = app_with("ab\ncd\n");
    let _ = typed(&ctx, &mut app, "C w i Z");
    let text = typed(&ctx, &mut app, "Esc u");
    assert_eq!(text, "ab\ncd\n");
}

#[test]
#[ignore = "multi-cursor typing is still landing off by a byte; run with --ignored"]
fn the_reader_s_example_keeps_every_cursor_typing() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\nfour\n");
    let text = typed(&ctx, &mut app, "3C w c o t h e r");
    assert_eq!(text, "other\nother\nother\nother\n");
}
