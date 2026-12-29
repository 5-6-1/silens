//! A settings-configured tab is still one ordinary text document: switching view never
//! replaces the reader's unsaved buffer with whatever happens to be on disk.

use egui::{Pos2, Rect, Vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 900.0))),
        focused: true,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.frame_body(ui));
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join("silens-tests").join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn append(app: &mut crate::App, text: &str) {
    let index = app.active;
    let editor = app.state[index].edit.editor.as_mut().expect("the ordinary text buffer");
    let end = editor.len();
    let _ = editor.commit_current(&[crate::app::doc::TextEdit::new(end, end, text)]);
    app.note_edit_changed(index);
}

#[test]
fn an_unsaved_new_conf_keeps_its_text_when_settings_config_opens() {
    let dir = scratch("settings-buffer-new");
    let settings = dir.join("settings.conf");
    crate::settings::settings::with_test_path(settings, || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.new_untitled();
            frame(&ctx, &mut app);
            let typed = "[Release]\ndry_run = true\nretries = 3\n";
            append(&mut app, typed);
            app.choose_config(crate::configure::SETTINGS_CONFIG);
            frame(&ctx, &mut app);
            assert_eq!(app.resolved_config(), crate::configure::SETTINGS_CONFIG);
            let draft = app.settings_page.draft.as_ref().expect("the draft built from the buffer");
            assert_eq!(draft.text(), typed, "the typed buffer must reach the settings form");
            assert!(app.state[app.active].edit.dirty, "switching view is not saving");
            assert_eq!(app.state[app.active].edit.editor.as_ref().unwrap().text(), typed);
            assert_eq!(app.tabs[app.active].name(), "未命名");
        });
    });
}

#[test]
fn a_saved_plain_conf_with_edits_shows_them_and_returns_to_the_same_dirty_text() {
    let dir = scratch("settings-buffer-saved");
    let settings = dir.join("settings.conf");
    let other = dir.join("plain.conf");
    let original = "just plain notes\n";
    std::fs::write(&other, original).unwrap();
    crate::settings::settings::with_test_path(settings, || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.settings.config_for.insert("conf".to_owned(), "默认".to_owned());
            app.open(other.clone());
            frame(&ctx, &mut app);
            assert_eq!(app.resolved_config(), crate::configure::PLAIN_CONFIG);
            let typed = "[Release]\ndry_run = true\nretries = 3\n";
            append(&mut app, typed);
            let expected = format!("{original}{typed}");
            app.choose_config(crate::configure::SETTINGS_CONFIG);
            frame(&ctx, &mut app);
            let draft = app.settings_page.draft.as_ref().expect("the draft built from the buffer");
            assert_eq!(draft.text(), expected);
            assert!(app.state[app.active].edit.dirty);
            app.choose_config(crate::configure::PLAIN_CONFIG);
            frame(&ctx, &mut app);
            assert_eq!(app.state[app.active].edit.editor.as_ref().unwrap().text(), expected);
            assert_eq!(
                std::fs::read_to_string(&other).unwrap(),
                original,
                "nothing wrote the file"
            );
            assert!(app.state[app.active].edit.dirty, "the unsaved mark survives both switches");
        });
    });
}

#[test]
fn settings_controls_edit_the_same_unsaved_buffer() {
    let dir = scratch("settings-buffer-edit");
    let settings = dir.join("settings.conf");
    let other = dir.join("plain.conf");
    let original = "[Release]\ndry_run = true\nretries = 3\n";
    std::fs::write(&other, original).unwrap();
    crate::settings::settings::with_test_path(settings, || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.settings.config_for.insert("conf".to_owned(), "默认".to_owned());
            app.open(other.clone());
            app.choose_config(crate::configure::SETTINGS_CONFIG);
            frame(&ctx, &mut app);
            let draft = app.settings_page.draft.as_mut().expect("the ordinary draft");
            let line = draft
                .document()
                .sections
                .iter()
                .flat_map(|section| &section.items)
                .find_map(|item| match item {
                    crate::configure::conf::Item::Setting(setting) if setting.key == "retries" => {
                        Some(setting.line)
                    }
                    _ => None,
                })
                .expect("retries is a numeric control");
            assert!(draft.set_literal(line, "7"));
            frame(&ctx, &mut app);
            let changed = "[Release]\ndry_run = true\nretries = 7\n";
            assert_eq!(app.state[app.active].edit.editor.as_ref().unwrap().text(), changed);
            assert!(app.state[app.active].edit.dirty);
            assert_eq!(
                std::fs::read_to_string(&other).unwrap(),
                original,
                "only the draft changed"
            );
            app.choose_config(crate::configure::PLAIN_CONFIG);
            frame(&ctx, &mut app);
            assert_eq!(app.state[app.active].edit.editor.as_ref().unwrap().text(), changed);
            assert!(app.state[app.active].edit.dirty);
        });
    });
}
