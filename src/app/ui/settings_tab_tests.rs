//! Settings is an ordinary tab whose body is the settings form: one copy, closable, not special.

use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 900.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn labels(output: &egui::FullOutput) -> Vec<(String, Pos2)> {
    fn gather(shape: &egui::epaint::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                out.push((text.galley.text().to_owned(), text.pos + text.galley.size() * 0.5));
            }
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    gather(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &output.shapes {
        gather(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn settings_appears_as_a_single_tab_and_yields_to_documents() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let mut app = crate::App::new();
        app.open_settings();
        app.open_settings();
        let shown = labels(&frame(&ctx, &mut app, Vec::new()));
        assert!(shown.iter().any(|(text, _)| text == "Settings"), "{shown:?}");
        assert_eq!(app.tabs.len(), 1, "opening Settings twice reuses its tab");
        assert_eq!(app.resolved_config(), crate::configure::SETTINGS_CONFIG);
        assert!(app.tabs[0].name().ends_with(".conf"));

        app.new_untitled();
        assert!(!app.settings_page.open, "a new document takes the foreground");
        assert_eq!(app.tabs.len(), 2, "the settings tab stays open beside the document");
        app.open_settings();
        assert_eq!(app.tabs.len(), 2, "opening Settings again does not add a third tab");
        assert!(app.settings_page.open);
        assert_eq!(app.active, 0, "the existing settings tab comes back to the front");
        app.activate(1);
        assert!(!app.settings_page.open, "activating a document leaves settings");
        app.open_settings();
        app.close_settings();
        assert!(!app.settings_page.open, "closing the settings tab returns to the document");
        assert_eq!(app.tabs.len(), 1, "closing Settings closes only its own tab");
        let closed = labels(&frame(&ctx, &mut app, Vec::new()));
        assert_eq!(app.resolved_config(), crate::configure::PLAIN_CONFIG);
        assert!(!closed.iter().any(|(text, _)| text == "Reload settings"), "{closed:?}");
    });
}

#[test]
fn the_settings_chip_close_button_closes_only_settings() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let mut app = crate::gui::harness::app_with("document words");
        app.open_settings();
        let shown = labels(&frame(&ctx, &mut app, Vec::new()));
        let (_, tab_title) = shown
            .iter()
            .filter(|(text, _)| text.ends_with(".conf"))
            .min_by(|a, b| a.1.y.total_cmp(&b.1.y))
            .expect("settings tab title");
        let title_w = ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(
                    app.tabs[app.active].name().to_owned(),
                    egui::FontId::proportional(12.5),
                    egui::Color32::WHITE,
                )
                .size()
                .x
        });
        let width = (title_w + 82.0).clamp(96.0, 260.0);
        // The chip paints its title 18 px from its left edge, then its × at right - 14.
        let close_at = Pos2::new(tab_title.x - title_w * 0.5 - 18.0 + width - 14.0, tab_title.y);
        let button = |pressed| Event::PointerButton {
            pos: close_at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let _ =
            frame(&ctx, &mut app, vec![Event::PointerMoved(close_at), button(true), button(false)]);
        assert!(!app.settings_page.open, "× closes the settings tab");
        assert_eq!(app.tabs.len(), 1, "the document behind it stays open");
        assert_eq!(app.active, 0);
    });
}

#[test]
fn only_the_settings_file_resolves_to_the_settings_configuration() {
    let dir = std::env::temp_dir()
        .join("silens-tests")
        .join(format!("settings-config-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let settings_path = dir.join("settings.conf");
    let other = dir.join("plain.conf");
    std::fs::write(&other, "just a plain configuration file\n").unwrap();
    assert!(!crate::CONFIGURES.iter().any(|configure| configure.name() == "设置"));
    assert!(crate::configure::handler_by_name("设置").is_none());
    assert_eq!(crate::configure::configure(crate::configure::SETTINGS_CONFIG).name(), "设置");
    crate::settings::settings::with_test_path(settings_path.clone(), || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let mut app = crate::App::new();
            app.open(other.clone());
            assert_eq!(app.resolved_config(), crate::configure::PLAIN_CONFIG);
            assert!(!app.config_choices().contains(&crate::configure::SETTINGS_CONFIG));
            app.settings.config_for.insert("conf".to_owned(), "设置".to_owned());
            app.open(other.clone());
            assert_eq!(app.resolved_config(), crate::configure::PLAIN_CONFIG);
            assert!(!app.config_choices().contains(&crate::configure::SETTINGS_CONFIG));
            app.open_settings();
            let settings_index = app
                .tabs
                .iter()
                .position(|doc| doc.name() == "settings.conf")
                .expect("the settings file opens as a document tab");
            assert_eq!(app.resolved_config_for(settings_index), crate::configure::SETTINGS_CONFIG);
            assert_eq!(app.active, settings_index);
            assert_eq!(app.config_choices(), vec![crate::configure::SETTINGS_CONFIG]);
            assert!(app.state[settings_index].edit.editor.is_none(), "no parallel text buffer");
            assert_eq!(app.settings.session.len(), 1, "only the plain file is session state");

            let mut next = crate::App::new();
            next.settings = crate::settings::Settings::load();
            next.restore_session();
            let names: Vec<_> = next.tabs.iter().map(|doc| doc.name().to_owned()).collect();
            assert_eq!(names, vec!["plain.conf"], "Settings is never restored with documents");
            assert!(!next.settings_page.open, "a restart must not bring Settings to the front");
        });
    });
}

#[test]
fn settings_is_an_editable_configuration_but_keeps_no_parallel_text_buffer() {
    let dir = std::env::temp_dir()
        .join("silens-tests")
        .join(format!("settings-edit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let settings_path = dir.join("settings.conf");
    crate::settings::settings::with_test_path(settings_path.clone(), || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.settings.tab_width = 8;
            app.settings.save();
            app.settings_page.watch.activate();
            app.open_settings();
            let _ = frame(&ctx, &mut app, Vec::new());
            let configure = crate::configure::configure(app.resolved_config());
            assert_eq!(configure.aspect(), crate::configure::Aspect::Edit);
            assert_eq!(configure.aspect().label(), crate::i18n::t("aspect-edit"));
            assert!(app.editable());
            assert!(app.state[app.active].edit.editor.is_none(), "the page is the only editor");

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
            let _ = frame(&ctx, &mut app, Vec::new());
            assert_eq!(app.settings.tab_width, 8, "editing the draft is not applying it");
            assert!(app.state[app.active].edit.dirty, "the tab marks the draft unsaved");
            app.apply(crate::Action::Save, &ctx);
            assert_eq!(app.settings.tab_width, 11, "Save applies the checked draft");
            let saved = std::fs::read_to_string(&settings_path).unwrap();
            assert!(saved.contains("Tab width = 11"), "{saved}");
            // Save As has no second destination for settings; it saves the one file.
            app.apply(crate::Action::SaveAs, &ctx);
            assert_eq!(std::fs::read_to_string(&settings_path).unwrap(), saved);
            assert!(std::path::Path::new(&settings_path).exists());
        });
    });
}
