//! Undo, driven by real frames: one Ctrl+Z takes back one step.
//!
//! The bug these pin down was two owners for the same key. The action layer undid one transaction
//! and the text surface — which sees the same unconsumed key event — undid another, so a single
//! Ctrl+Z took back the blank line the reader had just typed *and* the edit before it. On a big
//! file that read as "Ctrl+Z changed text inside `trait` somewhere else".
//!
//! Typing within 300 ms is one undo group (Zed's buffer groups bursts, as every editor does), so a
//! step here is made of two edits with a pause between them — otherwise the two owners would be
//! indistinguishable from one group.

use egui::{Event, Key, Modifiers, Pos2, Rect, vec2};
use std::time::Duration;

/// Longer than the buffer's 300 ms grouping interval, so the next keystroke starts a new group.
const BETWEEN_GROUPS: Duration = Duration::from_millis(400);

fn fixture_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    dir
}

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

fn text_of(app: &crate::App) -> String {
    app.state[0].edit.editor.as_ref().map(|doc| doc.text().into_owned()).unwrap_or_default()
}

fn caret_of(app: &crate::App) -> usize {
    app.state[0].edit.editor.as_ref().map(|doc| doc.caret()).unwrap_or(0)
}

fn ctrl_z() -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers { command: true, ..Modifiers::NONE },
    }
}

/// One Ctrl+Z press. `input.modifiers` is only updated by `ModifiersChanged`, so the key alone
/// would arrive with `command` false and the shortcut would never fire.
fn undo_frame(ctx: &egui::Context, app: &mut crate::App) {
    let held = Modifiers { command: true, ..Modifiers::NONE };
    frame(ctx, app, vec![Event::ModifiersChanged(held), ctrl_z()]);
    frame(ctx, app, vec![Event::ModifiersChanged(Modifiers::NONE)]);
}

/// An editable document with the caret at `caret`.
fn opened(name: &str, text: &str, caret: usize) -> (egui::Context, crate::App) {
    let path = fixture_dir("just-open-undo").join(name);
    std::fs::write(&path, text).expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, Vec::new());
    app.state[0].edit.editor.as_mut().expect("a model").move_caret(caret, false);
    (ctx, app)
}

#[test]
fn one_ctrl_z_takes_back_one_group() {
    let (ctx, mut app) = opened("undo.rs", "abc\n", 3);
    frame(&ctx, &mut app, vec![Event::Text("X".to_owned())]);
    std::thread::sleep(BETWEEN_GROUPS);
    frame(&ctx, &mut app, vec![Event::Text("Y".to_owned())]);
    app.state[0].edit.dirty = true;
    assert_eq!(text_of(&app), "abcXY\n");
    undo_frame(&ctx, &mut app);
    assert_eq!(text_of(&app), "abcX\n", "one press, one group — the X before it stays");
    undo_frame(&ctx, &mut app);
    assert_eq!(text_of(&app), "abc\n");
}

#[test]
fn a_newline_and_the_edit_before_it_are_two_steps() {
    let (ctx, mut app) = opened("blank.rs", "fn alpha() {}\n", 14);
    frame(&ctx, &mut app, vec![Event::Text("\n".to_owned())]);
    std::thread::sleep(BETWEEN_GROUPS);
    frame(&ctx, &mut app, vec![Event::Text("\n".to_owned())]);
    app.state[0].edit.dirty = true;
    undo_frame(&ctx, &mut app);
    assert_eq!(text_of(&app), "fn alpha() {}\n\n", "the line before it stays");
}

#[test]
fn a_clean_document_keeps_its_text_and_its_caret() {
    let (ctx, mut app) = opened("clean.rs", "abc\ndef\n", 5);
    let before = text_of(&app);
    assert!(!app.state[0].edit.dirty, "nothing has been typed yet");
    undo_frame(&ctx, &mut app);
    assert_eq!(text_of(&app), before);
    assert_eq!(caret_of(&app), 5, "an undo with nothing to undo must not move the caret");
}

#[test]
fn the_text_surface_does_not_undo_by_itself() {
    // The frame-level behaviour above is the proof; this is the reason it stays true. A second
    // `doc.undo()` anywhere in the key handler is one line away from bringing the double undo back.
    let source = include_str!("../app/view/viewer_input.rs");
    assert!(!source.contains("doc.undo()"), "undo belongs to the action layer alone");
    assert!(!source.contains("doc.redo()"), "redo belongs to the action layer alone");
}
