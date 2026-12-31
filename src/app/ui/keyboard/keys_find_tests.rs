//! The find bar's own keys: Esc closes it, Enter steps matches only from its field.

use crate::configure::input_facts::InputFacts;
use egui::{Event, Modifiers};

/// Run one frame with `events` and call `step` inside it, which is the only place input is live.
fn frame(events: Vec<Event>, mut step: impl FnMut(&egui::Context)) {
    let ctx = egui::Context::default();
    let input = egui::RawInput { events, ..Default::default() };
    let _ = crate::test_frame::run(&ctx, input, |ui| step(ui.ctx()));
}

fn key(key: egui::Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

/// Closing a panel is never a key that types, so Esc answers even with the document focused.
#[test]
fn escape_closes_the_find_bar() {
    let mut app = crate::App::new();
    app.find.open = true;
    frame(vec![key(egui::Key::Escape)], |ctx| {
        let input = InputFacts::capture(ctx);
        app.find_keys(ctx, &input);
    });
    assert!(!app.find.open, "Esc closes it");
}

/// A reader typing in the document must not step matches by pressing Enter.
#[test]
fn enter_without_the_field_focus_steps_nothing() {
    let mut app = crate::App::new();
    app.find.open = true;
    let mut asked = 0;
    frame(vec![key(egui::Key::Enter)], |ctx| {
        asked = app.find.current;
        let input = InputFacts::capture(ctx);
        app.find_keys(ctx, &input);
    });
    assert!(app.find.open, "Enter does not close the bar");
    assert_eq!(app.find.current, asked, "and it steps no match");
}

/// Nothing in a folder listing moves keys when the tab is a document.
#[test]
fn folder_keys_ignore_a_document() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    frame(vec![key(egui::Key::ArrowDown)], |ctx| {
        app.folder_keys(&InputFacts::capture(ctx));
    });
    assert_eq!(app.tabs.len(), 1, "an arrow in a document opens nothing");
}
