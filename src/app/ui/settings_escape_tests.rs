//! Full-window Escape handling and the hand-back of chords to the document.

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 1100.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

#[test]
fn escape_unwinds_the_settings_page_one_layer_at_a_time() {
    let ctx = egui::Context::default();
    let mut app = crate::gui::harness::app_with("document words");
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let escape = || {
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]
        };
        app.open_settings();
        let _ = frame(&ctx, &mut app, Vec::new());
        app.settings_page.confirm_defaults = true;
        let _ = frame(&ctx, &mut app, escape());
        assert!(app.settings_page.open, "Escape dismissed only the restore question");
        assert!(!app.settings_page.confirm_defaults);
        app.settings_page.pending_shortcut = Some(crate::app::settings_shortcuts::ShortcutPrompt {
            action: "save",
            other: "open".to_owned(),
            chord: "ctrl+o".to_owned(),
        });
        let _ = frame(&ctx, &mut app, escape());
        assert!(app.settings_page.open, "Escape dismissed only the shortcut question");
        assert!(app.settings_page.pending_shortcut.is_none());
        let modifiers = egui::Modifiers::CTRL.plus(egui::Modifiers::COMMAND);
        let ctrl_n = || {
            vec![
                egui::Event::ModifiersChanged(modifiers),
                egui::Event::Key {
                    key: egui::Key::N,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                },
            ]
        };
        let tabs = app.tabs.len();
        let _ = frame(&ctx, &mut app, ctrl_n());
        assert_eq!(app.tabs.len(), tabs, "Ctrl+N must not open a tab behind settings");
        let _ = frame(&ctx, &mut app, escape());
        assert!(!app.settings_page.open, "Escape with nothing in the way returns to the document");
        assert_eq!(app.tabs.len(), tabs - 1, "Escape closes the settings tab, not the document");
        let _ = frame(&ctx, &mut app, ctrl_n());
        assert_eq!(app.tabs.len(), tabs, "the document gets window chords back");
    });
}
