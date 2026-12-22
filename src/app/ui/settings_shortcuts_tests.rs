//! Recording a shortcut writes `settings.keys`; conflicts ask before taking another action's key.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 1400.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn texts(output: &egui::FullOutput) -> Vec<(String, Pos2)> {
    fn gather(shape: &egui::epaint::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                out.push((text.galley.text().to_owned(), text.pos + text.galley.size() * 0.5));
            }
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    gather(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &output.shapes {
        gather(&clipped.shape, &mut out);
    }
    out
}

fn click(ctx: &egui::Context, app: &mut crate::App, at: Pos2) {
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let _ = frame(ctx, app, vec![Event::PointerMoved(at), button(true), button(false)]);
}

fn chord(key: Key, modifiers: Modifiers) -> Vec<Event> {
    let key_event =
        |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
    vec![Event::ModifiersChanged(modifiers), key_event(true), key_event(false)]
}

fn open_keys(ctx: &egui::Context, app: &mut crate::App) -> Vec<(String, Pos2)> {
    app.open_settings();
    app.settings_page.category = Some("settings-group-keys");
    texts(&frame(ctx, app, Vec::new()))
}

fn ctrl(extra: Modifiers) -> Modifiers {
    Modifiers { command: true, ctrl: true, ..extra }
}

#[test]
fn the_record_button_turns_a_key_chord_into_a_saved_binding() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let labels = open_keys(&ctx, &mut app);
        let save = labels.iter().find(|(text, _)| text == "Save").expect("Save row").1;
        let (_, record) = labels
            .iter()
            .filter(|(text, _)| text == "Record")
            .min_by(|a, b| (a.1.y - save.y).abs().total_cmp(&(b.1.y - save.y).abs()))
            .expect("Record button");
        click(&ctx, &mut app, *record);
        assert_eq!(app.settings_page.recording, Some("save"));
        let labels = texts(&frame(&ctx, &mut app, Vec::new()));
        assert!(labels.iter().any(|(text, _)| text.contains("Press a key combination")));

        let modifiers = Modifiers { command: true, ctrl: true, shift: true, ..Modifiers::NONE };
        let _ = frame(&ctx, &mut app, chord(Key::S, modifiers));
        assert_eq!(app.settings.keys.get("save").map(String::as_str), Some("ctrl+shift+s"));
        assert_eq!(app.settings_page.recording, None);
        let labels = texts(&frame(&ctx, &mut app, Vec::new()));
        assert!(labels.iter().any(|(text, _)| text == "ctrl+shift+s"));
        assert!(labels.iter().any(|(text, _)| text == "Clear"));
    });
}

#[test]
fn escape_stops_recording_without_touching_a_binding() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.settings.keys.insert("save".to_owned(), "ctrl+s".to_owned());
        app.open_settings();
        app.settings_page.recording = Some("save");
        let _ = frame(&ctx, &mut app, chord(Key::Escape, Modifiers::NONE));
        assert_eq!(app.settings_page.recording, None);
        assert_eq!(app.settings.keys.get("save").map(String::as_str), Some("ctrl+s"));
        assert!(app.settings_page.open, "cancelling the recording keeps the page open");
    });
}

#[test]
fn a_conflict_offers_replace_and_replace_moves_the_chord() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.settings.keys.insert("open_file".to_owned(), "ctrl+s".to_owned());
        assert!(!open_keys(&ctx, &mut app).is_empty());
        app.settings_page.recording = Some("save");
        let modifiers = ctrl(Modifiers::NONE);
        let _ = frame(&ctx, &mut app, chord(Key::S, modifiers));
        let prompt = app.settings_page.pending_shortcut.clone().expect("the conflict prompt");
        assert_eq!(prompt.action, "save");
        assert_eq!(prompt.other, "open_file");
        assert_eq!(app.settings.keys.get("save"), None);
        assert_eq!(app.settings.keys.get("open_file").map(String::as_str), Some("ctrl+s"));

        let labels = texts(&frame(&ctx, &mut app, Vec::new()));
        assert!(
            labels
                .iter()
                .any(|(text, _)| text.contains("Save: ctrl+s") && text.contains("Open file")),
            "the prompt says which other action owns this chord: {labels:?}"
        );
        let replace = labels.iter().find(|(text, _)| text == "Replace").expect("Replace button").1;
        click(&ctx, &mut app, replace);
        assert!(app.settings_page.pending_shortcut.is_none());
        assert_eq!(app.settings.keys.get("save").map(String::as_str), Some("ctrl+s"));
        assert_eq!(app.settings.keys.get("open_file"), None, "Replace took the chord from it");
    });
}

#[test]
fn cancel_keeps_both_the_old_binding_and_the_refused_chord() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.settings.keys.insert("open_file".to_owned(), "ctrl+s".to_owned());
        app.open_settings();
        app.settings_page.category = Some("settings-group-keys");
        app.settings_page.recording = Some("save");
        let _ = frame(&ctx, &mut app, chord(Key::S, ctrl(Modifiers::NONE)));
        assert!(app.settings_page.pending_shortcut.is_some());
        let labels = texts(&frame(&ctx, &mut app, Vec::new()));
        let cancel = labels.iter().find(|(text, _)| text == "Cancel").expect("Cancel button").1;
        click(&ctx, &mut app, cancel);
        assert!(app.settings_page.pending_shortcut.is_none());
        assert_eq!(app.settings.keys.get("save"), None);
        assert_eq!(app.settings.keys.get("open_file").map(String::as_str), Some("ctrl+s"));
    });
}

#[test]
fn clear_removes_only_that_custom_binding() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.settings.keys.insert("save".to_owned(), "ctrl+s".to_owned());
        app.settings.keys.insert("open_file".to_owned(), "ctrl+o".to_owned());
        let labels = open_keys(&ctx, &mut app);
        assert!(labels.iter().any(|(text, _)| text == "ctrl+o"));
        let clear = labels.iter().find(|(text, _)| text == "Clear").expect("Clear button").1;
        click(&ctx, &mut app, clear);
        assert_eq!(app.settings.keys.get("save"), None);
        assert_eq!(app.settings.keys.get("open_file").map(String::as_str), Some("ctrl+o"));
    });
}
