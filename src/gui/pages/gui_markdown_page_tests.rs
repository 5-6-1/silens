//! The rendered page and the buffer: one document, projected when the reader asks for it.

use super::gui_markdown_tests::{app_with_markdown, window_texts};
use crate::configure;

/// The page keeps drawing the text it last laid out: a buffer that changed underneath it is shown
/// when the reader asks for a fresh projection, not before. Typing is what makes the difference —
/// re-laying out on every keystroke reflows the page under the caret.
#[test]
fn the_page_shows_what_it_last_projected() {
    let mut app = app_with_markdown("sides-live.md", "old\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    // The app notices the fixture is newer than the session and reloads it; let that settle first,
    // or the reload would replace the buffer this case is about.
    window_texts(&ctx, &mut app);
    window_texts(&ctx, &mut app);
    // The buffer's own text, written the way an edit would leave it; the `Document` still holds
    // what the fixture wrote to disk.
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("live\n".to_owned()));
    let texts = window_texts(&ctx, &mut app);
    assert!(texts.iter().any(|text| text == "old"), "the picture is still the old one: {texts:?}");
    assert!(!texts.iter().any(|text| text == "live"), "not until it is asked: {texts:?}");
    app.run_command(crate::configure::Command::Refresh);
    let texts = window_texts(&ctx, &mut app);
    assert!(texts.iter().any(|text| text == "live"), "a refresh lays it out again: {texts:?}");
    assert!(!texts.iter().any(|text| text == "old"), "and the old picture is gone: {texts:?}");
}

/// A Markdown file opens as the page, not as the source it was typed in: the same buffer, drawn.
#[test]
fn a_markdown_file_opens_as_the_page() {
    let mut app = app_with_markdown("opens-as-page.md", "# 标题\n\nplain words\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    let texts = window_texts(&ctx, &mut app);
    assert_ne!(app.mode, crate::Mode::Edit, "the page, not the source: {texts:?}");
    assert!(texts.iter().any(|text| text == "标题"), "the heading is drawn: {texts:?}");
    assert!(!texts.iter().any(|text| text.contains('#')), "no source markers: {texts:?}");
}

/// Editing one block replaces that block's bytes and nothing around them.
#[test]
fn a_block_edit_replaces_only_that_block() {
    let mut app = app_with_markdown("block-edit.md", "alpha beta\n\ngamma\n");
    let span = 6..10;
    app.edit_span(span.clone(), "BETA", crate::configure::EditRun::Alone);
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha BETA\n\ngamma\n");
    assert!(app.state[0].edit.dirty, "an edit makes the tab dirty");
}

/// A block session is one undo step, so `Ctrl+Z` takes back the block and not half of it.
#[test]
fn a_block_edit_undoes_in_one_step() {
    let mut app = app_with_markdown("block-undo.md", "alpha beta\n\ngamma\n");
    app.edit_span(6..10, "BETA", crate::configure::EditRun::Alone);
    let doc = app.state[0].edit.editor.as_mut().expect("a buffer");
    doc.undo();
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha beta\n\ngamma\n");
}

/// The page draws the editor's caret, so an edit has to leave that caret at the end of the words it
/// wrote. It used to stay where it was, which drew the visible caret back at the start of the block.
#[test]
fn an_edit_leaves_the_caret_after_what_it_wrote() {
    let mut app = app_with_markdown("block-caret.md", "alpha beta\n");
    app.edit_span(6..10, "BETA", crate::configure::EditRun::Alone);
    let doc = app.state[0].edit.editor.as_ref().expect("a buffer");
    assert_eq!(doc.caret(), 10, "the caret stands after the new word");
}

/// A caret command from the page moves the buffer's caret and nothing else: one caret, two readers.
#[test]
fn a_caret_command_moves_the_buffer_caret() {
    let mut app = app_with_markdown("caret-command.md", "alpha beta\n");
    app.run_command(crate::configure::Command::Caret { at: 3, extend: false });
    let doc = app.state[0].edit.editor.as_ref().expect("a buffer");
    assert_eq!(doc.caret(), 3);
    app.run_command(crate::configure::Command::Select { span: 2..5 });
    let doc = app.state[0].edit.editor.as_ref().expect("a buffer");
    assert_eq!(doc.selection(), Some((2, 5)));
}

/// Clicking in and out of a block without typing must not dirty the tab or spend an undo step.
#[test]
fn an_unchanged_block_costs_nothing() {
    let mut app = app_with_markdown("block-same.md", "alpha beta\n");
    app.edit_span(0..10, "alpha beta", crate::configure::EditRun::Alone);
    assert!(!app.state[0].edit.dirty, "no change, no modification");
}

/// A range the document does not have is refused instead of clamped: a page must not guess.
#[test]
fn a_span_past_the_end_is_refused() {
    let mut app = app_with_markdown("block-past.md", "alpha\n");
    app.edit_span(0..99, "nope", crate::configure::EditRun::Alone);
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha\n");
}

/// The wheel must keep moving the page: one notch used to work, and the ones after it did not.
#[test]
fn the_wheel_keeps_scrolling_the_page() {
    let ctx = egui::Context::default();
    let long: String = (0..40).map(|n| format!("段落 {n} 的一句话。\n\n")).collect();
    let mut app = app_with_markdown("wheel.md", &long);
    // The first frame may reload the fixture from disk, and that reload drops a pick made before it.
    let markdown = crate::CONFIGURES
        .iter()
        .position(|configure| configure.name() == "Markdown")
        .expect("a markdown configuration");
    for _ in 0..4 {
        app.state[app.active].file.edit_config = Some(markdown);
        app.state[app.active].file.mode = crate::Mode::View;
        app.mode = crate::Mode::View;
        window_texts(&ctx, &mut app);
        if configure(app.resolved_config()).name() == "Markdown" {
            break;
        }
    }
    assert!(
        configure(app.resolved_config()).name() == "Markdown",
        "the page, not the source, must be in force"
    );
    let mut last = app.state[0].view.render_offset;
    for notch in 0..3 {
        let moved = wheel(&ctx, &mut app, -120.0);
        assert!(moved > last + 1.0, "notch {notch} must move the page: {last} -> {moved}");
        last = moved;
    }
}

/// One wheel notch over the page, then the frames egui spends smoothing it into the offset.
fn wheel(ctx: &egui::Context, app: &mut crate::App, delta: f32) -> f32 {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0));
    let event = egui::RawInput {
        screen_rect: Some(screen),
        events: vec![
            egui::Event::PointerMoved(egui::pos2(450.0, 300.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, delta),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::default(),
            },
        ],
        ..Default::default()
    };
    crate::test_frame::run(ctx, event, |ui| app.frame_body(ui));
    let mut offset = app.state[0].view.render_offset;
    for _ in 0..8 {
        let idle = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        crate::test_frame::run(ctx, idle, |ui| app.frame_body(ui));
        offset = offset.max(app.state[0].view.render_offset);
    }
    offset
}
