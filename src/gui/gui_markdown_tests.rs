//! The Markdown configuration's own commands: which document it owns, and the chords it takes.
//!
//! There is one Markdown side. The page is a projection of the buffer, so a formatting command and
//! the page's pixels read the same bytes; these cases pin the commands themselves, and the page's
//! painting is pinned by `gui_markdown_page_tests`.

use crate::*;

/// A real `.md` file opened through the application's own path, so the configuration is resolved
/// from the suffix the way it is for a reader.
pub(crate) fn app_with_markdown(name: &str, text: &str) -> App {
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
    app
}

/// The document's bytes, read from the buffer that the page draws.
pub(crate) fn whole(app: &App) -> String {
    let doc = app.state[0].edit.editor.as_ref().expect("a buffer");
    doc.slice(0, doc.len())
}

pub(crate) fn frame(
    ctx: &egui::Context, app: &mut App, events: Vec<egui::Event>,
) -> egui::FullOutput {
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
pub(crate) fn window_texts(ctx: &egui::Context, app: &mut App) -> Vec<String> {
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

/// The formatting bar belongs to the Markdown configuration, so a document that resolves to some
/// other configuration must not offer Markdown commands.
#[test]
fn a_text_file_offers_no_formatting_bar() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("sides-bar.txt", "# Title\n\ntext\n");
    assert!(!app.is_markdown_config(), "a text file is not Markdown");
    let texts = window_texts(&ctx, &mut app);
    assert!(!texts.iter().any(|t| t == "H1"), "no heading picker on text: {texts:?}");
    assert!(!texts.iter().any(|t| t == "B"), "no bold button on text: {texts:?}");
}

/// …and the other way round: the Markdown configuration carries the bar.
#[test]
fn the_markdown_configuration_carries_the_formatting_bar() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("sides-bar2.md", "# Title\n\ntext\n");
    // The configuration is set on the tab rather than through `Op::Config`, which would also
    // write it into the reader's settings file while the other tests are reading theirs.
    let markdown = crate::CONFIGURES
        .iter()
        .position(|configure| configure.name() == "Markdown")
        .expect("a markdown configuration");
    // The first frames may reload the fixture from disk (a file written a moment ago looks newer
    // than the session), and that rebuild drops a pick made before it.
    let _ = window_texts(&ctx, &mut app);
    app.state[app.active].file.edit_config = Some(markdown);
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
    // Opening a file fills the tab over the following frames, so wait for the buffer to exist
    // before touching it.
    for _ in 0..60 {
        if app.state[0].edit.editor.is_some() {
            break;
        }
        frame(&ctx, &mut app, Vec::new());
    }
    // Select `two`: the chords rewrite the bytes the page is drawn from.
    {
        let doc = app.state[0].edit.editor.as_mut().expect("a buffer");
        doc.move_caret(4, false);
        doc.move_caret(7, true);
    }
    frame(&ctx, &mut app, chord(egui::Key::B));
    let text = whole(&app);
    assert_eq!(text, "one **two** three\n");

    frame(&ctx, &mut app, chord(egui::Key::Z));
    let text = whole(&app);
    assert_eq!(text, "one two three\n", "one command, one undo step");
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
        let doc = app.state[0].edit.editor.as_mut().expect("a buffer");
        doc.move_caret(4, false);
        doc.move_caret(8, true);
    }
    frame(&ctx, &mut app, chord(egui::Key::K));
    let ask = crate::configure::markdown::side::ask(&ctx).expect("the dialog is up");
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
    // The configuration's layers are drawn inside `frame_body`, before the body: that is the order
    // the window uses, so a test that wants the dialog has to run the same path.
    crate::test_frame::run(ctx, input, |ui| {
        app.frame_body(ui);
    })
}

/// The mode's keys are for plain text editing: on a rendered surface a letter types itself, while
/// the same key still runs the mode's command under 默认.
#[test]
fn helix_keys_stay_off_under_the_markdown_configuration() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("sides-h.md", "one two\n");
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    // The keyboard path only: `handle_keys` is the window's own table and would answer first.
    fn keys(ctx: &egui::Context, app: &mut App, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            events,
            ..Default::default()
        };
        crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
    }

    // A `.md` resolves to Markdown, whose body edits the way every editor does: the mode stays out
    // of the way, so a letter types itself. (The keystroke itself is proven on the release build: a
    // `.md` under Markdown inserts the letter while under 默认 `l` `x` deletes one — a fixture that
    // opens a real file reloads its text on the first frames, which makes the buffer assertion
    // unreliable here.)
    for _ in 0..3 {
        keys(&ctx, &mut app, Vec::new());
    }
    assert!(!crate::app::helix_run::enabled(&ctx), "the mode is off on a rendered surface");
    keys(&ctx, &mut app, vec![egui::Event::Text("x".to_owned())]);
    assert_eq!(whole(&app), "xone two\n", "the letter went into the buffer, not the translator");

    // Under 默认 the mode owns the keyboard again.
    app.run(crate::app::control::op::Op::Config("默认".to_owned()));
    for _ in 0..3 {
        keys(&ctx, &mut app, Vec::new());
    }
    assert!(crate::app::helix_run::enabled(&ctx), "the mode is on for plain text");
}

/// The mode the strip names is the one the body is in, not the one the setting remembers: a page
/// edits the way every editor does, so a Helix setting must leave no `NOR`, no pending key and no
/// selection count on the bar while a Markdown page is on screen.
#[test]
fn a_markdown_page_names_no_mode_on_the_strip() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("sides-mode.md", "# Title\n\ntext\n");
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    let markdown = crate::CONFIGURES
        .iter()
        .position(|configure| configure.name() == "Markdown")
        .expect("a markdown configuration");
    let _ = window_texts(&ctx, &mut app);
    app.state[app.active].file.edit_config = Some(markdown);
    let texts = window_texts(&ctx, &mut app);
    assert!(!texts.iter().any(|t| t == "NOR"), "the page is not in the mode: {texts:?}");
    assert!(
        !texts.iter().any(|t| t == "1 sel" || t.ends_with(" sels")),
        "the page does not count selections: {texts:?}"
    );
}

/// The dialog's answer reaches the document, and the dialog keeps its keys to itself.
#[test]
fn the_dialogs_answer_is_written_into_the_document() {
    let mut app = app_with_markdown("sides-h.md", "see more\n");
    let ctx = egui::Context::default();
    // One real window frame first: the buffer is filled while the body draws, and an answer that
    // arrives before the tab has one has nowhere to be written.
    let settle = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        ..Default::default()
    };
    crate::test_frame::run(&ctx, settle, |ui| app.frame_body(ui));
    crate::configure::markdown::side::set_ask(
        &ctx,
        Some(crate::configure::markdown::side::LinkAsk {
            text: "more".to_owned(),
            url: "https://e.com".to_owned(),
        }),
    );
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events: vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..Default::default()
    };
    crate::test_frame::run(&ctx, input, |ui| app.frame_body(ui));
    assert!(crate::configure::markdown::side::ask(&ctx).is_none(), "插入关掉对话框");
    assert_eq!(whole(&app), "[more](https://e.com)see more\n", "链接写在光标处");
}
