//! The unsaved-changes card answers to the keyboard, and while it is up it takes every key.

use egui::{Event, Key, Modifiers};

fn frame(events: Vec<Event>, mut step: impl FnMut(&egui::Context)) {
    let ctx = egui::Context::default();
    let input = egui::RawInput { events, ..Default::default() };
    let _ = crate::test_frame::run(&ctx, input, |ui| step(ui.ctx()));
}

fn key(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

fn dirty_document() -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new("draft".to_owned())),
            saved: crate::Snapshot::of("", false),
            dirty: true,
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app.pending = Some(crate::Pending::CloseTab(0));
    app
}

/// Esc is the timid answer: the card goes away and the tab stays, still dirty.
#[test]
fn escape_cancels_the_card() {
    let mut app = dirty_document();
    frame(vec![key(Key::Escape)], |ctx| {
        let input = crate::configure::input_facts::InputFacts::capture(ctx);
        app.pending_keys(ctx, &input);
    });
    assert!(app.pending.is_none(), "the card is answered");
    assert_eq!(app.tabs.len(), 1, "and the tab it asked about is still open");
    assert!(app.state[0].edit.dirty, "with its edits untouched");
}

/// Every typed key is swallowed while the card is up, so nothing lands in the document behind it.
#[test]
fn typing_is_swallowed_while_the_card_is_up() {
    let mut app = dirty_document();
    let mut left = 0;
    frame(vec![Event::Text("x".to_owned()), Event::Text("y".to_owned())], |ctx| {
        let input = crate::configure::input_facts::InputFacts::capture(ctx);
        app.pending_keys(ctx, &input);
        left = ctx.input(|input| {
            input
                .events
                .iter()
                .filter(|event| matches!(event, Event::Text(_) | Event::Key { .. }))
                .count()
        });
    });
    assert_eq!(left, 0, "the card takes the keys: {left} would have reached the document");
    assert!(app.pending.is_some(), "typing answers nothing");
    assert_eq!(app.state[0].edit.editor.as_ref().expect("an editor").text().as_ref(), "draft");
}

/// Without a card nothing is taken: the same keys reach the document as always.
#[test]
fn without_a_card_the_keys_are_left_alone() {
    let mut app = crate::App::new();
    let mut left = 0;
    frame(vec![Event::Text("x".to_owned())], |ctx| {
        let input = crate::configure::input_facts::InputFacts::capture(ctx);
        assert!(!app.pending_keys(ctx, &input), "no card, no answer");
        left = ctx.input(|input| {
            input.events.iter().filter(|event| matches!(event, Event::Text(_))).count()
        });
    });
    assert_eq!(left, 1, "the text is still there for the document");
}
