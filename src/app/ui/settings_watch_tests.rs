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
            app.settings.tab_width = 8;
            app.settings.auto_load_large = false;
            app.settings.save();
            open(&ctx, &mut app);
            let mut edited = app.settings.clone();
            edited.tab_width = 12;
            edited.auto_load_large = true;
            write_and_frame(&path, &ctx, &mut app, &edited.render());
            assert_eq!(app.settings.tab_width, 12);
            assert!(app.settings.auto_load_large);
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
            app.settings.tab_width = 8;
            app.settings.renderer = "glow".to_owned();
            app.settings.save();
            open(&ctx, &mut app);
            let draft = app.settings_page.draft.as_mut().expect("the editable document");
            let line = draft
                .document()
                .sections
                .iter()
                .flat_map(|section| &section.items)
                .find_map(|item| match item {
                    crate::configure::conf::Item::Setting(setting)
                        if setting.key == "Tab width" =>
                    {
                        Some(setting.line)
                    }
                    _ => None,
                })
                .expect("the tab width row");
            assert!(draft.set_literal(line, "11"));
            let original_draft = draft.text().to_owned();
            frame(&ctx, &mut app);
            assert!(app.state[app.active].edit.dirty);
            let mut edited = app.settings.clone();
            edited.tab_width = 12;
            write_and_frame(&path, &ctx, &mut app, &edited.render());
            assert_eq!(app.settings.tab_width, 8, "no reload while the draft is unsaved");
            assert_eq!(
                app.settings_page.status.as_deref(),
                Some(i18n::t("settings-file-changed").as_str())
            );
            assert_eq!(
                app.settings_page.draft.as_ref().expect("the draft").text(),
                original_draft,
                "the user's draft is untouched"
            );
            let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
            assert!(app.reload_tab(app.active, &path, modified));
            app.settings_page.draft = None;
            app.choose_config(crate::configure::SETTINGS_CONFIG);
            frame(&ctx, &mut app);
            assert_eq!(app.settings.tab_width, 12, "dropping the draft reloads the disk text");
            assert_eq!(
                app.settings_page.status.as_deref(),
                Some(i18n::t("settings-reloaded").as_str())
            );
        });
    });
}

#[test]
fn the_pages_own_save_still_refreshes_from_its_file() {
    let path = temp_file("own");
    let ctx = egui::Context::default();
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::App::new();
            app.settings.tab_width = 8;
            app.settings.save();
            open(&ctx, &mut app);
            app.settings.tab_width = 10;
            app.settings.save();
            frame(&ctx, &mut app);
            assert_eq!(app.settings.tab_width, 10);
            assert_eq!(
                app.settings_page.status.as_deref(),
                Some(i18n::t("settings-reloaded").as_str())
            );
            let mut edited = app.settings.clone();
            edited.tab_width = 12;
            write_and_frame(&path, &ctx, &mut app, &edited.render());
            assert_eq!(app.settings.tab_width, 12, "a later external edit still arrives");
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
            app.settings.tab_width = 8;
            app.settings.save();
            open(&ctx, &mut app);
            let broken = "# silens settings v2\n[Window]\nwrap = 12\n";
            write_and_frame(&path, &ctx, &mut app, broken);
            assert_eq!(app.settings.tab_width, 8);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
            assert_eq!(
                app.settings_page.status.as_deref(),
                Some(i18n::t("settings-reload-failed").as_str())
            );
        });
    });
}
