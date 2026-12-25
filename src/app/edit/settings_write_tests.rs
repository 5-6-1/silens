//! A broken typed settings buffer cannot overwrite the file that the next reload would reject.

use crate::i18n::Locale;
use crate::settings::Settings;

fn directory(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join("silens-tests").join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_save_that_drops_a_required_row_keeps_the_previous_file_and_dirty_buffer() {
    let path = directory("settings-required-save").join("settings.conf");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let mut original = Settings::default_for(Locale::En);
            original.tab_width = 9;
            original.save();
            let good = std::fs::read_to_string(&path).unwrap();
            let bad = good
                .lines()
                .filter(|line| !line.starts_with("Tab width =") && !line.starts_with("Tab width."))
                .collect::<Vec<_>>()
                .join("\n");
            let mut app = crate::App::new();
            app.settings = original;
            app.open(path.clone());
            app.state[0].edit.editor = Some(crate::app::doc::Doc::new(bad));
            app.state[0].edit.dirty = true;

            app.save();

            assert_eq!(std::fs::read_to_string(&path).unwrap(), good, "the disk stays valid");
            assert_eq!(app.settings.tab_width, 9, "the previous settings stay in force");
            assert!(app.state[0].edit.dirty, "the refused buffer is still unsaved");
            assert!(app.settings_page.diagnostics.iter().any(|problem| {
                problem.key.as_deref() == Some("tab_width") && problem.line == 0
            }));
            assert_eq!(app.notice_level(), Some(crate::app::ui::notice::Level::Error));
            assert!(app.notice_text().unwrap().contains("not saved"));
            let _ = std::fs::remove_dir_all(path.parent().unwrap());
        });
    });
}

#[test]
fn save_as_over_settings_also_refuses_missing_required_rows() {
    let dir = directory("settings-required-save-as");
    let path = dir.join("settings.conf");
    let source = dir.join("draft.txt");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let original = Settings::default_for(Locale::En);
            original.save();
            let good = std::fs::read_to_string(&path).unwrap();
            std::fs::write(&source, "# silens settings v2\n[Editor]\n").unwrap();
            let mut app = crate::App::new();
            app.open(source);
            app.state[0].edit.dirty = true;

            app.save_as_to(&path);

            assert_eq!(std::fs::read_to_string(&path).unwrap(), good);
            assert!(app.state[0].edit.dirty);
            assert!(!app.settings_page.diagnostics.is_empty());
            assert_eq!(app.notice_level(), Some(crate::app::ui::notice::Level::Error));
            let _ = std::fs::remove_dir_all(dir);
        });
    });
}

#[test]
fn a_handwritten_conf_in_the_same_folder_is_not_forced_through_the_schema() {
    let dir = directory("settings-hand-save");
    let path = dir.join("settings.conf");
    let notes = dir.join("notes.conf");
    crate::i18n::with_locale(Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            Settings::default_for(Locale::En).save();
            let hand = "[release]\nretry = 2\nhand = \"kept\"\n";
            std::fs::write(&notes, hand).unwrap();
            let mut app = crate::App::new();
            app.open(notes.clone());
            app.state[0].edit.editor =
                Some(crate::app::doc::Doc::new(format!("{hand}extra = true\n")));
            app.state[0].edit.dirty = true;

            app.save();

            assert_eq!(std::fs::read_to_string(&notes).unwrap(), format!("{hand}extra = true\n"));
            assert!(!app.state[0].edit.dirty);
            let _ = std::fs::remove_dir_all(dir);
        });
    });
}
