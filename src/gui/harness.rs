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
        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        app.handle_keys(ui.ctx(), &facts);
        app.viewer_body(ui, true);
    });
}

/// The height one row is drawn at, measured from the font the app draws with.
///
/// The same measurement `viewer::view` makes, so a click's y lands on the row the app put
/// there. A constant `13.0 * 1.5` in each test would pin every pointer test to an estimate the
/// app no longer uses, and the two would then disagree by a fifth of a row.
pub(crate) fn row_h() -> f32 {
    use std::cell::OnceCell;
    thread_local! {
        static MEASURED: OnceCell<f32> = const { OnceCell::new() };
    }
    MEASURED.with(|slot| {
        *slot.get_or_init(|| {
            let ctx = egui::Context::default();
            let mut measured = 0.0;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                measured = crate::app::view::viewer_metrics::row_metrics_at(
                    ui.ctx(),
                    &egui::FontId::monospace(13.0),
                )
                .height;
            });
            // The frame handed out textures nobody will upload here.
            out.textures_delta.clear();
            assert!(measured > 0.0, "the test font must have a height");
            measured
        })
    })
}
