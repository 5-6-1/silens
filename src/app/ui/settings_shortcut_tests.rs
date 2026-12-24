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

fn texts(shape: &egui::epaint::Shape, out: &mut Vec<(String, egui::Rect)>) {
    match shape {
        egui::epaint::Shape::Text(text) => out
            .push((text.galley.text().to_owned(), text.galley.rect.translate(text.pos.to_vec2()))),
        egui::epaint::Shape::Vec(shapes) => {
            for shape in shapes {
                texts(shape, out);
            }
        }
        _ => {}
    }
}

fn rects(draft: &mut Draft, recorder: &mut Recorder) -> Vec<(String, egui::Rect)> {
    let ctx = egui::Context::default();
    let mut out = Vec::new();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        ui.set_width(760.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            crate::app::ui::settings_document::show_marked(ui, draft, None, recorder);
        });
    });
    for clipped in &output.shapes {
        texts(&clipped.shape, &mut out);
    }
    output.textures_delta.clear();
    out
}

fn rect<'a>(found: &'a [(String, egui::Rect)], label: &str) -> &'a egui::Rect {
    &found
        .iter()
        .find(|(text, _)| text == label)
        .unwrap_or_else(|| panic!("missing {label}: {found:?}"))
        .1
}

fn same_line(found: &[(String, egui::Rect)], label: &egui::Rect, text: &str) {
    let other = rect(found, text);
    assert!(
        (other.center().y - label.center().y).abs() < 6.0,
        "{text} is not on the shortcut line: {other:?} vs {label:?}"
    );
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

#[test]
fn record_and_clear_share_the_shortcut_line() {
    let mut draft = default_draft();
    let mut recorder = Recorder::default();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        // A changed value makes the clear button visible beside Record.
        assert!(set_chords(&mut draft, keymap::binding("save").unwrap(), &["ctrl+shift+s".into()]));
        let found = rects(&mut draft, &mut recorder);
        let chord = rect(&found, "ctrl+shift+s");
        same_line(&found, chord, "Record");
        same_line(&found, chord, "Clear");
        assert!(rect(&found, "Record").right() < rect(&found, "Clear").left());
        assert!(rect(&found, "Clear").right() < chord.left());
    });
}

#[test]
fn a_conflict_question_stays_on_the_same_shortcut_line() {
    let mut recorder = Recorder { listening: Some("save".to_owned()), ..Recorder::default() };
    let ctx = ctx_with(egui::Key::Z, ctrl());
    let mut holder = Some(default_draft());
    capture(&mut recorder, &mut holder, &ctx);
    let mut draft = holder.unwrap();
    assert!(recorder.pending.is_some());
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let found = rects(&mut draft, &mut recorder);
        let chord = rect(&found, "ctrl+s");
        same_line(&found, chord, "Replace");
        same_line(&found, chord, "Cancel");
        let notice = found
            .iter()
            .find(|(text, _)| text.contains("ctrl+z —"))
            .expect("the conflict explanation");
        assert!((notice.1.center().y - chord.center().y).abs() < 6.0);
        assert!(
            !found
                .iter()
                .any(|(text, r)| text == "Record" && (r.center().y - chord.center().y).abs() < 6.0),
            "record should yield to the conflict decision"
        );
    });
}
