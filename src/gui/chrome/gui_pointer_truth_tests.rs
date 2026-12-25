//! A click moves the block, not just the buffer.
//!
//! The report: "我鼠标点击，视觉光标不动，而实际光标是到我鼠标点击的那里了，因为我接下来按如 j
//! 都是正确的". The plain page drew its block from the helix selection and let the pointer move
//! `doc`'s caret instead, so the two disagreed until the next key. These cases click a row and
//! ask the translator the same question the painter asks.

use egui::{Event, PointerButton, Pos2};

use super::gui_tests::{FUNCTIONS, PAD, app_with, frame};
use super::harness::row_h;

fn helix_app(text: &str) -> crate::App {
    let mut app = app_with(text);
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app.mode = crate::configure::Mode::Edit;
    app
}

/// Where the painter would put the block this frame.
fn drawn_caret(ctx: &egui::Context, app: &crate::App) -> usize {
    let doc = app.state[0].edit.editor.as_ref().expect("model");
    crate::configure::plain::keys::helix_state::caret(ctx, doc)
}

/// The buffer's own caret, which is what the next `j` acts on.
fn buffer_caret(app: &crate::App) -> usize {
    app.state[0].edit.editor.as_ref().expect("model").caret()
}

#[test]
fn a_click_moves_the_block_as_well_as_the_buffer() {
    let ctx = egui::Context::default();
    let mut app = helix_app(FUNCTIONS);
    // A first frame so the page knows its geometry and the translator has its state slot.
    frame(&ctx, &mut app, Vec::new());
    assert_eq!(drawn_caret(&ctx, &app), 0, "the block starts at the top");

    let at = Pos2::new(120.0, PAD + row_h() * 2.0 + row_h() / 2.0);
    let event = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame(&ctx, &mut app, vec![Event::PointerMoved(at), event(true), event(false)]);

    let (line, _) = doc_line_col(&app, buffer_caret(&app));
    assert_eq!(line, 2, "the click placed the buffer's caret on the third row");
    assert_eq!(
        drawn_caret(&ctx, &app),
        buffer_caret(&app),
        "the drawn block stayed behind while the buffer moved (click at {at:?})"
    );
}

#[test]
fn a_click_before_the_translator_is_on_still_moves_the_buffer() {
    // Helix mode off: there is no selection, and the plain move is the answer.
    let ctx = egui::Context::default();
    let mut app = app_with(FUNCTIONS);
    app.mode = crate::configure::Mode::Edit;
    frame(&ctx, &mut app, Vec::new());
    let at = Pos2::new(120.0, PAD + row_h() * 2.0 + row_h() / 2.0);
    let event = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame(&ctx, &mut app, vec![Event::PointerMoved(at), event(true), event(false)]);
    let (line, _) = doc_line_col(&app, buffer_caret(&app));
    assert_eq!(line, 2, "the plain editor's click moved the caret");
}

fn doc_line_col(app: &crate::App, at: usize) -> (usize, usize) {
    app.state[0].edit.editor.as_ref().expect("model").line_col(at)
}
