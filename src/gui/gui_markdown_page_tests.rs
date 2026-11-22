//! The rendered page and the buffer: one document, so what is typed is what is drawn.

use super::gui_markdown_tests::{app_with_markdown, frame_typed, whole, window_texts};

/// The same, with the library renderer: whichever of the two painters draws the page, it must
/// follow the buffer.
#[test]
fn the_library_page_draws_the_buffer_too() {
    let mut app = app_with_markdown("sides-live2.md", "old\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    app.settings.markdown_page = false;
    window_texts(&ctx, &mut app);
    window_texts(&ctx, &mut app);
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("live\n".to_owned()));
    app.set_markdown_side(true);
    let texts = window_texts(&ctx, &mut app);
    assert!(texts.iter().any(|text| text.contains("live")), "the page shows the buffer: {texts:?}");
    assert!(
        !texts.iter().any(|text| text == "old" || text.contains("old")),
        "not the file: {texts:?}"
    );
}

/// A key pressed on the page edits the buffer instead of being dropped, and the window steps to
/// the side that draws the caret.
#[test]
fn a_keystroke_on_the_page_edits_the_buffer() {
    let mut app = app_with_markdown("sides-typed.md", "one two\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    app.settings.markdown_page = false;
    app.set_markdown_side(true);
    assert!(app.markdown_rendered(), "the case starts on the page");
    let texts = window_texts(&ctx, &mut app);
    assert!(texts.iter().any(|text| text == "one two"), "the page is up: {texts:?}");
    // Put the caret after `one` the way a click on the page would, then come back to the page.
    app.markdown_tapped(&ctx, 3);
    app.set_markdown_side(true);
    window_texts(&ctx, &mut app);
    // One character while the page has focus.
    frame_typed(&ctx, &mut app, "!");
    assert!(!app.markdown_rendered(), "typing takes the reader to the source side");
    assert_eq!(whole(&app), "one! two\n");
}

/// The page draws the buffer, not the bytes on disk: the file still says `old`, the source now
/// says `live`, and 已编排 must show what the reader is looking at.
#[test]
fn the_page_draws_the_buffer_and_not_the_file() {
    let mut app = app_with_markdown("sides-live.md", "old\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    app.settings.markdown_page = true;
    // The app notices the fixture is newer than the session and reloads it; let that settle first,
    // or the reload would replace the buffer this case is about.
    window_texts(&ctx, &mut app);
    window_texts(&ctx, &mut app);
    // The buffer's own text, written the way an edit would leave it; the `Document` still holds
    // what the fixture wrote to disk.
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("live\n".to_owned()));
    app.set_markdown_side(true);
    let texts = window_texts(&ctx, &mut app);
    assert!(texts.iter().any(|text| text == "live"), "the page shows the buffer: {texts:?}");
    assert!(!texts.iter().any(|text| text == "old"), "not the file on disk: {texts:?}");
}
