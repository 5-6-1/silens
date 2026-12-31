//! The `:` line, driven the way a frame drives it: the row it types on, the card it offers, and the
//! command it hands the App. Kept apart from `gui_status_tests` so both files stay inside the line
//! budget, and because this one is about the command table rather than the strip.

use egui::{Pos2, Rect, vec2};

fn texts(output: &egui::FullOutput) -> Vec<String> {
    fn walk(shape: &egui::epaint::Shape, words: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => words.push(text.galley.text().to_owned()),
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    walk(shape, words);
                }
            }
            _ => {}
        }
    }
    let mut words = Vec::new();
    for clipped in &output.shapes {
        walk(&clipped.shape, &mut words);
    }
    words
}

fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 700.0))),
        events,
        ..Default::default()
    }
}

fn step(
    ctx: &egui::Context, session: &mut crate::configure::plain::session::PlainSession,
    doc: &mut crate::app::doc::Doc, events: Vec<egui::Event>,
) {
    crate::test_frame::run(ctx, input(events), |ui| {
        crate::app::helix_run::publish(session, true);
        crate::app::helix_run::keys(ui, session, doc);
    });
}

fn typed(text: &str) -> egui::Event {
    egui::Event::Text(text.to_owned())
}

fn enter() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// `:` owns the bottom row the way hx's command prompt does: the line is typed there, the card
/// lists what the line could become, and Enter hands the command to the App.
#[test]
fn the_colon_line_opens_on_the_prompt_row_and_names_a_command() {
    let ctx = egui::Context::default();
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = crate::app::doc::Doc::new("one\n".to_owned());
    step(&ctx, &mut session, &mut doc, vec![typed(":")]);
    assert_eq!(crate::app::helix_gate::prompt_line(&mut session).as_deref(), Some(":"));
    // The card is an Area, so its shapes land on the frame after the one that lays it out.
    let _ = crate::test_frame::run(&ctx, input(Vec::new()), |ui| {
        crate::app::helix_command::show(ui.ctx(), &session);
    });
    let output = crate::test_frame::run(&ctx, input(Vec::new()), |ui| {
        crate::app::helix_command::show(ui.ctx(), &session);
    });
    let words = texts(&output);
    assert!(words.iter().any(|word| word == "Commands"), "no command card: {words:?}");
    assert!(words.iter().any(|word| word == "write"), "the table is not listed: {words:?}");

    step(&ctx, &mut session, &mut doc, vec![typed("wq")]);
    assert_eq!(crate::app::helix_gate::prompt_line(&mut session).as_deref(), Some(":wq"));
    step(&ctx, &mut session, &mut doc, vec![enter()]);
    assert_eq!(
        crate::app::helix_command::take(&mut session),
        Some(crate::app::helix_command::Command::WriteQuit),
        "Enter hands the command to the App"
    );
    assert_eq!(crate::app::helix_gate::prompt_line(&mut session), None, "the prompt closed");
}

/// A line that names nothing is answered on the prompt row instead of being run, the way hx says
/// `unknown command` under the prompt.
#[test]
fn a_line_that_names_no_command_is_answered_on_the_prompt_row() {
    let ctx = egui::Context::default();
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = crate::app::doc::Doc::new("one\n".to_owned());
    step(&ctx, &mut session, &mut doc, vec![typed(":")]);
    step(&ctx, &mut session, &mut doc, vec![typed("frobnicate")]);
    step(&ctx, &mut session, &mut doc, vec![enter()]);
    assert_eq!(crate::app::helix_command::take(&mut session), None, "nothing to run");
    assert_eq!(
        crate::app::helix_gate::prompt_line(&mut session).as_deref(),
        Some("unknown command: frobnicate")
    );
}

/// hx's `/` prompt takes a regex, not a literal: `\d+` finds the number, and a pattern that does
/// not compile is answered on the prompt row with the parser's own words instead of moving.
#[test]
fn a_slash_query_is_a_regex_and_a_broken_one_is_reported() {
    let ctx = egui::Context::default();
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = crate::app::doc::Doc::new("one 42 two\n".to_owned());
    step(&ctx, &mut session, &mut doc, vec![typed("/")]);
    step(&ctx, &mut session, &mut doc, vec![typed("\\d+")]);
    step(&ctx, &mut session, &mut doc, vec![enter()]);
    assert_eq!(doc.selection(), Some((4, 6)), "the digits are the match");

    let mut doc = crate::app::doc::Doc::new("one 42 two\n".to_owned());
    step(&ctx, &mut session, &mut doc, vec![typed("/")]);
    step(&ctx, &mut session, &mut doc, vec![typed("(")]);
    step(&ctx, &mut session, &mut doc, vec![enter()]);
    assert_eq!(doc.selection(), None, "an uncompilable pattern moves nothing");
    let line = crate::app::helix_gate::prompt_line(&mut session).unwrap_or_default();
    assert!(line.to_lowercase().contains("regex"), "the row says why: {line}");
}

/// The prompt row is drawn by the frame, not by the viewer, so this drives `hints_strip` itself: a
/// typed query starts at the left edge of the row, the way hx types `/` and `:` on its own prompt
/// line, and the row draws the line it holds. A panic here is what a reader would see as a dead
/// window.
#[test]
fn the_prompt_row_puts_a_query_on_the_left() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    app.ensure_instance();
    let mut doc = crate::app::doc::Doc::new("one two\n".to_owned());
    // `:` opens the command prompt on the shared row; `w` is typed into it.
    step(&ctx, app.session_mut().expect("session"), &mut doc, vec![typed(":")]);
    step(&ctx, app.session_mut().expect("session"), &mut doc, vec![typed("w")]);
    let rect = Rect::from_min_size(Pos2::new(0.0, 600.0), vec2(800.0, 18.0));
    let output = crate::test_frame::run(&ctx, input(Vec::new()), |ui| {
        app.hints_strip(ui.ctx(), rect);
    });
    fn lefts(shape: &egui::epaint::Shape, xs: &mut Vec<f32>) {
        match shape {
            egui::epaint::Shape::Text(text) => xs.push(text.pos.x),
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    lefts(shape, xs);
                }
            }
            _ => {}
        }
    }
    let mut xs = Vec::new();
    for shape in &output.shapes {
        lefts(&shape.shape, &mut xs);
    }
    assert!(texts(&output).iter().any(|text| text == ":w"), "the row draws the line");
    assert!(xs.iter().any(|x| *x < rect.center().x), "the query reads from the left edge: {xs:?}");
}

fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

fn mode(session: &crate::configure::plain::session::PlainSession) -> crate::app::helix::Mode {
    crate::app::helix_run::current_mode(session)
}

#[test]
fn escape_leaves_insert_mode_and_control_x_takes_one_off_the_digit() {
    let ctx = egui::Context::default();
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = crate::app::doc::Doc::new("v 5\n".to_owned());
    step(&ctx, &mut session, &mut doc, vec![typed("i")]);
    assert_eq!(mode(&session), crate::app::helix::Mode::Insert, "`i` opens insert mode");
    step(&ctx, &mut session, &mut doc, vec![key(egui::Key::Escape, egui::Modifiers::NONE)]);
    assert_eq!(mode(&session), crate::app::helix::Mode::Normal, "one Escape leaves insert mode");
    // `Ctrl-x` decrements the digit under the cursor; `Ctrl-a` has had a test since it landed, and
    // the reader reported the pair as half missing.
    step(&ctx, &mut session, &mut doc, vec![typed("ll")]);
    step(&ctx, &mut session, &mut doc, vec![key(egui::Key::X, egui::Modifiers::CTRL)]);
    assert_eq!(doc.slice(0, doc.len()), "v 4\n");
}

/// hx's `n` repeats the search in the direction `/` or `?` set, and `N` goes the other way once;
/// neither rewrites the stored direction (the reader saw `N` flip what the next `n` did).
#[test]
fn capital_n_does_not_flip_the_direction_a_slash_set() {
    let ctx = egui::Context::default();
    let mut session = crate::configure::plain::session::PlainSession::default();
    let mut doc = crate::app::doc::Doc::new("a b a b a\n".to_owned());
    step(&ctx, &mut session, &mut doc, vec![typed("/")]);
    step(&ctx, &mut session, &mut doc, vec![typed("a")]);
    step(&ctx, &mut session, &mut doc, vec![enter()]);
    assert_eq!(doc.selection(), Some((4, 5)), "the first `a` after the cursor");
    step(&ctx, &mut session, &mut doc, vec![typed("n")]);
    assert_eq!(doc.selection(), Some((8, 9)), "`n` goes on forward");
    step(&ctx, &mut session, &mut doc, vec![typed("N")]);
    assert_eq!(doc.selection(), Some((4, 5)), "`N` goes back once");
    step(&ctx, &mut session, &mut doc, vec![typed("n")]);
    assert_eq!(doc.selection(), Some((8, 9)), "`n` still runs forward after an `N`");
}
