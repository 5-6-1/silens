//! The two things the bottom rows say that a reader reads first: how many selections a command
//! will act on, and where the next character of a query goes.
//!
//! hx writes `1 sel` for one selection and `2/3 sels` for several
//! (`helix-term/src/ui/statusline.rs::render_selections`: the primary's place first, the total
//! second). And a row you type into carries a caret; without one a half-typed `/foo` looks like a
//! finished line.

use egui::{Pos2, Rect, vec2};

fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        events,
        ..Default::default()
    }
}

fn typed(text: &str) -> egui::Event {
    egui::Event::Text(text.to_owned())
}

fn words(output: &egui::FullOutput) -> Vec<String> {
    fn walk(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_owned()),
            egui::epaint::Shape::Vec(shapes) => {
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

fn bars(output: &egui::FullOutput) -> Vec<egui::Rect> {
    let mut out = Vec::new();
    for clipped in &output.shapes {
        if let egui::epaint::Shape::Rect(rect) = &clipped.shape
            && rect.fill == crate::theme::accent()
        {
            out.push(rect.rect);
        }
    }
    out
}

/// One frame of keys, then the status strip's words.
fn status(ctx: &egui::Context, doc: &mut crate::app::doc::Doc, keys: &[&str]) -> Vec<String> {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app.ensure_instance();
    crate::test_frame::run(ctx, input(Vec::new()), |_ui| {
        crate::app::helix_run::publish(app.session_mut().expect("session"), true);
    });
    for key in keys {
        crate::test_frame::run(ctx, input(vec![typed(key)]), |ui| {
            let session = app.session_mut().expect("session");
            crate::app::helix_run::publish(session, true);
            crate::app::helix_run::keys(ui, session, doc);
        });
    }
    let output = crate::test_frame::run(ctx, input(Vec::new()), |ui| {
        let rect = ui.max_rect();
        app.status_strip(ui.ctx(), rect);
    });
    words(&output)
}

#[test]
fn the_status_bar_counts_the_selections_like_hx() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("one\ntwo\nthree\n".to_owned());
    // `CC` copies the cursor twice: three selections, and the primary is the last of them — hx
    // reports `3/3 sels` because `copy_selection_on_line` parks the primary on the new copy.
    let counted = status(&ctx, &mut doc, &["C", "C"]);
    assert!(
        counted.iter().any(|word| word == "3/3 sels"),
        "the selections are not counted the way hx counts them: {counted:?}"
    );
    // `,` keeps only the primary, so the line goes back to hx's one-selection spelling.
    let kept = status(&ctx, &mut doc, &[","]);
    assert!(
        kept.iter().any(|word| word == "1 sel"),
        "one selection is not spelled `1 sel`: {kept:?}"
    );
}

#[test]
fn a_query_row_carries_a_caret() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app.ensure_instance();
    let mut doc = crate::app::doc::Doc::new("one two\n".to_owned());
    crate::test_frame::run(&ctx, input(vec![typed("/")]), |ui| {
        let session = app.session_mut().expect("session");
        crate::app::helix_run::publish(session, true);
        crate::app::helix_run::keys(ui, session, &mut doc);
    });
    let output = crate::test_frame::run(&ctx, input(vec![typed("tw")]), |ui| {
        let session = app.session_mut().expect("session");
        crate::app::helix_run::publish(session, true);
        crate::app::helix_run::keys(ui, session, &mut doc);
        let rect = ui.max_rect();
        app.hints_strip(ui.ctx(), rect);
    });
    let query = crate::app::helix_gate::prompt_query(app.session_mut().expect("session"))
        .expect("the query is being typed");
    assert_eq!(query, "search:tw", "the row shows what is being typed");
    let bars = bars(&output);
    assert_eq!(bars.len(), 1, "the query row has no caret: {bars:?}");
    assert!(
        bars[0].height() > 4.0 && bars[0].width() < 4.0,
        "the caret is not a bar: {:?}",
        bars[0]
    );
}

#[test]
fn alt_period_does_not_type_a_dot() {
    // A real keyboard delivers both a `Key::Period` with Alt held and a `Text(".")` event for it.
    // The chord table read the first as `Alt-.` (repeat the last motion) and the character path
    // typed the second, so the repeat came out looking exactly like a plain `.`.
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app.ensure_instance();
    let mut doc = crate::app::doc::Doc::new("alpha\n".to_owned());
    crate::test_frame::run(&ctx, input(Vec::new()), |_ui| {
        crate::app::helix_run::publish(app.session_mut().expect("session"), true);
    });
    let alt = egui::Modifiers { alt: true, ..Default::default() };
    let events = vec![
        egui::Event::ModifiersChanged(alt),
        egui::Event::Key {
            key: egui::Key::Period,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: alt,
        },
        typed("."),
    ];
    crate::test_frame::run(&ctx, input(events), |ui| {
        let session = app.session_mut().expect("session");
        crate::app::helix_run::publish(session, true);
        crate::app::helix_run::keys(ui, session, &mut doc);
    });
    assert_eq!(doc.text(), "alpha\n", "`Alt-.` typed a dot instead of repeating a motion");
}
