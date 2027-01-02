//! The per-frame input facts keep egui's key, text, IME and pointer semantics.

use super::InputFacts;
use crate::configure::input::{
    InputEvent, InputSnapshot, Key as NeutralKey, Modifiers as NeutralModifiers, Point, Vector,
};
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

#[test]
fn a_claim_is_visible_to_the_next_layer_reading_the_facts() {
    let ctx = Context::default();
    let (mut held, mut typed) = (true, true);
    let mut output = ctx.run_ui(
        egui::RawInput {
            events: vec![key(Key::F12), Event::Cut, Event::Text("a".to_owned())],
            ..Default::default()
        },
        |_| {
            let input = InputFacts::capture(&ctx);
            input.consume(Key::F12);
            input.drop_cut();
            input.swallow_editing();
            held = input.pressed(Key::F12);
            typed = input.has_typed();
            assert!(input.events().is_empty(), "the facts show what is left: {:?}", input.events());
        },
    );
    output.textures_delta.clear();
    assert!(!held, "a consumed key is gone for the next layer reading the facts");
    assert!(!typed, "swallowed text is gone for the next layer reading the facts");
}

#[test]
fn a_read_only_page_swallows_typing_and_navigation_keys() {
    let left = after_events(
        vec![
            key(Key::Enter),
            key(Key::Backspace),
            Event::Text("x".to_owned()),
            key(Key::Tab),
            Event::Copy,
        ],
        |input| assert!(input.swallow_read_only_typing()),
    );
    assert!(left.iter().all(|event| matches!(event, Event::Copy)), "only copy survives: {left:?}");
    let left = after_events(vec![key(Key::ArrowDown)], |input| {
        assert!(
            !input.swallow_read_only_typing(),
            "arrows still move the caret on a read-only page"
        );
    });
    assert_eq!(left.len(), 1);
}

#[test]
fn a_formatting_chord_removes_its_key_and_typed_character() {
    let chord = Event::Key {
        key: Key::B,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    let left = after_events(
        vec![
            Event::ModifiersChanged(Modifiers::COMMAND),
            chord,
            Event::Text("b".to_owned()),
            key(Key::Enter),
        ],
        |input| {
            assert!(input.consume_chord(Modifiers::COMMAND, Key::B));
            assert!(!input.pressed(Key::B), "the snapshot follows the claim");
            assert!(!input.has_typed(), "the typed character goes with the chord");
            assert!(!input.consume_chord(Modifiers::COMMAND, Key::B), "a chord is claimed once");
        },
    );
    assert!(
        left.iter().all(|event| !matches!(event, Event::Text(_) | Event::Key { key: Key::B, .. })),
        "the chord and its typed character are gone: {left:?}"
    );
    assert!(left.iter().any(|event| matches!(event, Event::Key { key: Key::Enter, .. })));
}

fn neutral_key(key: NeutralKey, modifiers: NeutralModifiers) -> InputEvent {
    InputEvent::Key { key, pressed: true, modifiers }
}

#[test]
fn a_neutral_snapshot_exposes_pointer_geometry_and_focus_without_a_context() {
    let input = InputFacts::from_snapshot(InputSnapshot {
        pointer_hover: Some(Point { x: 3.0, y: 4.0 }),
        pointer_delta: Vector { x: 1.0, y: -2.0 },
        text_edit_focused: true,
        wants_keyboard: true,
        ..Default::default()
    });
    assert_eq!(input.pointer_hover(), Some(Point { x: 3.0, y: 4.0 }));
    assert_eq!(input.pointer_delta(), Vector { x: 1.0, y: -2.0 });
    assert!(input.text_edit_focused());
    assert!(input.wants_keyboard());
}

#[test]
fn a_neutral_claim_only_moves_the_retained_snapshot() {
    let input = InputFacts::from_snapshot(InputSnapshot {
        events: vec![
            neutral_key(NeutralKey::F12, NeutralModifiers::NONE),
            InputEvent::Text("a".to_owned()),
            neutral_key(NeutralKey::Enter, NeutralModifiers::NONE),
        ],
        ..Default::default()
    });
    assert!(input.pressed(NeutralKey::F12));
    input.consume(NeutralKey::F12);
    assert!(!input.pressed(NeutralKey::F12), "the consumed key leaves the retained snapshot");
    assert!(input.pressed(NeutralKey::Enter));
    assert!(input.has_typed());
    input.swallow_editing();
    assert!(!input.has_typed());
    assert!(input.events().is_empty());
}

#[test]
fn a_neutral_formatting_chord_removes_its_typed_character() {
    let input = InputFacts::from_snapshot(InputSnapshot {
        events: vec![
            neutral_key(NeutralKey::B, NeutralModifiers::COMMAND),
            InputEvent::Text("b".to_owned()),
            neutral_key(NeutralKey::Enter, NeutralModifiers::NONE),
        ],
        modifiers: NeutralModifiers::COMMAND,
        ..Default::default()
    });
    assert!(input.consume_chord(NeutralModifiers::COMMAND, NeutralKey::B));
    assert!(!input.has_typed(), "the typed character goes with the chord");
    assert!(!input.consume_chord(NeutralModifiers::COMMAND, NeutralKey::B), "claimed once");
    assert_eq!(input.events().len(), 1);
    assert!(input.pressed(NeutralKey::Enter));
}

#[test]
fn a_neutral_clipboard_copy_waits_for_the_frontend_to_drain_it() {
    let input = InputFacts::from_snapshot(InputSnapshot::default());
    input.copy_text("hé".to_owned());
    assert_eq!(input.take_copied_text(), vec!["hé".to_owned()]);
    assert!(input.take_copied_text().is_empty(), "a drained copy is not delivered twice");
}
