//! The per-frame input facts keep egui's key, text, IME and pointer semantics.

use super::InputFacts;
use egui::{Context, Event, ImeEvent, Key, Modifiers, PointerButton};

fn key(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

fn editing_events() -> Vec<Event> {
    vec![
        key(Key::A),
        Event::Text("a".to_owned()),
        Event::Paste("p".to_owned()),
        Event::Cut,
        Event::Copy,
        Event::Ime(ImeEvent::Commit("中".to_owned())),
    ]
}

/// Run one frame over `events`, let `mutate` change the context through the facts, and return
/// what is left in the context for the next key layer.
fn after_events(events: Vec<Event>, mutate: impl FnOnce(&InputFacts<'_>)) -> Vec<Event> {
    let ctx = Context::default();
    let mut left = Vec::new();
    let mut mutate = Some(mutate);
    let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |_| {
        let input = InputFacts::capture(&ctx);
        if let Some(mutate) = mutate.take() {
            mutate(&input);
        }
        left = ctx.input(|input| input.events.clone());
    });
    output.textures_delta.clear();
    left
}

#[test]
fn a_pressed_key_is_a_fact_and_other_keys_stay_unclaimed() {
    let ctx = Context::default();
    let (mut down, mut enter) = (false, true);
    let mut output = ctx.run_ui(
        egui::RawInput { events: vec![key(Key::ArrowDown)], ..Default::default() },
        |_| {
            let input = InputFacts::capture(&ctx);
            down = input.pressed(Key::ArrowDown);
            enter = input.pressed(Key::Enter);
        },
    );
    output.textures_delta.clear();
    assert!(down);
    assert!(!enter, "a key that was not pressed this frame is never claimed");
}

#[test]
fn a_repeat_press_counts_as_a_press_like_egui() {
    let repeat = Event::Key {
        key: Key::Backspace,
        physical_key: None,
        pressed: true,
        repeat: true,
        modifiers: Modifiers::NONE,
    };
    let ctx = Context::default();
    let mut pressed = false;
    let mut output =
        ctx.run_ui(egui::RawInput { events: vec![repeat], ..Default::default() }, |_| {
            pressed = InputFacts::capture(&ctx).pressed(Key::Backspace);
        });
    output.textures_delta.clear();
    assert!(pressed, "holding a key must keep driving the layer that owns it");
}

#[test]
fn a_command_chord_carries_its_modifiers() {
    let chord = Event::Key {
        key: Key::K,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    let ctx = Context::default();
    let (mut command, mut pressed) = (false, false);
    let events = vec![Event::ModifiersChanged(Modifiers::COMMAND), chord];
    let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |_| {
        let input = InputFacts::capture(&ctx);
        command = input.modifiers().command;
        pressed = input.pressed(Key::K);
    });
    output.textures_delta.clear();
    assert!(command);
    assert!(pressed);
}

#[test]
fn typing_and_cut_facts_only_follow_their_own_events() {
    let ctx = Context::default();
    let (mut typed, mut cut) = (false, true);
    let mut output = ctx.run_ui(
        egui::RawInput { events: vec![Event::Text("x".to_owned())], ..Default::default() },
        |_| {
            let input = InputFacts::capture(&ctx);
            typed = input.has_typed();
            cut = input.has_cut();
        },
    );
    output.textures_delta.clear();
    assert!(typed);
    assert!(!cut);
    let ctx = Context::default();
    let mut output =
        ctx.run_ui(egui::RawInput { events: vec![Event::Cut], ..Default::default() }, |_| {
            let input = InputFacts::capture(&ctx);
            assert!(input.has_cut());
            assert!(!input.has_typed(), "a cut chord is not typed text");
        });
    output.textures_delta.clear();
}

#[test]
fn swallowing_editing_removes_only_what_a_document_could_act_on() {
    let left = after_events(editing_events(), |input| input.swallow_editing());
    assert_eq!(left.len(), 2, "copy and IME stay out of the editing swallow: {left:?}");
    assert!(left.iter().any(|event| matches!(event, Event::Copy)));
    assert!(left.iter().any(|event| matches!(event, Event::Ime(ImeEvent::Commit(_)))));
}

#[test]
fn a_live_rename_swallow_includes_ime() {
    let left = after_events(editing_events(), |input| input.swallow_rename());
    assert!(left.iter().all(|event| matches!(event, Event::Copy)), "only copy survives: {left:?}");
}

#[test]
fn a_snippet_swallow_drops_copy_as_well() {
    let left = after_events(editing_events(), |input| input.swallow_snippet());
    assert!(left.is_empty(), "a placeholder owns every key and text event: {left:?}");
}

#[test]
fn a_claimed_chord_is_consumed_before_the_next_layer_runs() {
    let left = after_events(vec![key(Key::F12), key(Key::Enter)], |input| input.consume(Key::F12));
    assert_eq!(left.len(), 1, "only the claimed chord is consumed: {left:?}");
    assert!(matches!(left[0], Event::Key { key: Key::Enter, .. }));
    let left = after_events(vec![Event::Cut, key(Key::Enter)], |input| input.drop_cut());
    assert_eq!(left.len(), 1, "the completion chord is dropped alone: {left:?}");
    assert!(matches!(left[0], Event::Key { key: Key::Enter, .. }));
}

#[test]
fn a_pressed_pointer_is_a_pointer_fact() {
    let ctx = Context::default();
    let mut pressed = false;
    let press = Event::PointerButton {
        pos: egui::pos2(10.0, 10.0),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    };
    let mut output =
        ctx.run_ui(egui::RawInput { events: vec![press], ..Default::default() }, |_| {
            pressed = InputFacts::capture(&ctx).pointer_pressed();
        });
    output.textures_delta.clear();
    assert!(pressed, "rename and snippets end when the pointer goes down");
}
