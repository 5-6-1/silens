//! Any file opens: what a binary file does with each kind of configuration.
//!
//! The refusal this replaces said "看起来是二进制文件（不是文本），不打开。" — which is wrong for a
//! PNG (the image configuration renders it) and unhelpful for a ZIP (the reader asked to look at
//! it). The tests below pin both halves: the notice where text would be, and the renderer where
//! one exists.

use egui::{Event, Pos2, Rect, vec2};

/// A fixture directory that cannot collide with another test's.
fn fixture_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    dir
}

/// One frame of the real `viewer_body`, in a panel of known size.
fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
}

#[test]
fn a_binary_file_opens_and_says_what_it_is() {
    let path = fixture_dir("just-open-binary").join("payload.bin");
    // A ZIP's local header: high bytes and NULs, which is what "not text" means.
    std::fs::write(&path, [b'P', b'K', 3, 4, 0, 0, 0, 0, 0x8f, 0xff, 0x00, 0x00])
        .expect("the fixture");

    let mut app = crate::App::new();
    app.open(path);

    assert_eq!(app.tabs.len(), 1, "any file opens, binary or not");
    assert_eq!(app.state[0].file.binary, Some(true), "the head says the bytes are not text");
    assert_eq!(app.mode, crate::Mode::View, "there is nothing here to edit");
    // One frame: the notice stands where the body would be, so no model is built from the bytes.
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![Event::Text("x".to_owned())]);
    assert!(app.state[0].edit.editor.is_none(), "no page of replacement characters");
    assert!(
        app.facts_text().contains("二进制"),
        "the status bar names what it is: {}",
        app.facts_text()
    );
    assert!(
        app.read_lines(None, None).starts_with("error:"),
        "a caller is told there is no text, not handed an empty file"
    );
}

#[test]
fn a_png_opens_under_the_image_configuration() {
    let path = fixture_dir("just-open-image").join("dot.png");
    // A signature and an IHDR full of zeros: the suffix picks the configuration, and no test ever
    // decodes the pixels.
    let mut bytes = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    bytes.resize(256, 0);
    std::fs::write(&path, bytes).expect("the fixture");

    let mut app = crate::App::new();
    app.open(path);

    assert_eq!(app.tabs.len(), 1, "an image is a file to open, not a file to refuse");
    assert_eq!(app.state[0].file.binary, Some(true), "its bytes are still not text");
    let config = app.resolved_config();
    assert!(
        crate::CONFIGURES[config].renders_binary(),
        "the image configuration takes the bytes as they are"
    );
    assert!(
        !crate::CONFIGURES[config].loads_text(),
        "and it never decodes them into a rope of text"
    );
}
