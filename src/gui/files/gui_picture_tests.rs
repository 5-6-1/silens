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
