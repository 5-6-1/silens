//! The mouse path, driven with synthetic pointer events.
//!
//! The window has no automated test until now: every mouse behaviour was confirmed by taking a
//! screenshot of a running window and looking at it, which is why "the click does nothing" reached
//! the reader twice. A headless `egui::Context` runs the real `viewer_body`, so the events below go
//! through the same hit test, the same response and the same `App` state as a real click.

use egui::{Event, PointerButton, Pos2, Rect, vec2};

pub(crate) fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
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

/// Line row height at the default font size, and the padding above the first row.
pub(crate) const ROW: f32 = 13.0 * 1.5;
pub(crate) const PAD: f32 = 6.0;

/// Run one frame of the viewer inside a panel of known size, handing it `events`.
pub(crate) fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
}

/// Run one frame in a panel of a given width, so a resize can be acted out without a window.
fn sized_frame(ctx: &egui::Context, app: &mut crate::App, width: f32) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0))),
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
}

/// Lay the page out once, then click `at`: two frames, because a widget is clicked against the
/// rect the previous frame gave it.
pub(crate) fn click_mode(app: &mut crate::App, at: Pos2, button: PointerButton) {
    let ctx = egui::Context::default();
    frame(&ctx, app, Vec::new());
    let event =
        |pressed| Event::PointerButton { pos: at, button, pressed, modifiers: Default::default() };
    frame(&ctx, app, vec![Event::PointerMoved(at), event(true), event(false)]);
}

fn left_click(app: &mut crate::App, at: Pos2) {
    click_mode(app, at, PointerButton::Primary);
}

/// Press a button and leave it down for the frame, so the frame sees `is_pointer_button_down_on`.
///
/// A press and its release inside one frame's event list never looks like a drag: egui has already
/// cleared the button by the time the application reads it. The right-click bug only shows up in
/// the frame that holds the button down, which is why the older tests missed it.
pub(crate) fn press_mode(app: &mut crate::App, at: Pos2, button: PointerButton) {
    let ctx = egui::Context::default();
    frame(&ctx, app, Vec::new());
    let event =
        |pressed| Event::PointerButton { pos: at, button, pressed, modifiers: Default::default() };
    frame(&ctx, app, vec![Event::PointerMoved(at), event(true)]);
}

/// The centre of row `row` (0 based) in the gutter: two pixels left of the text.
fn gutter(row: usize) -> Pos2 {
    Pos2::new(2.0, PAD + ROW * row as f32 + ROW / 2.0)
}

pub(crate) const FUNCTIONS: &str = "use std::fmt;\n\nfn alpha(n: usize) -> usize {\n    let a = n * 2;\n    let b = a + 1;\n    b\n}\n";

#[test]
fn a_click_in_the_gutter_folds_the_block_and_leaves_the_caret_alone() {
    let mut app = app_with(FUNCTIONS);
    assert!(app.state[0].view.folds.is_empty(), "nothing is folded to begin with");

    left_click(&mut app, gutter(2));

    let folds = &app.state[0].view.folds;
    assert_eq!(folds.len(), 1, "the click on row three folded its block");
    assert_eq!(folds.at(0).start, 2);
    assert_eq!(folds.hidden_total(), 4, "the body and its closing brace");
    let caret = app.state[0]
        .edit
        .editor
        .as_ref()
        .expect("model")
        .line_col(app.state[0].edit.editor.as_ref().expect("model").caret());
    assert_eq!(caret.0, 0, "a click in the gutter is not a click in the text");
}

#[test]
fn a_click_in_the_text_puts_the_caret_where_the_pointer_is() {
    let mut app = app_with(FUNCTIONS);
    // Fourth row, past the indent: the caret should land inside `let a = n * 2;`.
    left_click(&mut app, Pos2::new(60.0, PAD + ROW * 3.0 + ROW / 2.0));

    let doc = app.state[0].edit.editor.as_ref().expect("model");
    let (row, _column) = doc.line_col(doc.caret());
    assert_eq!(row, 3, "the caret went to the row under the pointer");
    assert!(app.state[0].view.folds.is_empty(), "text clicks do not fold");
}

#[test]
fn a_right_click_outside_the_selection_moves_the_caret_there() {
    let mut app = app_with(FUNCTIONS);
    let doc = app.state[0].edit.editor.as_mut().expect("model");
    let from = doc.index_of(0, 0);
    let to = doc.index_of(0, 5);
    doc.move_caret(from, false);
    doc.move_caret(to, true);
    left_click(&mut app, Pos2::new(60.0, PAD + ROW * 4.0 + ROW / 2.0));
    assert!(
        app.state[0].edit.editor.as_ref().expect("model").selection().is_none(),
        "a plain click clears it"
    );

    // Select again, then right-click away from it: the caret follows the menu's target.
    let doc = app.state[0].edit.editor.as_mut().expect("model");
    let from = doc.index_of(2, 0);
    let to = doc.index_of(2, 8);
    doc.move_caret(from, false);
    doc.move_caret(to, true);
    click_mode(&mut app, Pos2::new(60.0, PAD + ROW * 5.0 + ROW / 2.0), PointerButton::Secondary);
    let doc = app.state[0].edit.editor.as_ref().expect("model");
    assert_eq!(doc.line_col(doc.caret()).0, 5, "the right click put the caret on its row");
}

#[test]
fn a_right_click_opens_a_layer_over_the_text() {
    // The menu itself is drawn by egui in a popup layer; what a test can hold on to is that the
    // layer exists after the right click and did not before. That is the half of the bug the
    // reader sees: "right-click does nothing" was a missing popup, not a missing item.
    let mut app = app_with(FUNCTIONS);
    let ctx = egui::Context::default();
    let at = Pos2::new(120.0, PAD + ROW * 2.0 + ROW / 2.0);
    frame(&ctx, &mut app, Vec::new());
    let before = ctx.layer_id_at(at);
    let event = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Default::default(),
    };
    frame(&ctx, &mut app, vec![Event::PointerMoved(at), event(true), event(false)]);
    // egui shows a popup on the frame after the one that opened it.
    frame(&ctx, &mut app, Vec::new());
    let probes = [at, Pos2::new(at.x + 20.0, at.y + 20.0), Pos2::new(at.x + 40.0, at.y + 30.0)];
    assert!(
        probes.iter().any(|probe| ctx.layer_id_at(*probe) != before),
        "the right click left a layer of its own over the text"
    );
}

#[test]
fn clicking_a_menu_row_answers_with_that_rows_action() {
    // Lay the rows out once to learn where they are, then click the one that says 粘贴.
    let ctx = egui::Context::default();
    let mut drawn = Vec::new();
    let run = |ctx: &egui::Context, events: Vec<Event>, seen: &mut Vec<(crate::Action, Rect)>| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 600.0))),
            events,
            ..Default::default()
        };
        let mut answer = None;
        let _ = crate::test_frame::run(ctx, input, |ui| {
            let (picked, rects) = crate::app::context_menu::rows(ui);
            answer = picked;
            *seen = rects;
        });
        answer
    };
    assert_eq!(run(&ctx, Vec::new(), &mut drawn), None, "drawing is not choosing");
    let paste = drawn
        .iter()
        .find(|(action, _)| *action == crate::Action::Paste)
        .map(|(_, rect)| rect.center())
        .expect("the menu still offers 粘贴");
    let event = |pressed| Event::PointerButton {
        pos: paste,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    let answer = run(&ctx, vec![Event::PointerMoved(paste), event(true), event(false)], &mut drawn);
    assert_eq!(answer, Some(crate::Action::Paste), "the row reports the action it names");
}

#[test]
fn a_script_with_no_name_asks_its_first_line() {
    let dir = std::env::temp_dir().join("just-open-shebang");
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    let path = dir.join("script");
    std::fs::write(&path, "#!/usr/bin/env lua\nprint(1)\n").expect("the fixture");

    let mut app = crate::App::new();
    app.open(path);
    assert_eq!(
        app.active_highlight_suffix().as_deref(),
        Some("lua"),
        "the shebang names the grammar when the file name does not"
    );
}

/// The row at the top of the view, read back from the index the view is using.
fn top_row(app: &crate::App) -> usize {
    let view = &app.state[0].view;
    let map = view.wrap_cache.as_ref().expect("an index");
    let first = crate::app::geometry::row_of_offset(view.edit_offset, ROW).get();
    map.resolve(first.min(map.total().saturating_sub(1))).0
}

#[test]
fn a_width_change_keeps_the_row_at_the_top() {
    let text: String = (0..400)
        .map(|row| format!("row {row} with enough words to wrap once the window is narrow\n"))
        .collect();
    let mut app = app_with(&text);
    app.set_parameter("wrap", 1.0);
    app.state[0].view.edit_offset = ROW * 120.0;
    let ctx = egui::Context::default();

    // Wide: the index covers the whole file before the position is read.
    settled(&ctx, &mut app, 900.0);
    let before = top_row(&app);
    assert!(before > 0, "the view starts scrolled into the file");

    // Narrower: the rows above the view wrap into more lines, so every pixel offset below them
    // changes. The row at the top must not.
    settled(&ctx, &mut app, 520.0);
    assert_eq!(top_row(&app), before, "the same row stayed at the top");
}

/// Run frames at `width` until the wrap index describes that width and the whole file. A fixed
/// number of frames reads the position while the index is still building on a loaded machine, and
/// then reports row 0 for a view that is scrolled.
fn settled(ctx: &egui::Context, app: &mut crate::App, width: f32) {
    let before = app.state[0].view.wrap_cache.as_ref().map(|map| map.usable());
    for _ in 0..64 {
        sized_frame(ctx, app, width);
        let indexed = app.state[0]
            .view
            .wrap_cache
            .as_ref()
            .is_some_and(|map| map.is_complete() && Some(map.usable()) != before);
        if !indexed {
            continue;
        }
        // The index can finish a frame before the view re-anchors its offset onto the new rows, and
        // then the position read here is still the old one. Wait until it stops moving.
        let first = top_row(app);
        sized_frame(ctx, app, width);
        if top_row(app) == first {
            return;
        }
    }
    panic!("the wrap index for {width} px never settled");
}

#[test]
fn a_fresh_index_reports_how_far_it_has_come() {
    let text: String = (0..400).map(|row| format!("row {row}\n")).collect();
    let mut app = app_with(&text);
    app.set_parameter("wrap", 1.0);
    let ctx = egui::Context::default();
    sized_frame(&ctx, &mut app, 900.0);

    // Half of a fresh index, as the frame after a rebuild sees it.
    app.state[0].view.wrap_phase =
        crate::app::wrap_hold::Phase::Building { measured: 100, rows: 400 };
    match app.busy() {
        Some(crate::app::busy::Busy::Laying { fraction, text }) => {
            assert_eq!(fraction, Some(0.25), "a quarter measured");
            assert!(text.contains("100"), "the count is spoken: {text}");
        }
        _ => panic!("a measured index is something to wait for"),
    }
    // A complete index is not.
    app.state[0].view.wrap_phase = crate::app::wrap_hold::Phase::Idle;
    assert!(app.busy().is_none(), "nothing left to wait for");
}

/// What one screenful costs on a CPU painter.
///
/// Ignored by default: it wants `JUST_OPEN_CPU_PROBE=<file>` and a release build to mean anything.
/// It paints the real viewer through a software backend, so the number is the same work a window
/// would do when Windows has no hardware adapter and wgpu falls back to WARP.
#[test]
#[ignore]
fn cpu_paint_cost() {
    use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
    use std::time::Instant;

    let path = std::env::var("JUST_OPEN_CPU_PROBE").expect("JUST_OPEN_CPU_PROBE=<file>");
    let mut app = crate::App::new();
    app.open(std::path::PathBuf::from(path));
    let ctx = egui::Context::default();
    crate::app::fonts::install_fonts(&ctx, None);
    ctx.set_pixels_per_point(2.0);

    // A 1100x720 logical window on a 200% display: the same 2200x1440 pixels WARP charges for.
    let (width, height) = (2200, 1440);
    let mut pixels = vec![[0u8; 4]; width * height];
    let mut paint = EguiSoftwareRender::new(ColorFieldOrder::Bgra);
    let mut paints = Vec::new();

    for step in 0..16 {
        if let Some(state) = app.state.get_mut(app.active) {
            state.view.edit_offset += ROW;
        }
        app.render = None;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1100.0, 720.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| app.viewer_body(ui, true));
        let primitives = ctx.tessellate(out.shapes, out.pixels_per_point);
        let mut target = BufferMutRef::new(&mut pixels, width, height);
        let started = Instant::now();
        paint.render(&mut target, &primitives, &out.textures_delta, out.pixels_per_point);
        out.textures_delta.clear();
        let ms = started.elapsed().as_secs_f32() * 1000.0;
        println!("paint {step}: {ms:7.1} ms, {} primitives", primitives.len());
        if step > 2 {
            paints.push(ms);
        }
    }
    paints.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
    let mean = paints.iter().sum::<f32>() / paints.len() as f32;
    println!(
        "cpu paint: best {:.1} ms, mean {:.1} ms, worst {:.1} ms",
        paints[0],
        mean,
        paints[paints.len() - 1]
    );
}
