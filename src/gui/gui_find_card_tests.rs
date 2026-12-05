//! The find card is a layer, so the page never pays for it.
//!
//! The card was once "docked": while it was open the page gave up a row at the top of its column so
//! the card had somewhere to sit. A reader rejected that on sight — "搜索这个浮窗是独立的，他要谁让
//! 呢" — and the cost was real: opening a search moved every line of the document down by a row and
//! closing it moved them back, which is a jump the reader did not ask for. These cases pin the page
//! to the same pixels with the card open as with it closed.

use super::gui_caret_tests::{app_with, shapes};

/// Where the first line of the document is painted, in points.
fn first_line(app: &mut crate::App, ctx: &egui::Context) -> f32 {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        focused: true,
        ..Default::default()
    };
    let out = crate::test_frame::run(ctx, input, |ui| app.frame_body(ui));
    let (_, drawn) = shapes(&out);
    let row = drawn
        .iter()
        .find(|item| item.galley.text().starts_with("alpha beta"))
        .expect("the document's first line is painted");
    row.pos.y
}

/// Opening the card must not move the page: same first line, same place.
#[test]
fn the_open_card_does_not_push_the_page_down() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    // A frame first, so the layout is settled before either reading.
    let _ = first_line(&mut app, &ctx);
    let closed = first_line(&mut app, &ctx);

    app.find.open = true;
    app.find.focus_query = false;
    let open = first_line(&mut app, &ctx);

    assert!((open - closed).abs() < 0.5, "the card moved the page by {} points", open - closed);
}

/// The same when the replacement row is showing, which is the taller card.
#[test]
fn the_taller_card_does_not_push_the_page_down_either() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    let _ = first_line(&mut app, &ctx);
    let closed = first_line(&mut app, &ctx);

    app.find.open = true;
    app.find.replace_open = true;
    app.find.focus_query = false;
    let open = first_line(&mut app, &ctx);

    assert!(
        (open - closed).abs() < 0.5,
        "the replace card moved the page by {} points",
        open - closed
    );
}
