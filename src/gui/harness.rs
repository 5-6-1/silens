//! The one App and the one frame the frame-level tests are built on.
//!
//! Fifteen test modules used to spell out this app and twenty spelled out this frame, each copy a
//! little different: one set `active`, one left it out (it is already 0), most asked for Helix and
//! two did not. None of those differences were meant, and a copy that drifts from the others is a
//! test that quietly stops testing the same program. What differs here differs in the name of the
//! function, and a module that needs something else passes another argument instead of pasting.

/// An App with one untitled tab holding `text`, active, and reading keys the Helix way.
pub(crate) fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app
}

/// One frame of the window body, with `events` as the input.
pub(crate) fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
}

/// One frame that lets the app read the keys before it draws, for a test about a key press.
pub(crate) fn frame_after_keys(
    ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>,
) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| {
        app.handle_keys(ui.ctx());
        app.viewer_body(ui, true);
    });
}
