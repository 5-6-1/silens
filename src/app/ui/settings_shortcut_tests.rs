use super::*;

fn ctrl() -> egui::Modifiers {
    egui::Modifiers { command: true, ..egui::Modifiers::NONE }
}

fn ctx_with(key: egui::Key, modifiers: egui::Modifiers) -> egui::Context {
    let ctx = egui::Context::default();
    ctx.input_mut(|input| {
        input.events.push(egui::Event::Text("typed".to_owned()));
        input.events.push(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        });
    });
    ctx
}

fn default_draft() -> Draft {
    Draft::new(crate::settings::Settings::default().render_settings())
}

#[test]
fn recording_changes_only_the_draft_until_save() {
    let dir = std::env::temp_dir().join(format!("silens-shortcut-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.conf");
    let draft = default_draft();
    std::fs::write(&path, draft.text()).unwrap();
    let original = draft.text().to_owned();
    let mut recorder = Recorder { listening: Some("save".to_owned()), ..Recorder::default() };
    let shift = egui::Modifiers { command: true, shift: true, ..egui::Modifiers::NONE };
    let ctx = ctx_with(egui::Key::S, shift);
    let mut holder = Some(draft);
    capture(&mut recorder, &mut holder, &ctx);
    let mut draft = holder.unwrap();
    // The recorder consumes the chord so it cannot also type or trigger a menu action.
    ctx.input(|input| assert!(input.events.is_empty()));
    assert!(recorder.take_changed());
    assert!(!recorder.active());
    assert_eq!(
        draft.validate().unwrap().keys.get("save").map(String::as_str),
        Some("ctrl+shift+s")
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    assert_ne!(draft.text(), original);
    let saved = draft.save(&path).unwrap();
    assert_eq!(saved.keys.get("save").map(String::as_str), Some("ctrl+shift+s"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), draft.text());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_conflict_changes_nothing_until_replace_is_chosen() {
    let mut draft = default_draft();
    let before = draft.text().to_owned();
    let mut recorder = Recorder { listening: Some("save".to_owned()), ..Recorder::default() };
    let ctx = ctx_with(egui::Key::Z, ctrl());
    let mut holder = Some(draft);
    capture(&mut recorder, &mut holder, &ctx);
    draft = holder.unwrap();
    let pending = recorder.pending.clone().expect("save clashes with undo");
    assert_eq!((pending.action.as_str(), pending.other.as_str()), ("save", "undo"));
    assert_eq!(draft.text(), before);
    assert!(!recorder.take_changed());
    assert!(replacement(&mut draft, &pending));
    let saved = draft.validate().unwrap();
    assert_eq!(saved.keys.get("save").map(String::as_str), Some("ctrl+z"));
    assert_eq!(saved.keys.get("undo").map(String::as_str), Some("none"));
}

#[test]
fn escape_leaves_recording_without_touching_the_draft() {
    let mut draft = default_draft();
    let before = draft.text().to_owned();
    let mut recorder = Recorder { listening: Some("save".to_owned()), ..Recorder::default() };
    let ctx = ctx_with(egui::Key::Escape, egui::Modifiers::NONE);
    let mut holder = Some(draft);
    capture(&mut recorder, &mut holder, &ctx);
    draft = holder.unwrap();
    assert!(!recorder.active());
    assert!(!recorder.take_changed());
    assert_eq!(draft.text(), before);
}

#[test]
fn a_chord_already_on_the_same_action_is_not_added_twice() {
    let mut draft = default_draft();
    let before = draft.text().to_owned();
    let mut recorder = Recorder { listening: Some("save".to_owned()), ..Recorder::default() };
    let ctx = ctx_with(egui::Key::S, ctrl());
    let mut holder = Some(draft);
    capture(&mut recorder, &mut holder, &ctx);
    draft = holder.unwrap();
    assert!(!recorder.active());
    assert!(!recorder.take_changed());
    assert_eq!(draft.text(), before);
}
