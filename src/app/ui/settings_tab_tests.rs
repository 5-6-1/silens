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

fn scratch(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join("silens-tests").join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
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
fn a_legacy_close_becomes_a_saved_settings_outline_and_survives_restart() {
    let dir = scratch("settings-outline-open");
    let settings = dir.join("settings.conf");
    std::fs::write(dir.join("view.conf.outline"), "open = false\nwidth = 75.9\n").unwrap();
    crate::settings::settings::with_test_path(settings.clone(), || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.open_settings();
            assert_eq!(app.active_value("outline"), Some(0.0));
            assert!(!app.settings_outline_on());
            let hidden = labels(&frame(&ctx, &mut app, Vec::new()));
            assert!(!hidden.iter().any(|(text, _)| text == "Contents"), "{hidden:?}");
            let saved = std::fs::read_to_string(&settings).unwrap();
            let restarted = crate::settings::Settings::parse_checked(&saved).unwrap();
            assert_eq!(restarted.typography.get("设置").map(String::as_str), Some("outline=0"));
            let mut values = crate::app::startup::config_defaults();
            crate::app::startup::apply_saved_typography(&mut values, &restarted);
            assert_eq!(values[crate::configure::SETTINGS_CONFIG]["outline"], 0.0);
            let sidecar = std::fs::read_to_string(dir.join("view.conf.outline")).unwrap();
            assert!(sidecar.contains("width = none"), "{sidecar}");
            assert!(!sidecar.contains("open ="), "{sidecar}");
            app.set_parameter("outline", 1.0);
            app.persist();
            let shown = labels(&frame(&ctx, &mut app, Vec::new()));
            assert!(shown.iter().any(|(text, _)| text == "Contents"), "{shown:?}");
            let saved = std::fs::read_to_string(&settings).unwrap();
            let restarted = crate::settings::Settings::parse_checked(&saved).unwrap();
            assert!(!restarted.typography.contains_key("设置"), "{saved}");
            let mut values = crate::app::startup::config_defaults();
            crate::app::startup::apply_saved_typography(&mut values, &restarted);
            assert_eq!(values[crate::configure::SETTINGS_CONFIG]["outline"], 1.0);
        });
    });
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn dragging_the_outline_shut_switches_off_its_parameter_and_keeps_the_usable_width() {
    let dir = scratch("settings-outline-close");
    let settings = dir.join("settings.conf");
    crate::settings::settings::with_test_path(settings.clone(), || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.open_settings();
            let shown = labels(&frame(&ctx, &mut app, Vec::new()));
            assert!(shown.iter().any(|(text, _)| text == "Contents"), "{shown:?}");
            let directory = &mut app.settings_page.directory;
            directory.apply_drag(Some(crate::configure::OutlineDrag::Width(100.0)), 240.0, false);
            directory.apply_drag(Some(crate::configure::OutlineDrag::Close), 100.0, true);
            let hidden = {
                let _ = frame(&ctx, &mut app, Vec::new());
                labels(&frame(&ctx, &mut app, Vec::new()))
            };
            assert!(!hidden.iter().any(|(text, _)| text == "Contents"), "{hidden:?}");
            assert_eq!(app.active_value("outline"), Some(0.0));
            let saved = crate::settings::Settings::parse_checked(
                &std::fs::read_to_string(&settings).unwrap(),
            )
            .unwrap();
            assert_eq!(saved.typography.get("设置").map(String::as_str), Some("outline=0"));
            let sidecar = std::fs::read_to_string(dir.join("view.conf.outline")).unwrap();
            assert!(sidecar.contains("width = 240.0"), "{sidecar}");
            app.leave_settings();
            app.open_settings();
            let still_hidden = labels(&frame(&ctx, &mut app, Vec::new()));
            assert!(!still_hidden.iter().any(|(text, _)| text == "Contents"));
            app.set_parameter("outline", 1.0);
            app.persist();
            let restored = labels(&frame(&ctx, &mut app, Vec::new()));
            assert!(restored.iter().any(|(text, _)| text == "Contents"), "{restored:?}");
            assert_eq!(app.settings_page.directory.outline_width(1100.0), Some(240.0));
        });
    });
    let _ = std::fs::remove_dir_all(dir);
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
fn every_conf_can_use_the_settings_configuration_and_keeps_its_own_tab() {
    let dir = scratch("settings-config");
    let settings_path = dir.join("settings.conf");
    let other = dir.join("plain.conf");
    std::fs::write(&other, "just a plain configuration file\n").unwrap();
    assert!(crate::CONFIGURES.iter().any(|configure| configure.name() == "设置"));
    assert_eq!(crate::configure::handler_by_name("设置"), Some(crate::configure::SETTINGS_CONFIG));
    assert_eq!(crate::configure::configure(crate::configure::SETTINGS_CONFIG).name(), "设置");
    crate::settings::settings::with_test_path(settings_path.clone(), || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let mut app = crate::App::new();
            app.open(other.clone());
            assert_eq!(app.resolved_config(), crate::configure::SETTINGS_CONFIG);
            assert!(app.is_settings_tab(app.active));
            assert!(app.config_choices().contains(&crate::configure::SETTINGS_CONFIG));
            app.choose_config(crate::configure::PLAIN_CONFIG);
            assert_eq!(app.resolved_config(), crate::configure::PLAIN_CONFIG);
            assert!(app.config_choices().contains(&crate::configure::SETTINGS_CONFIG));
            app.choose_config(crate::configure::SETTINGS_CONFIG);
            assert_eq!(app.resolved_config(), crate::configure::SETTINGS_CONFIG);
            let mut mapped = crate::App::new();
            mapped.settings.config_for.insert("conf".to_owned(), "默认".to_owned());
            mapped.open(other.clone());
            assert_eq!(mapped.resolved_config(), crate::configure::PLAIN_CONFIG);
            assert!(mapped.config_choices().contains(&crate::configure::SETTINGS_CONFIG));
            mapped.open_settings();
            let app = &mut mapped;
            let settings_index = app
                .tabs
                .iter()
                .position(|doc| doc.name() == "settings.conf")
                .expect("the settings file opens as a document tab");
            assert_eq!(app.resolved_config_for(settings_index), crate::configure::SETTINGS_CONFIG);
            assert_eq!(app.active, settings_index);
            assert!(app.config_choices().contains(&crate::configure::SETTINGS_CONFIG));
            assert!(app.config_choices().len() > 1, "settings is offered beside the other choices");
            assert!(app.state[settings_index].edit.editor.is_none(), "no parallel text buffer");
            assert_eq!(app.settings.session.len(), 2, "settings is ordinary session state");

            let mut next = crate::App::new();
            next.settings = crate::settings::Settings::load();
            next.restore_session();
            let names: Vec<_> = next.tabs.iter().map(|doc| doc.name().to_owned()).collect();
            assert!(names.contains(&"plain.conf".to_owned()), "{names:?}");
            assert!(names.contains(&"settings.conf".to_owned()), "{names:?}");
            assert_eq!(
                next.settings_page.open,
                next.is_settings_tab(next.active),
                "the page follows whichever ordinary tab the session made active"
            );
        });
    });
}

#[test]
fn settings_is_an_editable_configuration_but_keeps_no_parallel_text_buffer() {
    let dir = scratch("settings-edit");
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

#[test]
fn a_plain_conf_edited_as_settings_saves_only_its_own_draft() {
    let dir = scratch("settings-conf-save");
    let settings_path = dir.join("settings.conf");
    let other = dir.join("plain.conf");
    crate::settings::settings::with_test_path(settings_path.clone(), || {
        crate::i18n::with_locale(crate::i18n::Locale::En, || {
            let ctx = egui::Context::default();
            let mut app = crate::App::new();
            app.settings.tab_width = 4;
            app.settings.save();
            let before = std::fs::read(&settings_path).unwrap();
            std::fs::write(&other, app.settings.render_settings()).unwrap();
            app.open(other.clone());
            assert_eq!(app.resolved_config(), crate::configure::SETTINGS_CONFIG);
            let _ = frame(&ctx, &mut app, Vec::new());
            assert_eq!(app.settings_page.draft_path.as_deref(), Some(other.as_path()));
            let draft = app.settings_page.draft.as_mut().expect("the other file's draft");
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
                .expect("the other file's tab width row");
            assert!(draft.set_literal(line, "11"));
            app.apply(crate::Action::Save, &ctx);
            assert!(std::fs::read_to_string(&other).unwrap().contains("Tab width = 11"));
            assert_eq!(
                std::fs::read(&settings_path).unwrap(),
                before,
                "own settings stay untouched"
            );
            assert_eq!(app.settings.tab_width, 4, "the running application keeps its own settings");
        });
    });
}
