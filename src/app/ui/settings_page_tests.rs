//! The body of the settings file shows its controls without the old dedicated page chrome.

use egui::{Pos2, Rect, vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 1600.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn texts(app: &mut crate::App, events: Vec<egui::Event>) -> Vec<String> {
    let ctx = egui::Context::default();
    let output = frame(&ctx, app, events);
    let mut labels = Vec::new();
    for clipped in &output.shapes {
        gather(&clipped.shape, &mut labels);
    }
    labels
}

fn gather(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
    match shape {
        egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_owned()),
        egui::epaint::Shape::Vec(shapes) => {
            for shape in shapes {
                gather(shape, out);
            }
        }
        _ => {}
    }
}

#[test]
fn defaults_follow_the_interface_language() {
    use crate::i18n::Locale;
    let english = crate::settings::Settings::default_for(Locale::En);
    let chinese = crate::settings::Settings::default_for(Locale::ZhHans);
    assert_eq!(english.lang, "en");
    assert_eq!(chinese.lang, "zh-Hans");
    let plain = crate::settings::Settings::default();
    for settings in [&english, &chinese] {
        assert_eq!(settings.wrap, plain.wrap);
        assert_eq!(settings.theme, plain.theme);
        assert_eq!(settings.font_size, plain.font_size);
        assert_eq!(settings.tab_width, plain.tab_width);
    }
}

#[test]
fn the_body_shows_controls_without_the_old_page_chrome() {
    let mut app = crate::gui::harness::app_with("document words");
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        assert!(app.settings_page.open);
        let labels = texts(&mut app, Vec::new());
        for wanted in ["Renderer", "Wrap lines", "Page brightness", "Tab width"] {
            assert!(labels.iter().any(|label| label == wanted), "missing {wanted}: {labels:?}");
        }
        assert!(!labels.iter().any(|label| label.contains("document words")));
        for gone in ["Reload settings", "Restore defaults", "Search settings"] {
            assert!(!labels.iter().any(|label| label == gone), "old chrome {gone}: {labels:?}");
        }
        // Each category appears once, as its heading -- there are no chips or outline duplicates.
        for heading in ["Appearance", "Editor", "Window", "Keyboard"] {
            assert_eq!(
                labels.iter().filter(|label| *label == heading).count(),
                1,
                "duplicate category chrome for {heading}: {labels:?}"
            );
        }
        app.apply(crate::Action::RestoreDefaultSettings, &egui::Context::default());
        assert!(app.settings_page.open, "the menu entry brings the settings file forward");
        assert!(app.settings_page.confirm_defaults, "the scope is explained before restoring");
        let labels = texts(&mut app, Vec::new());
        assert!(labels.iter().any(|label| label == "Restore defaults"));
    });
}

#[test]
fn settings_are_grouped_under_translated_headings() {
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let labels = texts(&mut app, Vec::new());
        for wanted in ["Appearance", "Editor", "Window", "Keyboard"] {
            assert!(
                labels.iter().any(|label| label == wanted),
                "missing group {wanted}: {labels:?}"
            );
        }
    });
}

#[test]
fn configuration_owned_parameters_are_on_the_settings_body() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let mut app = crate::App::new();
        app.open_settings();
        let labels = texts(&mut app, Vec::new());
        assert!(labels.iter().any(|label| label == "Markdown"), "{labels:?}");
        assert!(labels.iter().any(|label| label == "Outline"), "{labels:?}");
    });
}

#[test]
fn the_renderer_row_explains_that_it_needs_a_restart() {
    let mut app = crate::gui::harness::app_with("document words");
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let note = "The renderer applies after restarting.";
        for value in ["auto", "glow"] {
            app.settings.renderer = value.to_owned();
            let labels = texts(&mut app, Vec::new());
            assert!(labels.iter().any(|label| label == note), "{value}: {labels:?}");
        }
    });
}

#[test]
fn the_file_menu_offers_reload_and_restore_defaults() {
    use egui::epaint::Shape;
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let output = frame(&ctx, &mut app, Vec::new());
        let mut file = None;
        for clipped in &output.shapes {
            if let Shape::Text(text) = &clipped.shape
                && text.galley.text() == "File"
            {
                file = Some(text.pos + text.galley.size() * 0.5);
            }
        }
        let at = file.expect("the File menu button");
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ =
            frame(&ctx, &mut app, vec![egui::Event::PointerMoved(at), button(true), button(false)]);
        let output = frame(&ctx, &mut app, Vec::new());
        let mut labels = Vec::new();
        for clipped in &output.shapes {
            gather(&clipped.shape, &mut labels);
        }
        for wanted in ["Reload settings", "Restore default settings"] {
            assert!(labels.iter().any(|label| label == wanted), "missing {wanted}: {labels:?}");
        }
    });
}

#[test]
fn the_settings_page_owns_the_keyboard() {
    let ctx = egui::Context::default();
    let mut app = crate::gui::harness::app_with("text");
    app.settings.key_mode = crate::settings::KeyMode::Normal;
    app.mode = crate::configure::Mode::Edit;
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let mods = egui::Modifiers::CTRL.plus(egui::Modifiers::COMMAND);
        let chord = |key| {
            vec![
                egui::Event::ModifiersChanged(mods),
                egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: mods,
                },
            ]
        };
        let _ = frame(&ctx, &mut app, chord(egui::Key::N));
        assert_eq!(app.tabs.len(), 2, "Ctrl+N opened a tab from the settings page");
        let _ = frame(&ctx, &mut app, chord(egui::Key::W));
        assert_eq!(app.tabs.len(), 2, "Ctrl+W closed the document behind the settings page");
        let _ = frame(&ctx, &mut app, chord(egui::Key::F));
        assert!(!app.find.open, "Ctrl+F opened find behind the settings page");
        let _ = frame(&ctx, &mut app, chord(egui::Key::E));
        assert_eq!(app.resolved_config(), crate::configure::SETTINGS_CONFIG);
        assert!(app.settings_page.open);

        // The gate is the settings tab's, not a permanent pause of the window's keys.
        app.close_settings();
        let _ = frame(&ctx, &mut app, chord(egui::Key::N));
        assert_eq!(app.tabs.len(), 2, "Ctrl+N did not work after closing settings");
    });
}

#[test]
fn the_font_file_row_shows_its_placeholder_and_picker_button() {
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let labels = texts(&mut app, Vec::new());
        assert!(
            labels.iter().any(|label| label == "Font file (.ttf / .otf)"),
            "the text box shows its placeholder: {labels:?}"
        );
        assert!(
            labels.iter().any(|label| label == "Choose file…"),
            "the row offers a native picker: {labels:?}"
        );
    });
}

#[test]
fn the_settings_body_shows_the_read_only_notes_of_every_group() {
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let labels = texts(&mut app, Vec::new());
        for key in crate::settings::settings::notes::KEYS {
            let note = crate::i18n::t(key);
            let runs = super::super::settings_note::segments(&note);
            assert!(runs.len() > 1, "the note should exercise inline styling: {note}");
            for run in runs {
                assert!(
                    labels.iter().any(|label| label == &run.text),
                    "missing run {:?} of {note}: {labels:?}",
                    run.text
                );
            }
        }
        assert!(labels.iter().all(|label| !label.contains("**") && !label.contains('`')));
    });
}
