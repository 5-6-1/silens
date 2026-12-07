//! The source column beside the page: one document, two surfaces, each following the other.
//!
//! The page drives the column (the line under the column's top edge comes to the top of the
//! column), and the reader drives the page (scrolling the column takes the picture of that line to
//! the top of the page). These cases pin the second half: without it the column could be scrolled
//! without limit and the page would never say what it was showing.

use super::gui_markdown_tests::app_with_markdown;
use super::gui_markdown_tests::whole;

/// One frame of the whole window, not just the plain body: the source column lives on the renderer
/// path, which only the configuration's own `body` reaches.
fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        // A window that is not focused never gives a widget the keyboard, and the page's hidden
        // input field is exactly the thing this file is about.
        focused: true,
        ..Default::default()
    };
    // The whole window, not the body alone: it publishes the compare switch, and it leaves the
    // root `Ui` untouched — which is what tells egui the pointer is over the text and not over
    // some floating layer. A body that allocates the root's whole rect makes egui report every
    // wheel as claimed, and the view then scrolls nothing.
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

/// A page long enough that both surfaces can scroll a good way.
fn long_page() -> String {
    (0..40).map(|n| format!("段落 {n} 的一句话。\n\n")).collect()
}

/// One press or release of the left button, at one place.
fn button(at: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(at),
        egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        },
    ]
}

/// Open the page with the source column showing, and settle the frames it takes to get there.
fn page_with_source(ctx: &egui::Context, app: &mut crate::App) {
    let markdown = crate::CONFIGURES
        .iter()
        .position(|configure| configure.name() == "Markdown")
        .expect("a markdown configuration");
    for _ in 0..4 {
        app.state[app.active].file.edit_config = Some(markdown);
        app.state[app.active].file.mode = crate::Mode::View;
        app.mode = crate::Mode::View;
        app.set_parameter("compare", 1.0);
        frame(ctx, app, Vec::new());
        if app.is_markdown_config() {
            break;
        }
    }
    assert!(app.is_markdown_config(), "the page must be in force");
    for _ in 0..3 {
        frame(ctx, app, Vec::new());
    }
    assert!(app.state[0].view.side.is_some(), "the source column is there");
}

/// One wheel notch over the source column, then the frames egui spends smoothing it, and the
/// frames the page takes to answer with its own offset.
fn wheel_over_source(ctx: &egui::Context, app: &mut crate::App, delta: f32) -> f32 {
    let events = vec![
        egui::Event::PointerMoved(egui::pos2(100.0, 300.0)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, delta),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::default(),
        },
    ];
    frame(ctx, app, events);
    let mut offset = app.state[0].view.render_offset;
    for _ in 0..8 {
        frame(ctx, app, Vec::new());
        offset = offset.max(app.state[0].view.render_offset);
    }
    offset
}

#[test]
fn scrolling_the_source_column_takes_the_page_with_it() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("source-pulls-page.md", &long_page());
    page_with_source(&ctx, &mut app);
    let page_before = app.state[0].view.render_offset;
    let column_before = app.state[0].view.side.as_ref().expect("a column").offset;
    let page_after = wheel_over_source(&ctx, &mut app, -120.0);
    let column_after = app.state[0].view.side.as_ref().expect("a column").offset;
    assert!(column_after > column_before + 1.0, "the wheel moved the column: {column_before}");
    assert!(
        page_after > page_before + 1.0,
        "and the page followed it: {page_before} -> {page_after}"
    );
}

/// A reader who scrolls the page gets the column moved by the page, not the other way round: the
/// two must not take turns pushing each other a frame at a time.
#[test]
fn scrolling_the_page_does_not_make_the_column_push_it_back() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("page-pulls-column.md", &long_page());
    page_with_source(&ctx, &mut app);
    let events = vec![
        egui::Event::PointerMoved(egui::pos2(700.0, 300.0)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -120.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::default(),
        },
    ];
    frame(&ctx, &mut app, events);
    // egui spreads one notch over several frames of its own (the page uses the smoothed delta), so
    // the page keeps going down for a while after the event. What must never happen is the page
    // being pushed back up by the column's answer: the reader went down, and down is where the page
    // stays.
    let mut last = 0.0;
    let mut peak: f32 = 0.0;
    for _ in 0..60 {
        frame(&ctx, &mut app, Vec::new());
        let offset = app.state[0].view.render_offset;
        assert!(
            offset >= last - 0.5,
            "the column must not push the page back up: {last} -> {offset}"
        );
        last = offset;
        peak = peak.max(offset);
    }
    assert!(last > 1.0, "the page did scroll: {last}");
    let settled = last;
    for _ in 0..10 {
        frame(&ctx, &mut app, Vec::new());
    }
    assert!(
        (app.state[0].view.render_offset - settled).abs() < 0.5,
        "the page comes to rest: {settled} -> {}",
        app.state[0].view.render_offset
    );
    assert!(
        (peak - settled).abs() < 0.5,
        "nothing carried it further than the wheel asked: {peak} -> {settled}"
    );
}

/// A press in the source column takes the keyboard from a field elsewhere, and the caret goes
/// where the press landed. Before this the page's own input field — or any widget that still held
/// the focus, like a dialog that has just closed — made the column deaf: `apply` asked "does
/// anything have focus" and answered for the whole window, so the column never saw the press,
/// never took the focus and never drew a cursor. It could only be read.
#[test]
fn a_press_in_the_source_column_takes_the_keyboard_from_a_field_elsewhere() {
    let ctx = egui::Context::default();
    let mut app = app_with_markdown("press-in-source.md", &long_page());
    page_with_source(&ctx, &mut app);
    // A widget somewhere else holds the keyboard: a field the reader has just typed in, a dialog
    // that has just closed. The column must answer a press anyway.
    ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("a field elsewhere")));
    let before = app.state[0].edit.editor.as_ref().expect("a buffer").caret();
    let at = egui::pos2(100.0, 300.0);
    frame(&ctx, &mut app, button(at, true));
    frame(&ctx, &mut app, button(at, false));
    let placed = app.state[0].edit.editor.as_ref().expect("a buffer").caret();
    assert!(before != placed, "the press put the caret where it landed: {before} -> {placed}");
    // And the key that follows lands where the press put it: the column has the keyboard now.
    frame(&ctx, &mut app, vec![egui::Event::Text("x".to_owned())]);
    let text = whole(&app);
    assert!(text[placed..].starts_with('x'), "the key did not land at the press");
}
