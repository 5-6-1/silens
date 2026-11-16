//! The ordinary keys, driven through the real viewer.
//!
//! The unit tests in `helix_tests.rs` cover the translator; these cover the path a window uses
//! (`viewer_input::keyboard` -> `helix_run::keys` -> `helix_apply`), which is where a key can
//! quietly stop reaching the translator altogether.

use egui::{Event, Pos2, Rect, vec2};

fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app
}

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = ctx.run_ui(input, |ui| app.viewer_body(ui, true));
}

fn typed(text: &str) -> Event {
    Event::Text(text.to_owned())
}

#[test]
fn h_and_l_move_the_block_one_character() {
    let ctx = egui::Context::default();
    let mut app = app_with("abcdef\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("l"), typed("l")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.selection(), Some((2, 3)), "two moves right, one character wide");
    assert_eq!(doc.text(), "abcdef\n", "moving never types");
    frame(&ctx, &mut app, vec![typed("h")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.selection(), Some((1, 2)), "one move back");
}

#[test]
fn w_selects_to_the_next_word_and_semicolon_collapses() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("w")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.selection(), Some((0, 6)), "w selects forward to the next word");
    frame(&ctx, &mut app, vec![typed(";")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(
        doc.selection(),
        Some((6, 7)),
        "; leaves the cursor on the first character it had not taken"
    );
}

#[test]
fn d_deletes_what_is_selected() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("w"), typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "beta\n", "w then d removes the word and its space");
}
#[test]
fn j_and_k_walk_the_block_down_and_up() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("j")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.line_col(doc.selection().expect("a block").0).0, 1, "j moves down a line");
    frame(&ctx, &mut app, vec![typed("k")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.line_col(doc.selection().expect("a block").0).0, 0, "k comes back up");
}

#[test]
fn shift_g_reaches_the_last_line() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("G")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    let row = doc.line_col(doc.caret()).0;
    assert!(row >= 3, "G lands on the last line, got row {row}");
}
