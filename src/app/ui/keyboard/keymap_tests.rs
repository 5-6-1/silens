use super::*;

fn chord(text: &str) -> String {
    text.to_owned()
}

fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

fn context(events: Vec<egui::Event>) -> egui::Context {
    let ctx = egui::Context::default();
    ctx.input_mut(|input| input.events = events);
    ctx
}

#[test]
fn a_chord_reads_the_way_it_is_written() {
    let chord = Chord::parse("ctrl+shift+s").expect("parses");
    let ctrl_shift = egui::Modifiers { command: true, shift: true, ..Default::default() };
    assert!(chord.matches(&ctrl_shift, egui::Key::S), "{chord:?}");
    assert!(!chord.matches(&ctrl_shift, egui::Key::K), "{chord:?}");
    let plain = Chord::parse("f2").expect("parses");
    assert!(plain.matches(&egui::Modifiers::default(), egui::Key::F2), "{plain:?}");
    assert!(!plain.matches(&ctrl_shift, egui::Key::F2), "{plain:?}");
    // `ctrl` and `cmd` are one modifier, or half the bindings would never fire.
    assert_eq!(Chord::parse("ctrl+k"), Chord::parse("cmd+k"));
}

#[test]
fn a_chord_that_names_nothing_is_refused() {
    assert!(Chord::parse("").is_none());
    assert!(Chord::parse("ctrl+").is_none());
    assert!(Chord::parse("ctrl+nope").is_none());
    assert!(Chord::parse("hyper+s").is_none());
    assert!(Chord::parse("f13").is_none());
}

#[test]
fn every_bindable_action_has_a_menu_action() {
    for binding in BINDABLE {
        let name = binding.name;
        assert!(action_named(name).is_some(), "{name} has no action");
        assert!(is_action(name));
    }
    assert!(!is_action("nonsense"));
    assert!(action_named("nonsense").is_none());
}

#[test]
fn a_written_list_is_the_complete_set_not_an_addition() {
    let save = binding("save").unwrap();
    assert_eq!(effective_chords(save, None), vec![chord("ctrl+s")]);
    assert_eq!(effective_chords(save, Some("ctrl+shift+s")), vec![chord("ctrl+shift+s")]);
    assert_eq!(effective_chords(save, Some("NONE")), Vec::<String>::new());
    assert_eq!(override_chords(save, &[chord("ctrl+s")]), None);
    assert_eq!(override_chords(save, &[]).as_deref(), Some("none"));
    assert_eq!(override_chords(save, &[chord("ctrl+shift+s")]).as_deref(), Some("ctrl+shift+s"));
    assert_eq!(override_chords(save, &[chord("ctrl+s"), chord("ctrl+s")]), None);
}

#[test]
fn a_replaced_default_no_longer_leaks_through_egui() {
    let mut app = App::new();
    app.settings.keys.insert("copy".to_owned(), "ctrl+k".to_owned());
    let ctrl_c = egui::Modifiers { command: true, ..egui::Modifiers::NONE };
    let ctx =
        context(vec![egui::Event::Copy, key(egui::Key::C, ctrl_c), key(egui::Key::K, ctrl_c)]);
    app.suppress_overridden_defaults(&InputFacts::capture(&ctx));
    ctx.input(|input| {
        assert!(!input.events.iter().any(|event| matches!(event, egui::Event::Copy)));
        assert!(
            !input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Key { key: egui::Key::C, .. }))
        );
        assert!(
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Key { key: egui::Key::K, .. }))
        );
    });
}

#[test]
fn swapped_shortcuts_keep_each_other_running() {
    let mut app = App::new();
    app.settings.keys.insert("save".to_owned(), "ctrl+z".to_owned());
    app.settings.keys.insert("undo".to_owned(), "ctrl+s".to_owned());
    let ctrl = egui::Modifiers { command: true, ..egui::Modifiers::NONE };
    let ctx = context(vec![key(egui::Key::S, ctrl), key(egui::Key::Z, ctrl)]);
    app.suppress_overridden_defaults(&InputFacts::capture(&ctx));
    ctx.input(|input| assert_eq!(input.events.len(), 2));
}
