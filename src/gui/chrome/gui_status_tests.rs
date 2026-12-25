//! The prompt row under the status strip, driven the way the frame drives it.
//!
//! hx parks a half-typed command in a row of its own (`2g`, `f`); the failure this guards against
//! is the row being drawn but never fed, so a reader typing `2g` sees nothing and assumes the key
//! was lost. The keys go through `helix_run::keys`, not straight into the state, so the test
//! covers the path that a real frame takes.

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

#[test]
fn the_status_bar_shows_the_keys_a_command_is_waiting_for() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());

    let keys = input(vec![egui::Event::Text("2".to_owned()), egui::Event::Text("g".to_owned())]);
    let output = crate::test_frame::run(&ctx, keys, |ui| {
        crate::app::helix_run::publish(ui.ctx(), true);
        crate::app::helix_run::keys(ui, &mut doc);
        let rect = ui.max_rect();
        app.status_strip(ui.ctx(), rect);
    });
    let words = texts(&output);
    assert!(
        words.iter().any(|word| word == "2g"),
        "the count and the prefix are not shown as typed: {words:?}"
    );
}

#[test]
fn a_finished_command_leaves_the_prompt_row_empty() {
    let ctx = egui::Context::default();
    let mut app = crate::App::new();
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());

    // The whole command in one frame: `2` and `l` move two characters and nothing is left over.
    let keys = input(vec![egui::Event::Text("2".to_owned()), egui::Event::Text("l".to_owned())]);
    let output = crate::test_frame::run(&ctx, keys, |ui| {
        crate::app::helix_run::publish(ui.ctx(), true);
        crate::app::helix_run::keys(ui, &mut doc);
        let rect = ui.max_rect();
        app.hints_strip(ui.ctx(), rect);
    });
    assert!(texts(&output).is_empty(), "a completed command left a hint behind");
}

fn step(ctx: &egui::Context, doc: &mut crate::app::doc::Doc, events: Vec<egui::Event>) {
    crate::test_frame::run(ctx, input(events), |ui| {
        crate::app::helix_run::publish(ui.ctx(), true);
        crate::app::helix_run::keys(ui, doc);
    });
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

fn typed(text: &str) -> egui::Event {
    egui::Event::Text(text.to_owned())
}

/// `/two` on "one two one" must land on `two`, the way hx reports it at 1:7 and `d` then removes
/// exactly those three bytes. A port that searched from the line start would find `one` first.
#[test]
fn a_slash_query_lands_on_its_match() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("one two one\n".to_owned());
    step(&ctx, &mut doc, vec![typed("/")]);
    step(&ctx, &mut doc, vec![typed("two")]);
    assert_eq!(
        crate::app::helix_gate::prompt_line(&ctx).as_deref(),
        Some("search:two"),
        "the query is typed on the prompt row"
    );
    step(&ctx, &mut doc, vec![enter()]);
    assert_eq!(doc.selection(), Some((4, 7)), "the match is the selection");
    assert_eq!(doc.caret(), 7, "the head sits past the match, as hx's range does");
    assert_eq!(crate::app::helix_gate::prompt_line(&ctx), None, "the prompt closed");
}

/// hx answers a repeat that runs off the end by wrapping and saying so on the prompt row; the
/// message is the only place the reader learns the search did not stop at the last match.
#[test]
fn a_repeat_searches_again_and_names_the_wrap() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("a b a b\n".to_owned());
    step(&ctx, &mut doc, vec![typed("/")]);
    step(&ctx, &mut doc, vec![typed("a")]);
    step(&ctx, &mut doc, vec![enter()]);
    assert_eq!(doc.selection(), Some((4, 5)), "the second `a`");
    step(&ctx, &mut doc, vec![typed("n")]);
    assert_eq!(doc.selection(), Some((0, 1)), "wrapped to the first `a`");
    assert_eq!(
        crate::app::helix_gate::prompt_line(&ctx).as_deref(),
        Some("Wrapped around document")
    );
}

fn ctrl(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::CTRL,
    }
}

/// `Ctrl-a` / `Ctrl-x` carry no text, so they have to survive the trip through `helix_run::keys`
/// on their own; hx's readings are `v 41` on the `1` becoming `v 42`, and `7` then `Ctrl-x` on the
/// `5` of `v 5` becoming `v -2`.
#[test]
fn control_a_bumps_the_digit_the_cursor_sits_on() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("v 41\n".to_owned());
    step(&ctx, &mut doc, vec![typed("lll")]);
    step(&ctx, &mut doc, vec![ctrl(egui::Key::A)]);
    assert_eq!(doc.slice(0, doc.len()), "v 42\n", "Ctrl-a did not bump the digit");
    assert_eq!(doc.caret(), 3, "the cursor stays on the digit it changed");
}

#[test]
fn control_x_takes_the_count_typed_in_front_of_it() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("v 5\n".to_owned());
    step(&ctx, &mut doc, vec![typed("ll7")]);
    step(&ctx, &mut doc, vec![ctrl(egui::Key::X)]);
    assert_eq!(doc.slice(0, doc.len()), "v -2\n");
    assert_eq!(doc.caret(), 3);
}

/// `>` shifts the lines the selection covers, the way hx's `indent` runs over `get_lines`: `v j >`
/// gives both lines a level and leaves the third alone.
#[test]
fn shift_period_indents_the_lines_the_selection_covers() {
    let ctx = egui::Context::default();
    crate::app::helix_indent::publish(&ctx, Some(std::path::Path::new("one.rs")));
    let mut doc = crate::app::doc::Doc::new("a\nb\nc\n".to_owned());
    step(&ctx, &mut doc, vec![typed("xx")]);
    step(&ctx, &mut doc, vec![typed(">")]);
    // A Rust file indents four spaces, hx's `indent_style` for the language.
    assert_eq!(doc.slice(0, doc.len()), "    a\n    b\nc\n");
    // And the selection is still a selection, so a second `>` shifts the same two lines again.
    step(&ctx, &mut doc, vec![typed(">")]);
    assert_eq!(doc.slice(0, doc.len()), "        a\n        b\nc\n");
}

/// `<` is the other direction, and it takes the widest blank run that fits one level: two spaces
/// with a tab-width of four go entirely.
#[test]
fn shift_comma_dedents_the_lines_the_selection_covers() {
    let ctx = egui::Context::default();
    crate::app::helix_indent::publish(&ctx, Some(std::path::Path::new("one.rs")));
    let mut doc = crate::app::doc::Doc::new("  a\n  b\n".to_owned());
    step(&ctx, &mut doc, vec![typed("vj")]);
    step(&ctx, &mut doc, vec![typed("<")]);
    assert_eq!(doc.slice(0, doc.len()), "a\nb\n");
}

/// Escape abandons the query: the row closes and the document is left where it was.
#[test]
fn escape_closes_the_prompt_without_searching() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("one two one\n".to_owned());
    step(&ctx, &mut doc, vec![typed("/")]);
    step(&ctx, &mut doc, vec![typed("two")]);
    step(
        &ctx,
        &mut doc,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert_eq!(crate::app::helix_gate::prompt_line(&ctx), None);
    assert_eq!(doc.selection(), None, "nothing was selected");
    assert_eq!(doc.caret(), 0, "and the cursor stayed put");
}

/// `?` is the same prompt searching backwards, and `N` runs the last search the other way round:
/// measured on hx, `/one` then `N` goes back to the first `one`, and `?one` from the start wraps
/// to the last one and says so.
#[test]
fn question_searches_backwards_and_capital_n_reverses() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("one two one\n".to_owned());
    step(&ctx, &mut doc, vec![typed("/")]);
    step(&ctx, &mut doc, vec![typed("one")]);
    step(&ctx, &mut doc, vec![enter()]);
    assert_eq!(doc.selection(), Some((8, 11)), "the second `one`");
    step(&ctx, &mut doc, vec![typed("N")]);
    assert_eq!(doc.selection(), Some((0, 3)), "the other way round finds the first one");

    let mut doc = crate::app::doc::Doc::new("one two one\n".to_owned());
    step(&ctx, &mut doc, vec![typed("?")]);
    step(&ctx, &mut doc, vec![typed("one")]);
    step(&ctx, &mut doc, vec![enter()]);
    assert_eq!(doc.selection(), Some((8, 11)), "backwards from the start wraps to the last one");
    assert_eq!(
        crate::app::helix_gate::prompt_line(&ctx).as_deref(),
        Some("Wrapped around document")
    );
}

/// `m` starts hx's match mode and `s` is the verb that surrounds: the row shows the keys as they
/// are typed, and the pair lands on the character the cursor sat on — hx reads `ms(` on `abc` as
/// `(a)bc`, with `(a)` selected so a `d` takes the whole pair.
#[test]
fn match_surround_wraps_the_character_under_the_cursor() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("abc\n".to_owned());
    step(&ctx, &mut doc, vec![typed("m")]);
    assert_eq!(crate::app::helix_gate::prompt_line(&ctx).as_deref(), Some("m"));
    step(&ctx, &mut doc, vec![typed("s")]);
    assert_eq!(crate::app::helix_gate::prompt_line(&ctx).as_deref(), Some("ms"));
    step(&ctx, &mut doc, vec![typed("(")]);
    assert_eq!(doc.slice(0, doc.len()), "(a)bc\n");
    assert_eq!(doc.selection(), Some((0, 3)), "the pair is what `d` would take");
    assert_eq!(crate::app::helix_gate::prompt_line(&ctx), None, "the prompt closed");
}

/// A character that is not a verb closes match mode without editing anything, the way hx drops a
/// prefix it does not know.
#[test]
fn a_key_that_is_not_a_verb_leaves_the_text_alone() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("abc\n".to_owned());
    step(&ctx, &mut doc, vec![typed("m")]);
    step(&ctx, &mut doc, vec![typed("x")]);
    assert_eq!(doc.slice(0, doc.len()), "abc\n");
    assert_eq!(crate::app::helix_gate::prompt_line(&ctx), None);
}

/// `"a` sends the yank to register `a` and leaves the unnamed buffer alone; `"ap` reads it back.
/// hx keeps the two apart: measured `w "ay p` on `one two three` leaves the text alone (the
/// unnamed register stayed empty) while `w "ay "ap` gives `one one two three`.
#[test]
fn a_register_keeps_the_yank_it_was_given() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());
    step(&ctx, &mut doc, vec![typed("w")]);
    step(&ctx, &mut doc, vec![typed("\"")]);
    step(&ctx, &mut doc, vec![typed("a")]);
    step(&ctx, &mut doc, vec![typed("y")]);
    let registers = crate::app::helix_register::read_state(&ctx);
    let id = crate::app::helix_run::state_id();
    let helix = ctx.data(|data| data.get_temp::<crate::app::helix::Helix>(id).unwrap_or_default());
    assert_eq!(registers.read('a', &doc, &helix).as_deref(), Some("one "));

    // A plain `p` reads the unnamed register, which the named yank never filled.
    step(&ctx, &mut doc, vec![typed("p")]);
    assert_eq!(doc.slice(0, doc.len()), "one two three\n");

    // `"ap` reads the register instead.
    step(&ctx, &mut doc, vec![typed("\"")]);
    step(&ctx, &mut doc, vec![typed("a")]);
    step(&ctx, &mut doc, vec![typed("p")]);
    assert_eq!(doc.slice(0, doc.len()), "one one two three\n");
}

/// `_` is the black hole: a yank into it is dropped, so the paste that follows has nothing to add.
#[test]
fn the_black_hole_throws_the_yank_away() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());
    step(&ctx, &mut doc, vec![typed("w")]);
    step(&ctx, &mut doc, vec![typed("\"")]);
    step(&ctx, &mut doc, vec![typed("_")]);
    step(&ctx, &mut doc, vec![typed("y")]);
    assert_eq!(doc.selection(), Some((0, 4)), "the word is still selected");
    step(&ctx, &mut doc, vec![typed("p")]);
    assert_eq!(doc.slice(0, doc.len()), "one two three\n");
}

/// While `"` waits for its name hx shows its "Select register" card, and the prompt row repeats
/// the `"` the way it repeats `m` and `2g`.
#[test]
fn the_register_card_lists_what_the_registers_hold() {
    let ctx = egui::Context::default();
    let mut doc = crate::app::doc::Doc::new("one two three\n".to_owned());
    step(&ctx, &mut doc, vec![typed("\"")]);
    assert_eq!(crate::app::helix_gate::prompt_line(&ctx).as_deref(), Some("\""));
    step(&ctx, &mut doc, vec![typed("a")]);
    step(&ctx, &mut doc, vec![typed("w")]);
    step(&ctx, &mut doc, vec![typed("\"")]);
    step(&ctx, &mut doc, vec![typed("a")]);
    step(&ctx, &mut doc, vec![typed("y")]);
    step(&ctx, &mut doc, vec![typed("\"")]);

    // The card lives in an `egui::Area`, which paints into its own layer, so the layer's shapes
    // show up on the frame after the one that first lays it out.
    let _ = crate::test_frame::run(&ctx, input(Vec::new()), |ui| {
        crate::app::helix_register::show(ui.ctx());
    });
    let output = crate::test_frame::run(&ctx, input(Vec::new()), |ui| {
        crate::app::helix_register::show(ui.ctx());
    });
    let words = texts(&output);
    assert!(
        words.iter().any(|word| word == "Select register"),
        "the card is missing its title: {words:?}"
    );
    assert!(
        words.iter().any(|word| word == "one "),
        "the register's first line is not in the card: {words:?}"
    );
}
