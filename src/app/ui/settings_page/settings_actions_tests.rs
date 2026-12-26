//! Reloading and restoring settings act on the one file and leave the open window intact.

use crate::i18n::Locale;
use crate::settings::Settings;
use std::path::PathBuf;

fn temp_file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join("silens-tests")
        .join(format!("actions-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("settings.conf")
}

#[test]
fn reloading_reads_values_edited_on_disk() {
    let path = temp_file("reload");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut original = Settings::default_for(Locale::En);
            original.font_size = 19.0;
            original.wrap = true;
            original.save();
            let mut app = crate::App::new();
            app.settings = original.clone();
            assert_eq!(app.settings.font_size, 19.0);
            let mut edited = original.clone();
            edited.font_size = 27.0;
            edited.wrap = false;
            edited.save();
            assert!(app.reload_settings());
            assert_eq!(app.settings.font_size, 27.0);
            assert!(!app.settings.wrap);
        });
    });
}

#[test]
fn a_broken_reload_keeps_the_old_settings_and_the_file() {
    let path = temp_file("broken");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut original = Settings::default_for(Locale::En);
            original.font_size = 23.0;
            original.wrap = false;
            original.save();
            let mut app = crate::App::new();
            app.settings = original.clone();
            assert_eq!(app.settings.font_size, 23.0);
            let mut broken = original.render_settings();
            broken.push_str("\nwrap = 12\n");
            std::fs::write(&path, &broken).unwrap();
            assert!(!app.reload_settings());
            assert_eq!(app.settings.font_size, 23.0);
            assert!(!app.settings.wrap);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
        });
    });
}

#[test]
fn restoring_defaults_backs_up_the_file_and_keeps_the_interface_language() {
    let path = temp_file("restore");
    let ctx = egui::Context::default();
    crate::i18n::with_locale(Locale::ZhHans, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::App::new();
            app.settings.font_size = 29.0;
            app.settings.lang = "en".to_owned();
            app.settings.wrap = false;
            app.settings.save();
            let before = std::fs::read_to_string(&path).unwrap();
            app.open_settings();
            app.restore_default_settings(&ctx);
            let fresh = Settings::default_for(Locale::ZhHans);
            assert_eq!(app.settings.font_size, fresh.font_size);
            assert_eq!(app.settings.lang, fresh.lang);
            assert_eq!(app.settings.wrap, fresh.wrap);
            let backup = path.with_extension("conf.bak");
            assert_eq!(std::fs::read_to_string(backup).unwrap(), before);
            assert!(!app.settings_page.confirm_defaults);
            assert!(app.settings_page.status.is_some());
        });
    });
}

#[test]
fn a_refused_reload_records_the_bad_lines_and_a_good_one_clears_them() {
    let path = temp_file("diagnostics");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut original = Settings::default_for(Locale::En);
            original.font_size = 23.0;
            original.wrap = false;
            original.save();
            let mut app = crate::App::new();
            app.settings = original.clone();
            let mut broken = original.render_settings();
            broken.push_str("\nwrap = 12\nfont_size = \"big\"\n");
            let line = broken.lines().count() - 1;
            std::fs::write(&path, &broken).unwrap();
            assert!(!app.reload_settings());
            assert_eq!(app.settings.font_size, 23.0);
            assert!(!app.settings.wrap);
            let diagnostics = &app.settings_page.diagnostics;
            assert_eq!(diagnostics.len(), 2);
            assert_eq!(diagnostics[0].key.as_deref(), Some("wrap"));
            assert_eq!(diagnostics[0].line, line);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
            std::fs::write(&path, original.render()).unwrap();
            assert!(app.reload_settings());
            assert!(app.settings_page.diagnostics.is_empty());
        });
    });
}

#[test]
fn a_handwritten_localized_sidebar_width_reaches_the_window_and_survives_exit() {
    let path = temp_file("sidebar-legacy");
    crate::i18n::with_locale(Locale::ZhHans, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            std::fs::write(&path, "[窗口]\n侧栏宽度 = 300\n").unwrap();
            let loaded = Settings::try_load().expect("a handwritten file is valid settings");
            let mut app = crate::App::new();
            app.settings = loaded;
            app.sidebar_width = app.settings.sidebar_width;
            assert_eq!(app.settings.sidebar_width, 300.0);
            assert_eq!(app.sidebar_width, 300.0, "the first frame uses the file, not the default");
            app.persist();
            assert_eq!(
                Settings::try_load().unwrap().sidebar_width,
                300.0,
                "exit keeps 300, not 240"
            );
        });
    });
}

#[test]
fn reloading_or_restoring_widths_updates_the_open_window_before_it_persists() {
    let path = temp_file("sidebar-live");
    let ctx = egui::Context::default();
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::App::new();
            app.settings.sidebar_width = 240.0;
            app.sidebar_width = 240.0;
            app.settings.save();
            let mut edited = app.settings.clone();
            edited.sidebar_width = 320.0;
            edited.save();
            assert!(app.reload_settings());
            assert_eq!(app.settings.sidebar_width, 320.0);
            assert_eq!(app.sidebar_width, 320.0, "the open window follows the reload");
            app.persist();
            assert_eq!(
                Settings::try_load().unwrap().sidebar_width,
                320.0,
                "exit must not roll back"
            );
            app.open_settings();
            app.restore_default_settings(&ctx);
            let fresh = Settings::default_for(Locale::En).sidebar_width;
            assert_eq!(app.settings.sidebar_width, fresh);
            assert_eq!(app.sidebar_width, fresh, "restoring defaults also moves the live outline");
            app.persist();
            assert_eq!(Settings::try_load().unwrap().sidebar_width, fresh);
        });
    });
}
