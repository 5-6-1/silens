//! Extra cursors in the ordinary key table, driven through the frame the way a reader types them.
//!
//! The state lives in the frame's own temp data, so every frame here shares one `egui::Context`:
//! a fresh one per call would throw the extra cursors away between keystrokes and prove nothing.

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
    assert_eq!(crate::configure::plain::keys::multi::extras(&ctx).len(), 1);
    // A plain click is one cursor again, the way it is in every other editor. Typing after it is
    // covered by the module's own tests; here the question is only what the pointer does.
    click(&ctx, &mut app, Pos2::new(60.0, PAD + row_h() * 2.0 + row_h() / 2.0));
    assert!(
        crate::configure::plain::keys::multi::extras(&ctx).is_empty(),
        "a click that places the caret must drop the other cursors"
    );
    assert_eq!(doc_of(&app), "one two\nthree two\n", "and it must not change one byte");
}

#[test]
fn ctrl_click_navigation_never_changes_the_selection_or_cursors() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two\nthree two\n");
    caret_to(&mut app, 5);
    typed(&ctx, &mut app, "C-d C-d");
    let before = caret_and_selection(&app);
    let before_extras = crate::configure::plain::keys::multi::extras(&ctx);
    let command = egui::Modifiers { ctrl: true, command: true, ..egui::Modifiers::NONE };
    let first = Pos2::new(80.0, PAD + row_h() * 1.5);
    let moved = Pos2::new(200.0, PAD + row_h() * 1.5);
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
    assert_eq!(caret_and_selection(&app), before, "press frame");
    let jump = egui::Id::unique(crate::lsp::ui::POINTER_JUMP);
    assert!(
        ctx.data_mut(|data| data.remove_temp::<usize>(jump)).is_some(),
        "the press frame asks for the definition under the pointer"
    );
    frame(&ctx, &mut app, vec![Event::PointerMoved(moved)]);
    assert_eq!(caret_and_selection(&app), before, "held frame");
    assert!(ctx.data(|data| data.get_temp::<usize>(jump)).is_none());
    frame(&ctx, &mut app, vec![button(moved, false)]);
    assert_eq!(caret_and_selection(&app), before, "release frame");
    assert!(ctx.data(|data| data.get_temp::<usize>(jump)).is_none());
    assert_eq!(crate::configure::plain::keys::multi::extras(&ctx), before_extras);
    assert_eq!(doc_of(&app), "one two\nthree two\n");
}
