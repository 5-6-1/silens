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

#[test]
fn repairing_keeps_readable_values_and_backs_up_the_damaged_file() {
    let path = temp_file("repair");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let defaults = Settings::default_for(Locale::En);
            let mut app = crate::App::new();
            // Reloading resolves the interface locale from `lang`; keep the file and the window
            // in the same language the test pins.
            app.settings.lang = "en".to_owned();
            app.settings.tab_width = defaults.tab_width + 1;
            app.settings.mica = !defaults.mica;
            app.settings.indent_tabs = !defaults.indent_tabs;
            app.settings.save();
            let raw = std::fs::read_to_string(&path).unwrap();
            let damage = |text: &str, key: &str, value: &str| -> String {
                let label = crate::i18n::t(key);
                let mut found = false;
                let out: Vec<String> = text
                    .lines()
                    .map(|line| {
                        if line.starts_with(&format!("{label} = ")) {
                            found = true;
                            format!("{label} = {value}")
                        } else {
                            line.to_owned()
                        }
                    })
                    .collect();
                assert!(found, "the rendered document has a `{label}` row:\n{text}");
                out.join("\n")
            };
            let damaged =
                damage(&damage(&raw, "view-mica", "7"), "settings-indent-tabs", "\"yes\"")
                    + "\nnot a setting line\n";
            std::fs::write(&path, &damaged).unwrap();
            app.repair_settings();
            assert_eq!(app.settings.tab_width, defaults.tab_width + 1, "readable rows survive");
            assert_eq!(app.settings.mica, defaults.mica, "a damaged switch falls back");
            assert_eq!(
                app.settings.indent_tabs, defaults.indent_tabs,
                "an unreadable value falls back"
            );
            let msg = crate::i18n::t("settings-repaired");
            assert_eq!(app.notice_text(), Some(msg.as_str()));
            let repaired = std::fs::read_to_string(&path).unwrap();
            assert_eq!(repaired, app.settings.render_settings(), "the file is written completely");
            assert_eq!(std::fs::read_to_string(path.with_extension("conf.bak")).unwrap(), damaged);
        });
    });
}

#[test]
fn repairing_an_unsaved_settings_page_rewrites_its_draft_and_waits_for_save() {
    let path = temp_file("repair-draft");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut app = crate::App::new();
            app.settings.tab_width = 9;
            app.settings.save();
            let before = std::fs::read_to_string(&path).unwrap();
            app.open_settings();
            app.ensure_settings_draft();
            let draft = app.settings_page.draft.as_ref().unwrap().text().to_owned();
            let mica = crate::i18n::t("view-mica");
            let damaged: String = draft
                .lines()
                .map(|line| {
                    if line.starts_with(&format!("{mica} = ")) {
                        format!("{mica} = 7")
                    } else {
                        line.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert_ne!(damaged, draft, "the draft has a mica row to damage");
            app.settings_page.draft =
                Some(crate::settings::settings::draft::Draft::new(damaged.clone()));
            assert!(app.commit_settings_draft());
            app.repair_settings();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), before, "the file waits for Save");
            let editor = app
                .state
                .get(app.active)
                .and_then(|state| state.edit.editor.as_ref())
                .expect("the settings tab");
            let repaired = editor.text().into_owned();
            assert!(repaired.contains(&format!("{mica} = ")), "the row is rewritten: {repaired}");
            assert!(!repaired.contains(&format!("{mica} = 7")), "the broken value is dropped");
            assert_eq!(repaired, draft, "the editor holds the complete document again");
            assert_eq!(app.settings.tab_width, 9, "the window is not touched before Save");
            let msg = crate::i18n::t("settings-repaired-draft");
            assert_eq!(app.notice_text(), Some(msg.as_str()));
        });
    });
}
