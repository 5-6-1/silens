//! What the link dialog does with the keyboard and with its answer.

use super::gui_markdown_tests::{app_with_markdown, whole};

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
    app.markdown_mut().expect("a Markdown session").set_link_ask(
        &ctx,
        Some(crate::configure::markdown::side::LinkAsk {
            text: "more".to_owned(),
            url: "https://e.com".to_owned(),
            opened: 0.0,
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
    assert!(
        app.markdown().and_then(crate::configure::markdown::side::ask).is_none(),
        "插入关掉对话框"
    );
    assert_eq!(whole(&app), "[more](https://e.com)see more\n", "链接写在光标处");
}
/// The dialog takes the keyboard, so the reader's first keystroke goes into the address and not into
/// the page it floats over.
#[test]
fn the_link_dialog_takes_the_keyboard() {
    let mut app = app_with_markdown("sides-k.md", "see more\n");
    let ctx = egui::Context::default();
    let settle = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        focused: true,
        ..Default::default()
    };
    crate::test_frame::run(&ctx, settle, |ui| app.frame_body(ui));
    app.markdown_mut().expect("a Markdown session").set_link_ask(
        &ctx,
        Some(crate::configure::markdown::side::LinkAsk {
            text: "more".to_owned(),
            url: String::new(),
            opened: 0.0,
        }),
    );
    let show = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        focused: true,
        ..Default::default()
    };
    crate::test_frame::run(&ctx, show, |ui| app.frame_body(ui));
    let typed = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        focused: true,
        events: vec![egui::Event::Text("https://e.com".to_owned())],
        ..Default::default()
    };
    crate::test_frame::run(&ctx, typed, |ui| app.frame_body(ui));
    let ask = app.markdown().and_then(crate::configure::markdown::side::ask).expect("对话框还开着");
    assert_eq!(ask.url, "https://e.com", "字符进了地址栏");
    assert_eq!(whole(&app), "see more\n", "正文没有被打字改动");
    let enter = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        focused: true,
        events: vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..Default::default()
    };
    crate::test_frame::run(&ctx, enter, |ui| app.frame_body(ui));
    assert!(
        app.markdown().and_then(crate::configure::markdown::side::ask).is_none(),
        "插入关掉对话框"
    );
    assert_eq!(whole(&app), "[more](https://e.com)see more\n", "链接写在光标处");
}
/// The layer goes first and the body second: with the dialog closed the very same keystroke reaches
/// the page, so the interception above is the layer's doing and not the body being deaf.
#[test]
fn the_body_takes_the_keys_only_when_no_layer_is_up() {
    let mut app = app_with_markdown("sides-o.md", "see more\n");
    let ctx = egui::Context::default();
    let settle = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        focused: true,
        ..Default::default()
    };
    crate::test_frame::run(&ctx, settle, |ui| app.frame_body(ui));
    let typed = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        focused: true,
        events: vec![egui::Event::Text("Z".to_owned())],
        ..Default::default()
    };
    crate::test_frame::run(&ctx, typed, |ui| app.frame_body(ui));
    assert_ne!(whole(&app), "see more\n", "没有浮层时，字符进正文");
}

/// The dialog belongs to the tab whose shortcut opened it: dropping that session drops the card,
/// and a fresh session for the same file starts without one.
#[test]
fn the_link_dialog_is_dropped_with_its_session() {
    let mut app = app_with_markdown("sides-s.md", "see more\n");
    let ctx = egui::Context::default();
    let settle = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        ..Default::default()
    };
    crate::test_frame::run(&ctx, settle, |ui| app.frame_body(ui));
    app.ensure_instance();
    app.markdown_mut().expect("a Markdown session").set_link_ask(
        &ctx,
        Some(crate::configure::markdown::side::LinkAsk {
            text: "more".to_owned(),
            url: String::new(),
            opened: 0.0,
        }),
    );
    assert!(app.markdown().and_then(crate::configure::markdown::side::ask).is_some());
    app.release_instance(0);
    app.ensure_instance();
    assert!(
        app.markdown().and_then(crate::configure::markdown::side::ask).is_none(),
        "释放实例连对话框一起丢掉"
    );
}
