//! Undo, driven by real frames: one Ctrl+Z takes back one step.
//!
//! The bug these pin down was two owners for the same key. The action layer undid one transaction
//! and the text surface — which sees the same unconsumed key event — undid another, so a single
//! Ctrl+Z took back the blank line the reader had just typed *and* the edit before it. On a big
//! file that read as "Ctrl+Z changed text inside `trait` somewhere else".
//!
//! Ordinary typing runs are grouped by the editor itself, with no clock involved: a pause in the
//! middle of a word does not split the step, while a structural edit such as a newline does.

use egui::{Event, Key, Modifiers};
use std::time::Duration;

/// A pause long enough that a time-based grouper would have split the typing run.
const PAUSE: Duration = Duration::from_millis(400);

fn fixture_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    dir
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
    let path = fixture_dir("silens-undo").join(name);
    std::fs::write(&path, text).expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, Vec::new());
    app.state[0].edit.editor.as_mut().expect("a model").move_caret(caret, false);
    (ctx, app)
}

use super::harness::frame_after_keys as frame;

#[test]
fn one_ctrl_z_takes_back_one_group() {
    let (ctx, mut app) = opened("undo.rs", "abc\n", 3);
    frame(&ctx, &mut app, vec![Event::Text("X".to_owned())]);
    std::thread::sleep(PAUSE);
    frame(&ctx, &mut app, vec![Event::Text("Y".to_owned())]);
    app.state[0].edit.dirty = true;
    assert_eq!(text_of(&app), "abcXY\n");
    undo_frame(&ctx, &mut app);
    assert_eq!(text_of(&app), "abc\n", "ordinary typing is one group, with or without a pause");
}

#[test]
fn saving_is_an_undo_checkpoint() {
    let (ctx, mut app) = opened("checkpoint.rs", "abc\n", 3);
    frame(&ctx, &mut app, vec![Event::Text("X".to_owned())]);
    app.save();
    frame(&ctx, &mut app, vec![Event::Text("Y".to_owned())]);
    assert_eq!(text_of(&app), "abcXY\n");
    undo_frame(&ctx, &mut app);
    assert_eq!(text_of(&app), "abcX\n", "typing after the save is a new step");
    undo_frame(&ctx, &mut app);
    assert_eq!(text_of(&app), "abc\n");
}

#[test]
fn a_newline_and_the_edit_before_it_are_two_steps() {
    let (ctx, mut app) = opened("blank.rs", "fn alpha() {}\n", 14);
    frame(&ctx, &mut app, vec![Event::Text("\n".to_owned())]);
    std::thread::sleep(PAUSE);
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
    let source = include_str!("../../configure/plain/input.rs");
    assert!(!source.contains("doc.undo()"), "undo belongs to the action layer alone");
    assert!(!source.contains("doc.redo()"), "redo belongs to the action layer alone");
}
