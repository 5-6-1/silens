//! The settings tab owns its keys and shows only what the search asked for.

use super::{Hit, first_hit};
use crate::settings::settings::fields::FieldId;
use egui::{Pos2, Rect, vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    frame_in(ctx, app, events, 1600.0)
}

fn frame_in(
    ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>, height: f32,
) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, height))),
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

#[test]
fn a_category_chip_limits_the_page_to_that_group() {
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        app.settings_page.category = Some("settings-group-editor");
        let labels = texts(&mut app, Vec::new());
        assert!(labels.iter().any(|label| label == "Editor"), "{labels:?}");
        assert!(labels.iter().any(|label| label == "Wrap lines"), "{labels:?}");
        assert!(!labels.iter().any(|label| label == "Theme"), "{labels:?}");
        let labels = texts(&mut app, Vec::new());
        assert_eq!(
            labels.iter().filter(|label| *label == "Editor").count(),
            2,
            "one outline chip and one group heading: {labels:?}"
        );
        // A search is global: it looks in every group while text is in the field.
        app.settings_page.query = "renderer".to_owned();
        let labels = texts(&mut app, Vec::new());
        assert!(labels.iter().any(|label| label == "Renderer"), "{labels:?}");
        app.settings_page.query.clear();
        app.settings_page.category = None;
        let labels = texts(&mut app, Vec::new());
        assert!(labels.iter().any(|label| label == "Appearance"), "{labels:?}");
        assert!(labels.iter().any(|label| label == "Keyboard"), "{labels:?}");
    });
}

#[test]
fn a_search_reaches_the_first_row_across_all_groups() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        assert_eq!(first_hit("RENDERER"), Some(Hit::Field(FieldId::Renderer)));
        assert_eq!(first_hit("wrap"), Some(Hit::Field(FieldId::Wrap)));
        assert_eq!(first_hit("Page brightness"), Some(Hit::Field(FieldId::Brightness)));
        assert_eq!(first_hit("keys"), Some(Hit::KeyMode));
        assert_eq!(first_hit("nothing like this exists"), None);
        assert_eq!(first_hit(""), None);
    });
}

#[test]
fn configuration_owned_parameters_are_on_the_settings_page() {
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        app.settings_page.query = "outline".to_owned();
        let labels = texts(&mut app, Vec::new());
        assert!(labels.iter().any(|label| label == "Markdown"), "{labels:?}");
        assert!(labels.iter().any(|label| label == "Outline"), "{labels:?}");
        let markdown =
            crate::configure::CONFIGURES.iter().position(|one| one.name() == "Markdown").unwrap();
        assert_eq!(first_hit("outline"), Some(Hit::Parameter(markdown, "outline")));
        app.settings_page.query = "renderer".to_owned();
        let labels = texts(&mut app, Vec::new());
        assert!(!labels.iter().any(|label| label == "Markdown"), "{labels:?}");
    });
}

#[test]
fn the_renderer_row_explains_that_it_needs_a_restart() {
    let mut app = crate::gui::harness::app_with("document words");
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        app.settings_page.query = "renderer".to_owned();
        let note = "The renderer applies after restarting.";
        for value in ["auto", "glow"] {
            app.settings.renderer = value.to_owned();
            let labels = texts(&mut app, Vec::new());
            assert!(labels.iter().any(|label| label == note), "{value}: {labels:?}");
        }
    });
}

#[test]
fn enter_moves_focus_to_the_first_hit() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        app.open_settings();
        let _ = frame_in(&ctx, &mut app, Vec::new(), 560.0);
        let search_id = egui::Id::unique("settings-search");
        ctx.memory_mut(|memory| memory.request_focus(search_id));
        let _ = frame_in(&ctx, &mut app, Vec::new(), 560.0);
        assert!(ctx.memory(|memory| memory.has_focus(search_id)));
        let _ = frame_in(&ctx, &mut app, vec![egui::Event::Text("brightness".to_owned())], 560.0);
        assert_eq!(app.settings_page.query, "brightness");
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = frame_in(&ctx, &mut app, vec![enter], 560.0);
        let focused = ctx.memory(|memory| memory.focused());
        assert!(focused.is_some(), "Enter left nothing focused");
        assert_ne!(focused, Some(search_id), "focus stayed in the search field");
        let _ = frame_in(&ctx, &mut app, vec![egui::Event::Text("zzz".to_owned())], 560.0);
        assert_eq!(app.settings_page.query, "brightness", "typing went back into the search");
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
        let _ = frame_in(&ctx, &mut app, chord(egui::Key::N), 900.0);
        assert_eq!(app.tabs.len(), 2, "Ctrl+N opened a tab from the settings page");
        let _ = frame_in(&ctx, &mut app, chord(egui::Key::W), 900.0);
        assert_eq!(app.tabs.len(), 2, "Ctrl+W closed the document behind the settings page");
        let _ = frame_in(&ctx, &mut app, chord(egui::Key::F), 900.0);
        assert!(!app.find.open, "Ctrl+F opened find behind the settings page");
        let _ = frame_in(&ctx, &mut app, chord(egui::Key::E), 900.0);
        assert_eq!(app.resolved_config(), crate::configure::SETTINGS_CONFIG);
        assert!(app.settings_page.open);

        // The gate is the settings tab's, not a permanent pause of the window's keys.
        app.close_settings();
        let _ = frame_in(&ctx, &mut app, chord(egui::Key::N), 900.0);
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
fn the_settings_page_shows_the_read_only_notes_of_the_visible_groups() {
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
        app.settings_page.category = Some(super::GROUPS[1]);
        let filtered = texts(&mut app, Vec::new());
        let keys = crate::settings::settings::notes::KEYS;
        let editor = super::super::settings_note::segments(&crate::i18n::t(keys[1]));
        let appearance = super::super::settings_note::segments(&crate::i18n::t(keys[0]));
        assert!(filtered.iter().any(|label| label == &editor[0].text));
        assert!(
            !filtered.iter().any(|label| label == &appearance[0].text),
            "hidden groups do not show their notes: {filtered:?}"
        );
    });
}
