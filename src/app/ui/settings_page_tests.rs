//! The settings tab owns its keys and shows only what the search asked for.

use egui::{Pos2, Rect, vec2};

fn texts(app: &mut crate::App, events: Vec<egui::Event>) -> Vec<String> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 1600.0))),
        focused: true,
        events,
        ..Default::default()
    };
    let output = crate::test_frame::run(&ctx, input, |ui| app.frame_body(ui));
    let mut labels = Vec::new();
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
    for clipped in &output.shapes {
        gather(&clipped.shape, &mut labels);
    }
    labels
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
fn the_settings_tab_shows_its_controls_instead_of_the_document() {
    let mut app = crate::gui::harness::app_with("document words");
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        assert!(app.settings_page.open);
        let labels = texts(&mut app, Vec::new());
        for wanted in ["Settings", "Reload settings", "Restore defaults"] {
            assert!(labels.iter().any(|label| label == wanted), "missing {wanted}: {labels:?}");
        }
        assert!(
            !labels.iter().any(|label| label.contains("document words")),
            "the page replaces the body: {labels:?}"
        );
        app.apply(crate::Action::RestoreDefaultSettings, &egui::Context::default());
        assert!(app.settings_page.open, "the menu entry brings the page forward");
        assert!(app.settings_page.confirm_defaults, "the scope is explained before restoring");
    });
}

#[test]
fn searching_the_settings_page_hides_unrelated_controls() {
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        app.settings_page.query = "renderer".to_owned();
        let labels = texts(&mut app, Vec::new());
        assert!(labels.iter().any(|label| label == "Renderer"), "missing renderer row: {labels:?}");
        assert!(
            !labels.iter().any(|label| label == "Theme"),
            "theme should be filtered: {labels:?}"
        );
        assert!(labels.iter().any(|label| label == "Appearance"), "group title: {labels:?}");
        assert!(
            !labels.iter().any(|label| label == "Editor"),
            "empty groups are left out: {labels:?}"
        );
        assert!(
            !labels.iter().any(|label| label == "Keyboard"),
            "an unrelated group title stays hidden: {labels:?}"
        );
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
        app.settings_page.query = "wrap".to_owned();
        let labels = texts(&mut app, Vec::new());
        assert!(labels.iter().any(|label| label == "Editor"), "{labels:?}");
        assert!(labels.iter().any(|label| label == "Wrap lines"), "{labels:?}");
        assert!(!labels.iter().any(|label| label == "Appearance"), "{labels:?}");
        assert!(!labels.iter().any(|label| label == "Window"), "{labels:?}");
    });
}
