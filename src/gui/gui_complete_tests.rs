//! The completion list, driven by real frames.
//!
//! The engine has its own tests; these pin the part that only a frame can show: which keys the
//! list takes, and what the document looks like after it takes them. The bug this guards against
//! was a Tab that both accepted a candidate *and* reached the editor, so "alp" became
//! "    use std::falpha" — the candidate went in at the wrong offset because the indentation had
//! already moved the text under it.

use egui::{Event, Key, Modifiers, Pos2, Rect, vec2};

/// A fixture directory that cannot collide with another test's.
fn fixture_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    dir
}

/// One frame of the real window: the action layer's keys, then the body. The order matters —
/// `handle_keys` runs before the body takes the completion list's keys out of the frame.
fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| {
        app.handle_keys(ui.ctx());
        app.viewer_body(ui, true);
    });
}

/// A press of one key, with no modifiers.
fn press(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

/// A frame, then the caret at `at` — the tests care about the list, not about where a click lands.
fn frame_at(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>, at: usize) {
    frame(ctx, app, events);
    let doc = app.state[0].edit.editor.as_mut().expect("a model");
    doc.move_caret(at, false);
}

/// A document with "alp" typed at the end of the first line, and the list open on it.
fn typed() -> (egui::Context, crate::App) {
    let path = fixture_dir("just-open-complete").join("typed.rs");
    std::fs::write(&path, "use std::fmt;\nfn alpha() -> usize { 1 }\n").expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    let ctx = egui::Context::default();
    // One frame builds the model; the next two type into it.
    frame_at(&ctx, &mut app, Vec::new(), 13);
    frame(&ctx, &mut app, vec![Event::Text(" al".to_owned())]);
    frame(&ctx, &mut app, vec![Event::Text("p".to_owned())]);
    (ctx, app)
}

/// The text and caret of the only tab.
fn state(app: &crate::App) -> (String, usize) {
    let doc = app.state[0].edit.editor.as_ref().expect("a model");
    (doc.text().into_owned(), doc.caret())
}

#[test]
fn a_tab_takes_the_candidate_and_nothing_else() {
    let (ctx, mut app) = typed();
    let (before, caret) = state(&app);
    assert_eq!(before.lines().next(), Some("use std::fmt; alp"), "the typing landed");
    assert_eq!(caret, 17);
    assert!(app.state[0].view.complete.open, "the list is up for \"alp\"");
    assert_eq!(app.state[0].view.complete.items[0].text, "alpha");

    frame(&ctx, &mut app, vec![press(Key::Tab)]);

    let (after, caret) = state(&app);
    assert_eq!(
        after.lines().next(),
        Some("use std::fmt; alpha"),
        "one word, and no indentation of the line"
    );
    assert_eq!(caret, 19, "the caret sits after the inserted word");
    assert!(!app.state[0].view.complete.open, "the list is gone");
}

#[test]
fn a_tab_that_indents_is_still_a_tab_without_a_list() {
    let path = fixture_dir("just-open-complete").join("plain.rs");
    std::fs::write(&path, "use std::fmt;\n").expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    let ctx = egui::Context::default();
    frame_at(&ctx, &mut app, Vec::new(), 0);
    frame(&ctx, &mut app, vec![press(Key::Tab)]);
    let (text, caret) = state(&app);
    assert_eq!(text.lines().next(), Some("    use std::fmt;"), "indentation still works, once");
    assert_eq!(caret, 4, "the caret stays after the step it just inserted, not at the line end");
}

/// Stepping through history is not typing, so a list must not open on it.
///
/// The report: in the middle of a string, space then Backspace behaved — no list — but
/// space then Ctrl+Z popped a word list out of nowhere.
#[test]
fn an_undo_does_not_open_a_list() {
    let path = fixture_dir("just-open-complete").join("undone.rs");
    std::fs::write(&path, "use std::fmt;\nfn alpha() -> usize { 1 }\n").expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    let ctx = egui::Context::default();
    frame_at(&ctx, &mut app, Vec::new(), 13);
    // A space, then the undo that takes it back: the caret lands right after "fmt;".
    frame(&ctx, &mut app, vec![Event::Text(" ".to_owned())]);
    frame(&ctx, &mut app, undo());
    assert!(!app.state[0].view.complete.open, "undo opened {:?}", app.state[0].view.complete.items);
}

/// The two events a Ctrl+Z press takes: the modifier change is what egui reads, and a
/// `Key` event alone leaves `modifiers.command` false.
fn undo() -> Vec<Event> {
    let ctrl = Modifiers { command: true, ..Modifiers::NONE };
    vec![
        Event::ModifiersChanged(ctrl),
        Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: ctrl,
        },
    ]
}

#[test]
fn a_tab_away_from_the_margin_steps_in_where_the_caret_is() {
    // JetBrains' Tab is an insert, not a line operation: at the end of a line it leaves spaces
    // there, and the caret keeps the place it had.
    let path = fixture_dir("just-open-complete").join("tail.rs");
    std::fs::write(&path, "use std::fmt;\n").expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    let ctx = egui::Context::default();
    frame_at(&ctx, &mut app, Vec::new(), 13);
    frame(&ctx, &mut app, vec![press(Key::Tab)]);
    let (text, caret) = state(&app);
    assert_eq!(text.lines().next(), Some("use std::fmt;    "));
    assert_eq!(caret, 17);
}

#[test]
fn escape_leaves_the_text_alone() {
    let (ctx, mut app) = typed();
    let (before, _) = state(&app);
    frame(&ctx, &mut app, vec![press(Key::Escape)]);
    let (after, caret) = state(&app);
    assert_eq!(after, before, "closing the list is not an edit");
    assert_eq!(caret, 17);
    assert!(!app.state[0].view.complete.open);
}
