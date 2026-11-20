//! `gw`: the label jump, driven through the real viewer.
//!
//! hx's `goto_word` labels the words on screen with two letters and jumps to the one whose pair is
//! typed (`helix-term/src/commands.rs`, `jump_to_word` / `jump_to_label`). The tutorial's 9.4 walks a
//! reader through it, so the case here drives the tutorial's own keys: `g`, `w`, then the label.

use egui::{Event, Pos2, Rect, vec2};

fn app_with(text: &str) -> crate::App {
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
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app
}

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    let _ = frame_output(ctx, app, events);
}

fn frame_output(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true))
}

fn typed(ctx: &egui::Context, app: &mut crate::App, keys: &str) {
    for ch in keys.chars() {
        frame(ctx, app, vec![Event::Text(ch.to_string())]);
    }
}

fn text(app: &crate::App) -> String {
    app.state[0].edit.editor.as_ref().expect("the tab keeps an editor").text().into_owned()
}

fn caret(app: &crate::App) -> usize {
    app.state[0].edit.editor.as_ref().expect("the tab keeps an editor").caret()
}

fn escape(ctx: &egui::Context, app: &mut crate::App) {
    frame(
        ctx,
        app,
        vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
}

#[test]
fn a_label_pair_jumps_to_its_word() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\nfour five\n");
    frame(&ctx, &mut app, Vec::new());
    // The cursor sits on `one`, so that word gets no label: the pairs from the top left are `aa`
    // for `two`, `ab` for `three`, `ac` for `four`, `ad` for `five`.
    typed(&ctx, &mut app, "gw");
    assert!(crate::app::helix_label::is_open(&ctx), "gw must wait for its label");
    typed(&ctx, &mut app, "aa");
    assert!(!crate::app::helix_label::is_open(&ctx), "the pair finishes the jump");
    assert_eq!(caret(&app), 4, "the jump lands on the word's first character");
    typed(&ctx, &mut app, "iZ");
    escape(&ctx, &mut app);
    assert_eq!(text(&app), "one Ztwo three\nfour five\n");
}

#[test]
fn the_cursors_own_word_has_no_label() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\n");
    frame(&ctx, &mut app, Vec::new());
    // The cursor sits on `one`, so the first label names `two`: `aa`, then `ab` is `three`.
    typed(&ctx, &mut app, "gw");
    typed(&ctx, &mut app, "aa");
    assert_eq!(caret(&app), 4);
}

#[test]
fn escape_drops_the_labels() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\n");
    frame(&ctx, &mut app, Vec::new());
    typed(&ctx, &mut app, "gw");
    assert!(crate::app::helix_label::is_open(&ctx));
    escape(&ctx, &mut app);
    assert!(!crate::app::helix_label::is_open(&ctx), "escape closes the labels");
    assert_eq!(caret(&app), 0, "escape must not move the cursor");
}

#[test]
fn a_key_with_no_label_closes_the_jump() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\n");
    frame(&ctx, &mut app, Vec::new());
    typed(&ctx, &mut app, "gwz");
    assert!(!crate::app::helix_label::is_open(&ctx));
    assert_eq!(caret(&app), 0);
}

#[test]
fn the_prompt_row_shows_the_pair_so_far() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\n");
    frame(&ctx, &mut app, Vec::new());
    typed(&ctx, &mut app, "gwa");
    assert_eq!(
        crate::app::helix_gate::prompt_query(&ctx),
        Some("gw:a".to_owned()),
        "the prompt row says which label is half typed"
    );
}

#[test]
fn every_labelled_word_gets_a_badge() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\nfour five\n");
    frame(&ctx, &mut app, Vec::new());
    typed(&ctx, &mut app, "gw");
    // A frame after `gw` is what fills in the candidates and paints them, so ask for one.
    let out = frame_output(&ctx, &mut app, Vec::new());
    let accent = crate::theme::active().accent;
    // The caret block is accent-coloured too, so a badge is told apart by its width: two cells
    // against the caret's one.
    let badges = out
        .shapes
        .iter()
        .filter(|shape| {
            matches!(&shape.shape, egui::Shape::Rect(rect)
                if rect.fill == accent && rect.rect.width() > 10.0)
        })
        .count();
    assert_eq!(badges, 4, "four words are labelled: the cursor's own word gets no badge");
}
