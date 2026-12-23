//! The page picks up hand edits to its one file without overwriting a live text draft.

use crate::i18n::{self, Locale};
use egui::{Pos2, Rect, vec2};
use std::path::PathBuf;

fn temp_file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join("silens-tests")
        .join(format!("watch-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("settings.conf")
}

fn frame(ctx: &egui::Context, app: &mut crate::App) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        focused: true,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.frame_body(ui));
}

fn open(ctx: &egui::Context, app: &mut crate::App) {
    app.settings_page.watch.activate();
    app.open_settings();
    frame(ctx, app); // seed the test watcher with the file as it stood on entry
}

fn write_and_frame(path: &PathBuf, ctx: &egui::Context, app: &mut crate::App, text: &str) {
    std::fs::write(path, text).unwrap();
    frame(ctx, app);
}

#[test]
fn an_external_edit_applies_on_the_next_frame() {
    let path = temp_file("auto");
    let ctx = egui::Context::default();
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::App::new();
            app.settings.font_size = 19.0;
            app.settings.wrap = true;
            app.settings.save();
            open(&ctx, &mut app);
            let mut edited = app.settings.clone();
            edited.font_size = 27.0;
            edited.wrap = false;
            write_and_frame(&path, &ctx, &mut app, &edited.render());
            assert_eq!(app.settings.font_size, 27.0);
            assert!(!app.settings.wrap);
            assert_eq!(
                app.settings_page.status.as_deref(),
                Some(i18n::t("settings-reloaded").as_str())
            );
        });
    });
}

#[test]
fn an_unsaved_draft_is_not_replaced_by_an_external_edit() {
    let path = temp_file("busy");
    let ctx = egui::Context::default();
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::App::new();
            app.settings.font_size = 19.0;
            app.settings.font_file = Some("keep.ttf".into());
            app.settings.save();
            open(&ctx, &mut app);
            let draft = app.settings_page.draft.as_mut().expect("the editable document");
            let line = draft
                .document()
                .sections
                .iter()
                .flat_map(|section| &section.items)
                .find_map(|item| match item {
                    crate::configure::conf::Item::Setting(setting) if setting.key == "Size" => {
                        Some(setting.line)
                    }
                    _ => None,
                })
                .expect("the font size row");
            assert!(draft.set_literal(line, "27"));
            let original_draft = draft.text().to_owned();
            frame(&ctx, &mut app);
            assert!(app.state[app.active].edit.dirty);
            let mut edited = app.settings.clone();
            edited.font_size = 29.0;
            write_and_frame(&path, &ctx, &mut app, &edited.render());
            assert_eq!(app.settings.font_size, 19.0, "no reload while the draft is unsaved");
            assert_eq!(
                app.settings_page.status.as_deref(),
                Some(i18n::t("settings-file-changed").as_str())
            );
            assert_eq!(
                app.settings_page.draft.as_ref().expect("the draft").text(),
                original_draft,
                "the user's draft is untouched"
            );
            app.settings_page.draft = None;
            frame(&ctx, &mut app);
            assert_eq!(app.settings.font_size, 29.0, "dropping the draft reloads the disk text");
            assert_eq!(
                app.settings_page.status.as_deref(),
                Some(i18n::t("settings-reloaded").as_str())
            );
        });
    });
}

#[test]
fn the_pages_own_save_is_not_reported_as_an_external_edit() {
    let path = temp_file("own");
    let ctx = egui::Context::default();
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::App::new();
            app.settings.font_size = 19.0;
            app.settings.save();
            open(&ctx, &mut app);
            app.settings.font_size = 25.0;
            app.settings.save();
            frame(&ctx, &mut app);
            assert_eq!(app.settings.font_size, 25.0);
            assert_eq!(app.settings_page.status, None);
            let mut edited = app.settings.clone();
            edited.font_size = 31.0;
            write_and_frame(&path, &ctx, &mut app, &edited.render());
            assert_eq!(app.settings.font_size, 31.0, "a later external edit still arrives");
        });
    });
}

#[test]
fn a_broken_external_edit_keeps_the_live_settings() {
    let path = temp_file("broken");
    let ctx = egui::Context::default();
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::App::new();
            app.settings.font_size = 23.0;
            app.settings.save();
            open(&ctx, &mut app);
            let broken = "# silens settings v2\n[Window]\nwrap = 12\n";
            write_and_frame(&path, &ctx, &mut app, broken);
            assert_eq!(app.settings.font_size, 23.0);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
            assert_eq!(
                app.settings_page.status.as_deref(),
                Some(i18n::t("settings-reload-failed").as_str())
            );
        });
    });
}
