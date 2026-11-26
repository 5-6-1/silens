//! The rendered page and the buffer: one document, so what the buffer says is what is drawn.

use super::gui_markdown_tests::{app_with_markdown, painted_texts, window_texts};

/// The page draws the buffer, not the bytes on disk: the file still says `old`, the buffer now says
/// `live`, and the page must show what the reader is looking at.
#[test]
fn the_page_draws_the_buffer_and_not_the_file() {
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
    assert!(texts.iter().any(|text| text == "live"), "the page shows the buffer: {texts:?}");
    assert!(!texts.iter().any(|text| text == "old"), "not the file on disk: {texts:?}");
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
    app.edit_span(span.clone(), "BETA");
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha BETA\n\ngamma\n");
    assert!(app.state[0].edit.dirty, "an edit makes the tab dirty");
}

/// A block session is one undo step, so `Ctrl+Z` takes back the block and not half of it.
#[test]
fn a_block_edit_undoes_in_one_step() {
    let mut app = app_with_markdown("block-undo.md", "alpha beta\n\ngamma\n");
    app.edit_span(6..10, "BETA");
    let doc = app.state[0].edit.editor.as_mut().expect("a buffer");
    doc.undo();
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha beta\n\ngamma\n");
}

/// Clicking in and out of a block without typing must not dirty the tab or spend an undo step.
#[test]
fn an_unchanged_block_costs_nothing() {
    let mut app = app_with_markdown("block-same.md", "alpha beta\n");
    app.edit_span(0..10, "alpha beta");
    assert!(!app.state[0].edit.dirty, "no change, no modification");
}

/// A range the document does not have is refused instead of clamped: a page must not guess.
#[test]
fn a_span_past_the_end_is_refused() {
    let mut app = app_with_markdown("block-past.md", "alpha\n");
    app.edit_span(0..99, "nope");
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha\n");
}

/// One frame with the given pointer events, returning every string the window painted.
fn paint(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> Vec<String> {
    let mut texts = Vec::new();
    // Events go into the first frame only: replaying a click closes the editor it just opened.
    let mut pending = Some(events);
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            events: pending.take().unwrap_or_default(),
            ..Default::default()
        };
        let output = crate::test_frame::run(ctx, input, |ui| app.frame_body(ui));
        texts.extend(painted_texts(&output));
    }
    texts
}

fn click_at(ctx: &egui::Context, app: &mut crate::App, point: egui::Pos2) -> Vec<String> {
    let press = egui::Event::PointerButton {
        pos: point,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::default(),
    };
    let release = egui::Event::PointerButton {
        pos: point,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::default(),
    };
    let events = vec![egui::Event::PointerMoved(point), press, release];
    paint(ctx, app, events)
}

/// A click inside a block opens that block's own source over it, where it was drawn.
#[test]
fn a_click_on_a_block_opens_its_source() {
    let mut app = app_with_markdown("click-block.md", "# 标题\n\nplain words\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    let texts = super::gui_markdown_tests::window_texts(&ctx, &mut app);
    assert!(!texts.iter().any(|text| text.contains('#')), "starts as the page: {texts:?}");
    let blocks = crate::configure::markdown::session::last_blocks();
    assert!(!blocks.is_empty(), "the page recorded where its blocks are: {texts:?}");
    // The right end of the block: the click should land past the last character, so the typed
    // `!` goes to the end of the heading.
    let point = egui::pos2(blocks[0].rect.right() - 2.0, blocks[0].rect.center().y);
    let texts = click_at(&ctx, &mut app, point);
    assert!(
        texts.iter().any(|text| text.contains("# 标题")),
        "the block opens as the source it was typed as: {texts:?}"
    );
}

/// Typing into an open block and clicking away writes the block back to the document.
#[test]
fn typing_in_a_block_changes_the_document() {
    let mut app = app_with_markdown("block-type.md", "# Title\n\nbody\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    super::gui_markdown_tests::window_texts(&ctx, &mut app);
    let blocks = crate::configure::markdown::session::last_blocks();
    assert!(!blocks.is_empty(), "the page recorded where its blocks are");
    let point = blocks[0].rect.center();
    click_at(&ctx, &mut app, point);
    // The field has the focus, so the next frame's text event lands in it.
    paint(&ctx, &mut app, vec![egui::Event::Text("!".to_owned())]);
    // A click outside the editor finishes the session.
    let away = blocks.last().expect("a block").rect.left_bottom() + egui::vec2(4.0, 60.0);
    click_at(&ctx, &mut app, away);
    assert_eq!(super::gui_markdown_tests::whole(&app), "# Title!\n\nbody\n");
}

/// A block opens with the caret where the reader pointed, so typing goes there and not to an end.
#[test]
fn typing_lands_where_the_reader_clicked() {
    let mut app = app_with_markdown("block-caret.md", "body\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    super::gui_markdown_tests::window_texts(&ctx, &mut app);
    let blocks = crate::configure::markdown::session::last_blocks();
    assert!(!blocks.is_empty(), "the page recorded where its blocks are");
    // The left end of the line: a caret that goes to the block's end would read `bodyX`, and the
    // block rectangle spans the whole column, so the point has to sit on its first glyph.
    let point = blocks[0].rect.left_top() + egui::vec2(1.0, blocks[0].rect.height() / 2.0);
    click_at(&ctx, &mut app, point);
    paint(&ctx, &mut app, vec![egui::Event::Text("X".to_owned())]);
    let away = blocks[0].rect.left_bottom() + egui::vec2(4.0, 80.0);
    click_at(&ctx, &mut app, away);
    assert_eq!(super::gui_markdown_tests::whole(&app), "Xbody\n");
}

/// A fenced code block opens as the source it was written as, in the monospace face it kept.
#[test]
fn a_code_block_opens_as_its_source() {
    let mut app = app_with_markdown("block-code.md", "```rust\nlet n = 1;\n```\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    super::gui_markdown_tests::window_texts(&ctx, &mut app);
    let blocks = crate::configure::markdown::session::last_blocks();
    assert_eq!(blocks.len(), 1, "the fence is one block");
    assert!(blocks[0].code, "the block knows it is code");
    let point = blocks[0].rect.left_top() + egui::vec2(6.0, blocks[0].rect.height() / 2.0);
    let texts = click_at(&ctx, &mut app, point);
    assert!(
        texts.iter().any(|text| text.contains("let n = 1;")),
        "the code opens as its own text: {texts:?}"
    );
}

/// A click on a task box flips it in the document instead of opening the item for editing.
#[test]
fn a_click_on_a_task_box_flips_it() {
    let mut app = app_with_markdown("block-task.md", "- [ ] buy milk\n- plain\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    super::gui_markdown_tests::window_texts(&ctx, &mut app);
    let blocks = crate::configure::markdown::session::last_blocks();
    let task =
        blocks.iter().find(|block| block.task.is_some()).expect("the page recorded the task item");
    assert_eq!(task.task, Some(false), "the box starts empty");
    let point = task.rect.left_top() + egui::vec2(4.0, task.rect.height() / 2.0);
    click_at(&ctx, &mut app, point);
    assert_eq!(super::gui_markdown_tests::whole(&app), "- [x] buy milk\n- plain\n");
    assert!(app.state[0].edit.dirty, "ticking a box is a change");
}
