//! Which target holds the keys, in the order the window resolves them.

use super::KeyTarget;
use crate::*;

fn ctrl_key(ctx: &egui::Context, app: &mut App, key: egui::Key) {
    let modifiers = egui::Modifiers::CTRL.plus(egui::Modifiers::COMMAND);
    let input = egui::RawInput {
        events: vec![
            egui::Event::ModifiersChanged(modifiers),
            egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers },
        ],
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| {
        let input = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        app.handle_keys(ui.ctx(), &input);
    });
}

#[test]
fn an_upper_layer_is_chosen_before_the_document() {
    let mut app = App::new();
    assert_eq!(KeyTarget::current(&app), KeyTarget::Document);
    app.settings_page.open = true;
    assert_eq!(KeyTarget::current(&app), KeyTarget::Settings);
    app.quick = Some(QuickOpen::default());
    assert_eq!(KeyTarget::current(&app), KeyTarget::Quick);
    app.renaming = Some((0, "name".to_owned()));
    assert_eq!(KeyTarget::current(&app), KeyTarget::Rename);
    app.pending = Some(Pending::Quit);
    assert_eq!(KeyTarget::current(&app), KeyTarget::Pending);
}

#[test]
fn the_palette_takes_window_chords_too() {
    let ctx = egui::Context::default();
    let mut app = crate::gui::harness::app_with("text");
    app.settings.key_mode = crate::settings::KeyMode::Normal;
    app.mode = crate::configure::Mode::Edit;
    app.quick = Some(QuickOpen::default());
    ctrl_key(&ctx, &mut app, egui::Key::N);
    assert_eq!(app.tabs.len(), 1, "Ctrl+N opened a tab behind the palette");
    app.quick = None;
    ctrl_key(&ctx, &mut app, egui::Key::N);
    assert_eq!(app.tabs.len(), 2, "Ctrl+N did not work after the palette closed");
}

#[test]
fn the_frame_orders_language_and_shell_keys_in_one_place() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let frame = std::fs::read_to_string(root.join("src/app/ui/chrome/frame.rs")).unwrap();
    assert!(frame.contains("self.handle_window_keys(&ctx)"));
    assert!(!frame.contains("crate::app::ui::lsp::handle_keys(self,"));
    assert!(!frame.contains("crate::lsp::ui::"));
    assert!(!frame.contains("self.handle_keys(&ctx)"));
}
