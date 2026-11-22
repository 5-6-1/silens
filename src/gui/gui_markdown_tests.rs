//! A Markdown document's two sides: the status pill's word, and the side the body is drawn from.
//!
//! The point of these cases is that the reader's three views of one fact agree — the pill, the
//! tab's own record, and `mode` — because a document whose words say 已编排 while the body shows
//! source is exactly the kind of "display ≠ model" the session keeps paying for.

use crate::*;

/// A real `.md` file opened through the application's own path, so the configuration is resolved
/// from the suffix the way it is for a reader.
fn app_with_markdown(name: &str, text: &str) -> App {
    let dir = std::env::temp_dir().join("just-open-markdown-sides");
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    let path = dir.join(name);
    std::fs::write(&path, text).expect("the fixture");
    let mut app = crate::App::new();
    // Built by hand rather than through `open`: a case must start from the file it just wrote, and
    // `App::new` brings the reader's own session (and its tabs) with it.
    app.tabs.clear();
    app.state.clear();
    let document = crate::Document::open(path.clone()).expect("a fixture to open");

    app.tabs.push(document);
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(text.to_owned())),
            saved: crate::Snapshot::of(text, false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app.settings.markdown_page = false;
    app
}

#[test]
fn a_markdown_tab_opens_on_its_source_and_says_so() {
    let app = app_with_markdown("sides-a.md", "# Title\n\ntext\n");
    assert!(app.is_markdown());
    // A text file opens to be edited, so the Markdown pair starts on 语法; asking for 已编排 is a
    // deliberate move, exactly like Notepad's `Aa` toggle.
    assert_eq!(app.mode, Mode::Edit);
    assert_eq!(app.markdown_pill(), Some("Aa 语法"));
}

#[test]
fn switching_to_the_rendered_side_moves_the_tab_and_renames_the_pill() {
    let mut app = app_with_markdown("sides-b.md", "# Title\n\ntext\n");
    app.set_markdown_side(true);
    assert!(app.markdown_rendered());
    assert_eq!(app.mode, Mode::View);
    assert_eq!(CONFIGURES[app.resolved_config()].name(), "Markdown");
    assert_eq!(app.markdown_pill(), Some("Aa 已编排格式"));
    // The tab keeps the side, so switching away and back is not a silent revert.
    assert_eq!(app.state[0].file.mode, Mode::View);

    app.set_markdown_side(false);
    assert!(!app.markdown_rendered());
    assert_eq!(app.mode, Mode::Edit, "语法 is the edit side of the same tab");
    assert_eq!(app.markdown_pill(), Some("Aa 语法"));
}

#[test]
fn a_document_that_is_not_markdown_has_no_pill() {
    let mut app = app_with_markdown("sides-c.txt", "plain text\n");
    app.settings.config_for.clear();
    assert!(!app.is_markdown(), "a .txt stays on the plain text configuration");
    assert_eq!(app.markdown_pill(), None);
    // Asking for a side must not invent one: a plain text tab stays where it is.
    let before = app.mode;
    app.set_markdown_side(true);
    assert_eq!(app.mode, before);
}

/// One frame of the real key path: the shortcut table, then the body.
/// One typed character through the window's own frame, so the page's input path really runs.
fn frame_typed(ctx: &egui::Context, app: &mut App, text: &str) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events: vec![egui::Event::Text(text.to_owned())],
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui));
}

fn frame(ctx: &egui::Context, app: &mut App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| {
        app.handle_keys(ui.ctx());
        app.viewer_body(ui, true);
    })
}

/// Every string the window really painted, one entry per galley.
fn painted_texts(output: &egui::FullOutput) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    walk(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &output.shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Two frames of the whole window (menu bar, body, status), because the menu bar lays itself out
/// one frame before it paints.
fn window_texts(ctx: &egui::Context, app: &mut App) -> Vec<String> {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        ..Default::default()
    };
    let first = crate::test_frame::run(ctx, input.clone(), |ui| app.frame_body(ui));
    let mut texts = painted_texts(&first);
    let second = crate::test_frame::run(ctx, input, |ui| app.frame_body(ui));
    texts.extend(painted_texts(&second));
    texts
}

/// The formatting bar belongs to the Markdown configuration, not to the `.md` suffix: under 默认
/// this file is an ordinary text file and must not offer Markdown commands.
#[test]
fn a_markdown_file_under_the_default_config_offers_no_formatting_bar() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("sides-bar.md", "# Title\n\ntext\n");
    assert!(!app.is_markdown_config(), "默认 is the configuration in force");
    let texts = window_texts(&ctx, &mut app);
    assert!(!texts.iter().any(|t| t == "H1"), "no heading picker under 默认: {texts:?}");
    assert!(!texts.iter().any(|t| t == "B"), "no bold button under 默认: {texts:?}");
}

/// …and the other way round: the Markdown configuration carries the bar even while it shows the
/// rendered page, which is the pairing the reader expects.
#[test]
fn the_markdown_configuration_carries_the_formatting_bar() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("sides-bar2.md", "# Title\n\ntext\n");
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    assert!(app.is_markdown_config(), "Markdown is the configuration in force");
    let texts = window_texts(&ctx, &mut app);
    assert!(texts.iter().any(|t| t == "H1"), "the heading picker is painted: {texts:?}");
    assert!(texts.iter().any(|t| t == "B"), "the bold button is painted: {texts:?}");
}

/// A Ctrl chord as the platform delivers it: the modifier event first, then the key.
fn chord(key: egui::Key) -> Vec<egui::Event> {
    let command = egui::Modifiers::CTRL.plus(egui::Modifiers::COMMAND);
    vec![
        egui::Event::ModifiersChanged(command),
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: command,
        },
    ]
}

#[test]
fn ctrl_b_bolds_the_selection_and_one_undo_takes_it_back() {
    let mut app = app_with_markdown("sides-d.md", "one two three\n");
    let ctx = egui::Context::default();
    // The chords belong to the Markdown configuration, so choose it the way a reader does; the
    // suffix alone no longer enables them.
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    // Opening a file fills the tab over the following frames, so wait for the source side to
    // exist before touching it.
    for _ in 0..60 {
        if app.state[0].edit.editor.is_some() {
            break;
        }
        frame(&ctx, &mut app, Vec::new());
    }
    // Select `two` in the source: the formatting chords work on the text, not the page.
    {
        let doc = app.state[0].edit.editor.as_mut().expect("a source side");
        doc.move_caret(4, false);
        doc.move_caret(7, true);
    }
    frame(&ctx, &mut app, chord(egui::Key::B));
    let text = whole(&app);
    assert_eq!(text, "one **two** three\n");
    // The page keeps the reader where it is, and the keyboard stays quiet on it, so the step is
    // taken back from the side that owns undo.
    app.set_markdown_side(false);

    frame(&ctx, &mut app, chord(egui::Key::Z));
    let text = whole(&app);
    assert_eq!(text, "one two three\n", "one command, one undo step");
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

/// The active tab's text, read the way the editor holds it.
fn whole(app: &App) -> String {
    let doc = app.state[0].edit.editor.as_ref().expect("a source side");
    doc.slice(0, doc.len())
}

/// 语法 and 已编排 are two sides of one configuration, so the source under Markdown is a real
/// editable buffer with the same name as the page — not another configuration's text view.
#[test]
fn the_markdown_source_side_edits_under_the_same_name() {
    let mut app = app_with_markdown("sides-src.md", "one two\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    assert!(app.markdown_rendered(), "picking Markdown shows its page");
    app.set_markdown_side(false);
    assert_eq!(app.mode, Mode::Edit);
    assert_eq!(CONFIGURES[app.resolved_config()].name(), "Markdown");
    // The source buffer is filled by the first frame that draws the side, so ask the model only
    // after one.
    frame(&ctx, &mut app, Vec::new());
    assert!(app.editable(), "the source of the page is editable");
    assert!(
        app.draws_text_in_place(),
        "and it is drawn by the text viewer; data={:?} mode={:?} aspect={:?}",
        std::mem::discriminant(app.tabs[0].data()),
        app.mode,
        app.active_aspect()
    );
    assert!(app.can_format(), "so a formatting command has bytes to rewrite");
    // A keystroke reaches the buffer through the ordinary key path.
    {
        let doc = app.state[0].edit.editor.as_mut().expect("a source side");
        // Before the final break, so the character lands inside the last line.
        let end = doc.len().saturating_sub(1);
        doc.move_caret(end, false);
    }
    frame(&ctx, &mut app, vec![egui::Event::Text("!".to_owned())]);
    assert_eq!(whole(&app), "one two!\n", "typing went into the source");
}

#[test]
fn ctrl_k_asks_for_the_address_instead_of_writing_an_empty_link() {
    let mut app = app_with_markdown("sides-e.md", "see more\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    for _ in 0..60 {
        if app.state[0].edit.editor.is_some() {
            break;
        }
        frame(&ctx, &mut app, Vec::new());
    }
    {
        let doc = app.state[0].edit.editor.as_mut().expect("a source side");
        doc.move_caret(4, false);
        doc.move_caret(8, true);
    }
    frame(&ctx, &mut app, chord(egui::Key::K));
    let ask = app.linking.clone().expect("the dialog is up");
    assert_eq!(ask.text, "more", "the selection becomes the link's words");
    assert!(ask.url.is_empty());
    // The dialog is on screen, not just in the state. It lives in the overlay pass, and an
    // `egui::Area` lands in the shapes one frame after it is laid out, so the frame that shows its
    // title is the second one that draws the overlays.
    frame_with_overlays(&ctx, &mut app);
    let out = frame_with_overlays(&ctx, &mut app);
    let painted = out.shapes.iter().any(
        |shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == "链接"),
    );
    assert!(painted, "the link dialog has to be drawn");
}

/// One frame of the real window: the body, then the modal pass the dialog is drawn in.
fn frame_with_overlays(ctx: &egui::Context, app: &mut App) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| {
        app.viewer_body(ui, true);
        app.overlays(ui.ctx());
    })
}

#[test]
fn a_tap_on_the_page_puts_the_caret_where_the_byte_is() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("sides-t.md", "# Title\n\nsome **bold** text\n");
    app.settings.markdown_page = true;
    app.set_markdown_side(true);
    assert!(app.markdown_rendered(), "the page is the side being drawn");
    // What the page reports when a block is clicked: a source byte. The page's own hit test is
    // covered by `configure::markdown_page`'s tests, which build the galley it builds.
    app.markdown_tapped(&ctx, 9);
    assert!(!app.markdown_rendered(), "a tap shows the source it landed in");
    assert_eq!(app.markdown_pill(), Some("Aa 语法"));
    let caret = app.state[0].edit.editor.as_ref().map(|doc| doc.caret());
    assert_eq!(caret, Some(9), "the caret lands on the byte the page named");
}
