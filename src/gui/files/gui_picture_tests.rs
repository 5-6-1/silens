//! The picture dialog: its answers write through the host, and its state belongs to one session.

use super::gui_markdown_tests::{app_with_markdown, whole};
use crate::configure::markdown::picture::PictureAsk;
use crate::*;

fn frame(ctx: &egui::Context, app: &mut App, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui));
}

fn key(key: egui::Key) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn settled(name: &str, text: &str) -> (App, egui::Context) {
    let mut app = app_with_markdown(name, text);
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, Vec::new());
    app.ensure_instance();
    (app, ctx)
}

fn frame_at(
    ctx: &egui::Context, app: &mut App, time: f64, events: Vec<egui::Event>,
) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        time: Some(time),
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn button_at(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// A real double click on the painted picture opens its dialog with the picture's own source.
#[test]
fn double_clicking_a_painted_picture_opens_the_picture_dialog() {
    let dir = std::env::temp_dir().join("silens-markdown-sides");
    std::fs::create_dir_all(&dir).expect("the fixture directory");
    std::fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/picture.png"),
        dir.join("sample.png"),
    )
    .expect("the picture fixture");
    let mut app = app_with_markdown(
        "picture-double-click.md",
        "# Image\n\n![Sample](sample.png)\n\nafter paragraph\n",
    );
    let ctx = egui::Context::default();
    let markdown = crate::CONFIGURES
        .iter()
        .position(|configure| configure.name() == "Markdown")
        .expect("a markdown configuration");
    app.state[0].file.view_config = Some(markdown);
    app.state[0].file.edit_config = Some(markdown);
    app.state[0].file.mode = crate::Mode::View;
    app.mode = crate::Mode::View;
    app.release_instance(0);
    app.ensure_instance();
    for step in 0..8 {
        let _ = frame_at(&ctx, &mut app, f64::from(step) * 0.02, Vec::new());
    }
    let at =
        app.markdown().expect("a Markdown session").picture_center().expect("a painted picture");
    let _ = frame_at(&ctx, &mut app, 0.18, vec![egui::Event::PointerMoved(at)]);
    let _ = frame_at(&ctx, &mut app, 0.20, vec![button_at(at, true)]);
    let _ = frame_at(&ctx, &mut app, 0.22, vec![button_at(at, false)]);
    let _ = frame_at(&ctx, &mut app, 0.30, vec![button_at(at, true)]);
    let _ = frame_at(&ctx, &mut app, 0.32, vec![button_at(at, false)]);
    let _ = frame_at(&ctx, &mut app, 0.36, Vec::new());
    let markdown = app.markdown().expect("still a Markdown session");
    let dialog = markdown.picture_dialog().expect("the double click opens the picture dialog");
    assert_eq!(dialog.alt, "Sample");
    assert_eq!(dialog.url, "sample.png");
    assert_eq!(dialog.span, 9..30);
    assert!(!app.state[0].edit.dirty, "opening the dialog does not edit the document");
}

#[test]
fn the_picture_dialog_answer_replaces_the_span_and_closes() {
    let (mut app, ctx) = settled("sides-p.md", "see more\n");
    app.markdown_mut().expect("a Markdown session").open_picture(PictureAsk {
        alt: "a picture".to_owned(),
        url: "https://e.com/a.png".to_owned(),
        span: 0..3,
        opened: 0.0,
    });
    frame(&ctx, &mut app, key(egui::Key::Enter));
    assert!(app.markdown().expect("still open").picture_dialog().is_none(), "替换关掉对话框");
    assert_eq!(whole(&app), "![a picture](https://e.com/a.png) more\n", "图片替换了那个 span");
}

#[test]
fn escape_closes_the_picture_dialog_without_editing() {
    let (mut app, ctx) = settled("sides-q.md", "see more\n");
    app.markdown_mut().expect("a Markdown session").open_picture(PictureAsk {
        alt: "a picture".to_owned(),
        url: "https://e.com/a.png".to_owned(),
        span: 0..3,
        opened: 0.0,
    });
    frame(&ctx, &mut app, key(egui::Key::Escape));
    assert!(app.markdown().expect("still open").picture_dialog().is_none(), "Esc 关掉对话框");
    assert_eq!(whole(&app), "see more\n", "取消不改正文");
}

#[test]
fn the_picture_dialog_is_dropped_with_its_session() {
    let (mut app, _ctx) = settled("sides-r.md", "see more\n");
    app.markdown_mut().expect("a Markdown session").open_picture(PictureAsk {
        alt: "a picture".to_owned(),
        url: "https://e.com/a.png".to_owned(),
        span: 0..3,
        opened: 0.0,
    });
    app.release_instance(0);
    app.ensure_instance();
    assert!(
        app.markdown().expect("a fresh session").picture_dialog().is_none(),
        "释放实例连对话框一起丢掉"
    );
}
