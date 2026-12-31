//! What the window must survive before any file is open.

/// Every command that needs no file dialog on an empty window: none may index the missing tab.
#[test]
fn an_empty_window_survives_the_commands_that_need_no_dialog() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.settings.wrap = true;
    for action in [
        crate::Action::Save,
        crate::Action::SaveAs,
        crate::Action::CloseTab,
        crate::Action::Undo,
        crate::Action::Redo,
        crate::Action::FoldBlock,
        crate::Action::UnfoldAll,
        crate::Action::Wrap,
        crate::Action::Find,
        crate::Action::Goto,
        crate::Action::Rename,
    ] {
        app.apply(action, &ctx);
    }
    app.show_font_sheet = true;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))),
        ..Default::default()
    };
    let mut action = None;
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        app.view_menu(ui, &mut action);
        app.config_menu(ui);
        app.font_sheet(ui);
        app.overlays(ui.ctx());
    });
}

/// The window chords on a document-less window: every one must be a quiet no-op or a window
/// setting, never an index into the tab table.
#[test]
fn an_empty_window_survives_its_window_chords() {
    use egui::{Event, Key, Modifiers};

    let mut app = crate::App::new();
    app.settings.wrap = true;
    let chords = [
        (Key::Z, Modifiers::COMMAND),
        (Key::Z, Modifiers::COMMAND | Modifiers::SHIFT),
        (Key::Y, Modifiers::COMMAND),
        (Key::E, Modifiers::COMMAND),
        (Key::Plus, Modifiers::COMMAND),
        (Key::Minus, Modifiers::COMMAND),
        (Key::Num0, Modifiers::COMMAND),
        (Key::W, Modifiers::COMMAND),
        (Key::Tab, Modifiers::COMMAND),
        (Key::Tab, Modifiers::COMMAND | Modifiers::SHIFT),
        (Key::S, Modifiers::COMMAND),
        (Key::R, Modifiers::COMMAND),
        (Key::F, Modifiers::COMMAND),
        (Key::H, Modifiers::COMMAND),
        (Key::G, Modifiers::COMMAND),
        (Key::F4, Modifiers::NONE),
        (Key::F1, Modifiers::NONE),
    ];
    for (key, modifiers) in chords {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        let _ = crate::test_frame::run(&ctx, input, |ui| {
            let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
            app.handle_keys(ui.ctx(), &facts);
        });
    }
}
