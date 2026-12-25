//! Keyboard focus against the whole window: chrome widgets must not steal the editor's keys.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, vec2};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui));
}

fn key(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

fn button(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn click(ctx: &egui::Context, app: &mut crate::App, at: Pos2) {
    frame(ctx, app, vec![Event::PointerMoved(at), button(at, true), button(at, false)]);
}

fn text(app: &crate::App) -> String {
    app.state[0].edit.editor.as_ref().expect("a buffer").text().into_owned()
}

/// Arrows and Escape are the text's keys. They used to walk the focus from the surface to a
/// toolbar widget, after which every keystroke went missing until the reader clicked again.
#[test]
fn arrows_and_escape_do_not_walk_out_of_the_document() {
    let ctx = egui::Context::default();
    let mut app = super::gui_tests::app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    click(&ctx, &mut app, Pos2::new(40.0, 100.0));
    let owner = ctx.memory(|memory| memory.focused());
    assert!(owner.is_some(), "the click gives the text the keyboard");
    for event in [
        key(Key::ArrowDown),
        Event::Text("x".to_owned()),
        key(Key::ArrowRight),
        Event::Text("x".to_owned()),
        key(Key::Escape),
        Event::Text("x".to_owned()),
    ] {
        frame(&ctx, &mut app, vec![event]);
        assert!(
            ctx.memory(|memory| memory.focused().is_some_and(|focused| focused == owner.unwrap()))
        );
    }
    assert_eq!(text(&app), "one\ntwo\nthree\nxxx");
}

/// Typing and Enter after a click must keep working; only the arrows used to break the focus.
#[test]
fn typing_and_enter_stay_with_the_document() {
    let ctx = egui::Context::default();
    let mut app = super::gui_tests::app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    click(&ctx, &mut app, Pos2::new(40.0, 100.0));
    let owner = ctx.memory(|memory| memory.focused());
    assert!(owner.is_some());
    for event in [Event::Text("x".to_owned()), key(Key::Enter), Event::Text("y".to_owned())] {
        frame(&ctx, &mut app, vec![event]);
        assert!(
            ctx.memory(|memory| memory.focused().is_some_and(|focused| focused == owner.unwrap()))
        );
    }
    assert_eq!(text(&app), "one\ntwo\nthx\nyree\n");
}

/// A drag asks for focus again on every step. Re-requesting from the widget that already owns
/// it installs an unfiltered focus entry, so the next arrow key walked away from the text.
#[test]
fn a_drag_does_not_wipe_the_keyboard_lock() {
    let ctx = egui::Context::default();
    let mut app = super::gui_tests::app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    let from = Pos2::new(40.0, 100.0);
    frame(&ctx, &mut app, vec![Event::PointerMoved(from), button(from, true)]);
    let to = Pos2::new(70.0, 100.0);
    frame(&ctx, &mut app, vec![Event::PointerMoved(to)]);
    frame(&ctx, &mut app, vec![button(to, false)]);
    let owner = ctx.memory(|memory| memory.focused());
    assert!(owner.is_some());
    frame(&ctx, &mut app, vec![key(Key::ArrowRight)]);
    frame(&ctx, &mut app, vec![key(Key::ArrowDown)]);
    frame(&ctx, &mut app, vec![Event::Text("x".to_owned())]);
    assert!(ctx.memory(|memory| memory.focused().is_some_and(|focused| focused == owner.unwrap())));
    assert!(text(&app).contains('x'), "the keystroke still reaches the buffer: {:?}", text(&app));
}

/// The rendered Markdown page reads keys through a hidden typing field; its neighbours must not
/// take that field's focus either.
#[test]
fn the_rendered_page_keeps_its_typing_field() {
    let ctx = egui::Context::default();
    let mut app =
        super::gui_markdown_tests::app_with_markdown("focus-page.md", "# Title\n\nhello world\n");
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, Vec::new());
    click(&ctx, &mut app, Pos2::new(160.0, 130.0));
    frame(&ctx, &mut app, Vec::new());
    let owner = ctx.memory(|memory| memory.focused());
    assert!(owner.is_some(), "the rendered text owns the keyboard");
    for event in [
        key(Key::ArrowDown),
        key(Key::ArrowDown),
        key(Key::ArrowRight),
        key(Key::ArrowRight),
        Event::Text("x".to_owned()),
        key(Key::Enter),
        Event::Text("y".to_owned()),
    ] {
        frame(&ctx, &mut app, vec![event]);
        assert!(
            ctx.memory(|memory| memory.focused().is_some_and(|focused| focused == owner.unwrap()))
        );
    }
    assert_eq!(super::gui_markdown_tests::whole(&app), "# Title\n\nhex\nyllo world\n");
}
