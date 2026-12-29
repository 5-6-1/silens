//! Extra cursors in the ordinary key table, driven through the frame the way a reader types them.
//!
//! The extra cursors live on the tab's document, like its caret and undo history, so every frame
//! here shares one `egui::Context` only to keep the same tab and its instance alive.

use super::gui_tests::{PAD, app_with, frame};
use super::harness::row_h;
use egui::{Event, PointerButton, Pos2};

fn doc_of(app: &crate::App) -> String {
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    doc.text().into_owned()
}

fn caret_and_selection(app: &crate::App) -> (usize, Option<(usize, usize)>) {
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    (doc.caret(), doc.selection())
}

fn caret_to(app: &mut crate::App, at: usize) {
    let doc = app.state[0].edit.editor.as_mut().expect("an editor");
    doc.move_caret(at, false);
}

fn extra_cursors(app: &crate::App) -> usize {
    app.state[0].edit.editor.as_ref().expect("an editor").multi().len()
}

fn typed(ctx: &egui::Context, app: &mut crate::App, spec: &str) {
    for event in crate::app::control_keys::parse(spec).expect("the spec parses") {
        frame(ctx, app, vec![event]);
    }
}

fn click(ctx: &egui::Context, app: &mut crate::App, at: Pos2) {
    let event = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(ctx, app, Vec::new());
    frame(ctx, app, vec![Event::PointerMoved(at), event(true), event(false)]);
}

#[test]
fn ctrl_d_twice_then_typing_lands_at_both_words() {
    // `one two` and `three two`: the caret sits inside the first `two`, at byte 5.
    let ctx = egui::Context::default();
    let mut app = app_with("one two\nthree two\n");
    caret_to(&mut app, 5);
    typed(&ctx, &mut app, "C-d C-d x");
    assert_eq!(doc_of(&app), "one x\nthree x\n");
}

#[test]
fn escape_leaves_one_cursor_behind() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two\nthree two\n");
    caret_to(&mut app, 5);
    typed(&ctx, &mut app, "C-d C-d Esc x");
    assert_eq!(doc_of(&app), "one x\nthree two\n", "the second cursor was folded back");
}

#[test]
fn a_click_without_ctrl_is_one_cursor_again() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two\nthree two\n");
    caret_to(&mut app, 5);
    typed(&ctx, &mut app, "C-d C-d");
    assert_eq!(extra_cursors(&app), 1);
    // A plain click is one cursor again, the way it is in every other editor. Typing after it is
    // covered by the module's own tests; here the question is only what the pointer does.
    click(&ctx, &mut app, Pos2::new(60.0, PAD + row_h() * 2.0 + row_h() / 2.0));
    assert_eq!(extra_cursors(&app), 0, "a click that places the caret must drop the other cursors");
    assert_eq!(doc_of(&app), "one two\nthree two\n", "and it must not change one byte");
}

#[test]
fn ctrl_click_places_the_caret_like_a_click_and_probes_for_definition() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two\nthree two\n");
    caret_to(&mut app, 5);
    typed(&ctx, &mut app, "C-d C-d");
    let command = egui::Modifiers { ctrl: true, command: true, ..egui::Modifiers::NONE };
    let first = Pos2::new(80.0, PAD + row_h() * 1.5);
    let moved = Pos2::new(81.0, PAD + row_h() * 1.5);
    let plain_ctx = egui::Context::default();
    let mut plain_app = app_with("one two\nthree two\n");
    caret_to(&mut plain_app, 5);
    click(&plain_ctx, &mut plain_app, first);
    let expected = caret_and_selection(&plain_app);
    assert_ne!(expected.0, 5, "the sample click actually moves the caret");
    assert!(expected.1.is_none());
    let button = |at, pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: command,
    };
    frame(
        &ctx,
        &mut app,
        vec![Event::ModifiersChanged(command), Event::PointerMoved(first), button(first, true)],
    );
    assert_eq!(caret_and_selection(&app), expected, "the press works like an ordinary click");
    assert_eq!(extra_cursors(&app), 0);
    let asked = crate::configure::plain::session::with(&ctx, |session| session.pointer_jump.take());
    assert_eq!(asked, Some(expected.0), "the same press asks for the definition there");
    frame(&ctx, &mut app, vec![Event::PointerMoved(moved)]);
    assert_eq!(caret_and_selection(&app), expected, "holding does not extend the click");
    assert!(crate::configure::plain::session::with(&ctx, |session| session.pointer_jump.is_none()));
    frame(&ctx, &mut app, vec![button(moved, false)]);
    assert_eq!(caret_and_selection(&app), expected, "release leaves the click alone");
    assert!(crate::configure::plain::session::with(&ctx, |session| session.pointer_jump.is_none()));
    assert_eq!(doc_of(&app), "one two\nthree two\n");
}

#[test]
fn extra_cursors_leave_with_a_configuration_switch() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two\nthree two\n");
    caret_to(&mut app, 5);
    typed(&ctx, &mut app, "C-d C-d");
    assert_eq!(extra_cursors(&app), 1);
    app.choose_config(0); // Markdown still edits the document, but no longer through the plain table.
    let doc = app.state[0].edit.editor.as_ref().expect("markdown keeps the document open");
    assert!(doc.multi().is_empty(), "the old table's cursors are not carried into another config");
    assert_eq!(doc.text(), "one two\nthree two\n");
}
