//! The ordinary keys, driven through the real viewer.
//!
//! The unit tests in `helix_tests.rs` cover the translator; these cover the path a window uses
//! (`viewer_input::keyboard` -> `helix_run::keys` -> `helix_apply`), which is where a key can
//! quietly stop reaching the translator altogether. In hx's normal mode the cursor is a
//! zero-width range, so a plain move leaves no selection behind — the block is drawn, not
//! selected.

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
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    let _ = crate::test_frame::run(ctx, input, |ui| app.viewer_body(ui, true));
}

fn typed(text: &str) -> Event {
    Event::Text(text.to_owned())
}

fn enter() -> Event {
    Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}

fn alt_k() -> Event {
    Event::Key {
        key: egui::Key::K,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::ALT,
    }
}

#[test]
fn h_and_l_move_the_cursor_one_character() {
    let ctx = egui::Context::default();
    let mut app = app_with("abcdef\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("l"), typed("l")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.caret(), 2, "two moves right");
    assert_eq!(doc.selection(), None, "a move collapses, as in hx");
    assert_eq!(doc.text(), "abcdef\n", "moving never types");
    frame(&ctx, &mut app, vec![typed("h")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.caret(), 1, "one move back");
}

#[test]
fn w_selects_the_word_and_semicolon_collapses() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("w")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.selection(), Some((0, 6)), "w takes the word and the blank after it");
    frame(&ctx, &mut app, vec![typed(";")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.selection(), None, "; drops back to a cursor");
    assert_eq!(doc.caret(), 5, "and it lands on the cursor, which is the blank");
}

#[test]
fn d_after_w_deletes_the_word_but_not_the_space() {
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("w"), typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "beta\n", "the unit `w` takes is the word and the blank after it");
}

#[test]
fn j_and_k_walk_the_cursor_down_and_up() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("j")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.line_col(doc.caret()).0, 1, "j moves down a line");
    frame(&ctx, &mut app, vec![typed("k")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.line_col(doc.caret()).0, 0, "k comes back up");
}

#[test]
fn shift_g_reaches_the_last_line() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("G")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    let row = doc.line_col(doc.caret()).0;
    assert!(row >= 3, "G lands on the last line, got row {row}");
}

fn app_with_two(text: &str) -> crate::App {
    let mut app = app_with(text);
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new(String::from("other\n"))),
            saved: crate::Snapshot::of("other\n", false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app
}

#[test]
fn g_n_and_g_p_walk_the_buffers() {
    let ctx = egui::Context::default();
    let mut app = app_with_two("one\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("g"), typed("n")]);
    assert_eq!(app.active, 1, "`gn` moves to the next buffer");
    frame(&ctx, &mut app, vec![typed("g"), typed("p")]);
    assert_eq!(app.active, 0, "`gp` moves back");
    frame(&ctx, &mut app, vec![typed("g"), typed("p")]);
    assert_eq!(app.active, 1, "the ring wraps, as hx's does");
}

#[test]
fn c_copies_the_cursor_and_d_acts_at_both() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("C")]);
    assert_eq!(
        crate::app::helix_run::selection_count(&ctx),
        2,
        "`C` put a second cursor on the next line"
    );
    frame(&ctx, &mut app, vec![typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "ne\nwo\nthree\n", "`d` ran at both cursors");
}

#[test]
fn s_selects_every_match_and_d_acts_at_each() {
    let ctx = egui::Context::default();
    let mut app = app_with("a b a b\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("%")]);
    frame(&ctx, &mut app, vec![typed("s")]);
    frame(&ctx, &mut app, vec![typed("a")]);
    assert_eq!(
        crate::app::helix_gate::prompt_line(&ctx).as_deref(),
        Some("select:a"),
        "the pattern is typed on the prompt row"
    );
    frame(&ctx, &mut app, vec![enter()]);
    assert_eq!(crate::app::helix_run::selection_count(&ctx), 2, "both `a`s became selections");
    frame(&ctx, &mut app, vec![typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), " b  b\n", "`d` ran at each selection");
}

#[test]
fn keep_filters_the_selections_by_their_own_text() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("C"), typed("C")]);
    assert_eq!(crate::app::helix_run::selection_count(&ctx), 3, "three cursors");
    frame(&ctx, &mut app, vec![typed("K")]);
    frame(&ctx, &mut app, vec![typed("t")]);
    frame(&ctx, &mut app, vec![enter()]);
    assert_eq!(
        crate::app::helix_run::selection_count(&ctx),
        2,
        "the two `t`s stayed, the `o` went"
    );
    frame(&ctx, &mut app, vec![typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "one\nwo\nhree\n", "`d` ran at the two kept selections");
}

#[test]
fn remove_drops_the_selections_the_pattern_matches() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("C"), typed("C")]);
    frame(&ctx, &mut app, vec![alt_k()]);
    assert_eq!(
        crate::app::helix_gate::prompt_line(&ctx).as_deref(),
        Some("remove:"),
        "`Alt-K` asks the same question the other way round"
    );
    frame(&ctx, &mut app, vec![typed("t")]);
    frame(&ctx, &mut app, vec![enter()]);
    assert_eq!(crate::app::helix_run::selection_count(&ctx), 1, "only the `o` is left");
    frame(&ctx, &mut app, vec![typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "ne\ntwo\nthree\n", "`d` ran at the one selection left");
}

#[test]
fn split_gives_one_selection_per_line() {
    let ctx = egui::Context::default();
    let mut app = app_with("aa\nbb\ncc\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("%")]);
    frame(&ctx, &mut app, vec![typed("S")]);
    assert_eq!(
        crate::app::helix_gate::prompt_line(&ctx).as_deref(),
        Some("split:"),
        "`S` asks for a pattern, like hx's `split_selection`"
    );
    // hx's pattern here is a regex, and an empty one is a no-op: `\n` is what splits the lines.
    frame(&ctx, &mut app, vec![typed("\\n")]);
    frame(&ctx, &mut app, vec![enter()]);
    assert_eq!(crate::app::helix_run::selection_count(&ctx), 3, "one per line");
    frame(&ctx, &mut app, vec![typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "\n\n\n", "each line's text went, the newlines stayed");
}

#[test]
fn a_paste_from_the_count_register_gives_each_selection_one_value() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("C")]);
    frame(&ctx, &mut app, vec![typed("C")]);
    assert_eq!(crate::app::helix_run::selection_count(&ctx), 3, "three cursors");
    frame(&ctx, &mut app, vec![typed("\"")]);
    frame(&ctx, &mut app, vec![typed("#")]);
    frame(&ctx, &mut app, vec![typed("p")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    // hx pastes 1, 2 and 3 after the three cursors: `C C "#p` leaves `o1ne\nt2wo\nt3hree`.
    assert_eq!(doc.text(), "o1ne\nt2wo\nt3hree\n");
}

/// A real keyboard sends a bracket twice: the key event and the text. The control channel can only
/// send the text, so the key half of a bracket pair needs this shape to be covered at all.
fn bracket() -> Vec<Event> {
    vec![
        Event::Key {
            key: egui::Key::OpenBracket,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        },
        typed("["),
    ]
}

/// Every key gets its own frame, and the burst queue is drained in between, so the test drives the
/// same one-press-at-a-time sequence hx resolves.
fn press(ctx: &egui::Context, app: &mut crate::App, keys: &str) {
    for ch in keys.chars() {
        frame(ctx, app, vec![typed(&ch.to_string())]);
        for _ in 0..3 {
            frame(ctx, app, Vec::new());
        }
    }
}

#[test]
fn mi_takes_the_inside_and_ma_the_brackets_themselves() {
    let ctx = egui::Context::default();
    let mut app = app_with("[abc]\n");
    frame(&ctx, &mut app, Vec::new());
    press(&ctx, &mut app, "ll");
    press(&ctx, &mut app, "mi");
    frame(&ctx, &mut app, bracket());
    press(&ctx, &mut app, "d");
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "[]\n", "`mi[` selected the inside, not the brackets");

    let mut app = app_with("[abc]\n");
    frame(&ctx, &mut app, Vec::new());
    press(&ctx, &mut app, "ll");
    press(&ctx, &mut app, "ma");
    frame(&ctx, &mut app, bracket());
    press(&ctx, &mut app, "d");
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "\n", "`ma[` selected the pair itself");
}

#[test]
fn a_burst_of_keys_resolves_one_press_per_frame() {
    let ctx = egui::Context::default();
    let mut app = app_with("[abc]\n");
    frame(&ctx, &mut app, Vec::new());
    press(&ctx, &mut app, "ll");
    // `m` and `i` in ONE frame: the `i` must wait for match mode's verb, not become insert.
    frame(&ctx, &mut app, vec![typed("m"), typed("i")]);
    for _ in 0..3 {
        frame(&ctx, &mut app, Vec::new());
    }
    assert_eq!(
        crate::app::helix_run::current_mode(&ctx),
        crate::app::helix::Mode::Normal,
        "a fast `mi` does not enter insert mode"
    );
    assert_eq!(crate::app::helix_match::pending(&ctx), Some("mi"), "match mode got its verb");
    frame(&ctx, &mut app, bracket());
    for _ in 0..3 {
        frame(&ctx, &mut app, Vec::new());
    }
    press(&ctx, &mut app, "d");
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "[]\n", "the burst selected the inside like the slow keys did");
}

#[test]
fn ms_takes_a_quote_instead_of_naming_a_register() {
    // hx measured: `abc` with `ms"` gives `"a"bc`, i.e. the quote wraps the character under the
    // cursor. The register prompt used to take the key first, so `ms"` opened register selection
    // and the surround never happened.
    let ctx = egui::Context::default();
    let mut app = app_with("abc\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("m")]);
    frame(&ctx, &mut app, vec![typed("s")]);
    frame(&ctx, &mut app, vec![typed("\"")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "\"a\"bc\n", "the quote wraps, it does not name a register");
}
