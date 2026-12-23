//! Keyboard chords reach the settings document without leaking into the document behind it.

use crate::configure::conf::{ConfigDocument, Item};
use crate::i18n::{self, Locale};
use crate::settings;
use egui::{Key, Modifiers, Pos2, Rect, vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 1600.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn modifiers() -> Modifiers {
    Modifiers::CTRL.plus(Modifiers::COMMAND)
}

fn chord(key: Key) -> Vec<egui::Event> {
    let modifiers = modifiers();
    vec![
        egui::Event::ModifiersChanged(modifiers),
        egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers },
    ]
}

fn line_of(draft: &crate::settings::settings::draft::Draft, key: &str) -> usize {
    ConfigDocument::parse(draft.text())
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| match item {
            Item::Setting(setting) if setting.key == key => Some(setting.line),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing setting {key}"))
}

#[test]
fn ctrl_s_saves_the_settings_draft_not_the_document_behind_it() {
    let path = std::env::temp_dir().join(format!("silens-keys-{}.conf", std::process::id()));
    let _ = std::fs::remove_file(&path);
    settings::with_test_path(path.clone(), || {
        i18n::with_locale(Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.settings.tab_width = 8;
            app.settings.save();
            app.open_settings();
            let _ = frame(&ctx, &mut app, Vec::new());
            let draft = app.settings_page.draft.as_ref().expect("the draft");
            let line = line_of(draft, "Tab width");
            assert!(app.settings_page.draft.as_mut().unwrap().set_literal(line, "11"));
            let _ = frame(&ctx, &mut app, Vec::new());
            assert_eq!(app.settings.tab_width, 8, "a draft is not applied before saving");
            let _ = frame(&ctx, &mut app, chord(Key::S));
            assert_eq!(app.settings.tab_width, 11);
            assert!(std::fs::read_to_string(&path).expect("saved file").contains("Tab width = 11"));
            assert!(app.settings_page.open);
            assert!(!app.settings_page.draft.as_ref().unwrap().is_dirty());
            assert_eq!(app.resolved_config(), crate::configure::SETTINGS_CONFIG);
        });
    });
    let _ = std::fs::remove_file(path);
}

#[test]
fn ctrl_s_commits_a_focused_text_field_and_keeps_its_focus_and_copy() {
    let path = std::env::temp_dir().join(format!("silens-keys-text-{}.conf", std::process::id()));
    let _ = std::fs::remove_file(&path);
    settings::with_test_path(path.clone(), || {
        i18n::with_locale(Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.settings.tools = vec!["old".to_owned()];
            app.settings.save();
            app.open_settings();
            let _ = frame(&ctx, &mut app, Vec::new());
            let draft = app.settings_page.draft.as_ref().expect("the draft");
            let line = line_of(draft, "Toolbar buttons");
            let id = egui::Id::unique(("settings-document-text", line)).with("input");
            ctx.memory_mut(|memory| memory.request_focus(id));
            let _ = frame(&ctx, &mut app, Vec::new());
            assert!(ctx.memory(|memory| memory.has_focus(id)));
            let _ = frame(&ctx, &mut app, chord(Key::A));
            let _ = frame(&ctx, &mut app, vec![egui::Event::Text("undo".to_owned())]);
            assert_eq!(app.settings.tools, vec!["old"], "typing is still only a field draft");
            let _ = frame(&ctx, &mut app, chord(Key::S));
            assert_eq!(app.settings.tools, vec!["undo"]);
            assert!(
                std::fs::read_to_string(&path)
                    .expect("saved file")
                    .contains("Toolbar buttons = \"undo\""),
                "the edited text reached the file"
            );
            assert!(ctx.memory(|memory| memory.has_focus(id)), "saving kept the field focused");
            let _ = frame(&ctx, &mut app, chord(Key::A));
            // The native backend turns Ctrl+C into egui's Copy event before the app sees it.
            let copied = frame(&ctx, &mut app, vec![egui::Event::Copy]);
            assert!(
                copied
                    .platform_output
                    .commands
                    .iter()
                    .any(|command| matches!(command, egui::OutputCommand::CopyText(text) if text == "undo")),
                "Ctrl+C still copies selected field text: {:?}",
                copied.platform_output.commands
            );
            assert_eq!(app.settings.tools, vec!["undo"]);
        });
    });
    let _ = std::fs::remove_file(path);
}

#[test]
fn ctrl_s_commits_a_focused_number_field() {
    let path = std::env::temp_dir().join(format!("silens-keys-number-{}.conf", std::process::id()));
    let _ = std::fs::remove_file(&path);
    settings::with_test_path(path, || {
        i18n::with_locale(Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.settings.tab_width = 8;
            app.settings.save();
            app.open_settings();
            let _ = frame(&ctx, &mut app, Vec::new());
            let draft = app.settings_page.draft.as_ref().expect("the draft");
            let line = line_of(draft, "Tab width");
            let id = egui::Id::unique(("settings-document-number", line)).with("input");
            ctx.memory_mut(|memory| memory.request_focus(id));
            let _ = frame(&ctx, &mut app, Vec::new());
            let _ = frame(&ctx, &mut app, chord(Key::A));
            let _ = frame(&ctx, &mut app, vec![egui::Event::Text("11".to_owned())]);
            assert_eq!(app.settings.tab_width, 8, "typing is still only a field draft");
            let _ = frame(&ctx, &mut app, chord(Key::S));
            assert_eq!(app.settings.tab_width, 11);
            assert!(ctx.memory(|memory| memory.has_focus(id)));
            assert!(!app.settings_page.draft.as_ref().unwrap().is_dirty());
        });
    });
}
