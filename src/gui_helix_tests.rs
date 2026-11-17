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

fn ctrl(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::CTRL,
    }
}

fn alt(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::ALT,
    }
}

/// The translator's live range, which is what the block caret is drawn from.
fn helix_state(ctx: &egui::Context) -> crate::app::helix::Range {
    let id = crate::app::helix_run::state_id();
    ctx.data(|data| data.get_temp::<crate::app::helix::Helix>(id).unwrap_or_default()).range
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

#[test]
fn control_d_pages_the_cursor_down_and_control_u_brings_it_back() {
    let ctx = egui::Context::default();
    let text: String = (0..40).map(|row| format!("l{row:02}\n")).collect();
    let mut app = app_with(&text);
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![ctrl(egui::Key::D)]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    let half = doc.line_col(doc.caret()).0;
    assert!(half > 1, "`C-d` moved down by half a page, landed on row {half}");
    assert_eq!(doc.selection(), None, "a page is a move, not a selection");
    frame(&ctx, &mut app, vec![ctrl(egui::Key::U)]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.line_col(doc.caret()).0, 0, "`C-u` comes back up");
    frame(&ctx, &mut app, vec![ctrl(egui::Key::F)]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert!(doc.line_col(doc.caret()).0 >= half, "`C-f` pages at least as far as `C-d`");
}

#[test]
fn alt_semicolon_flips_the_selection_so_collapse_ends_where_hx_ends() {
    let ctx = egui::Context::default();
    let mut plain = app_with("one two three\n");
    frame(&ctx, &mut plain, Vec::new());
    frame(&ctx, &mut plain, vec![typed("w")]);
    frame(&ctx, &mut plain, vec![typed(";")]);
    let doc = plain.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.caret(), 3, "hx's `w ;` collapses onto the blank of `one two`");

    // hx measured `w A-; ;` at column 1: the flip swaps anchor and head, so `;` lands on the
    // other end of the word the motion selected.
    let mut flipped = app_with("one two three\n");
    frame(&ctx, &mut flipped, Vec::new());
    frame(&ctx, &mut flipped, vec![typed("w")]);
    let after_w = helix_state(&ctx);
    assert_eq!((after_w.anchor, after_w.head), (0, 4), "`w` selected the word");
    frame(&ctx, &mut flipped, vec![alt(egui::Key::Semicolon)]);
    let after_flip = helix_state(&ctx);
    assert_eq!((after_flip.anchor, after_flip.head), (4, 0), "`A-;` swapped the ends");
    frame(&ctx, &mut flipped, vec![typed(";")]);
    let doc = flipped.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.caret(), 0, "the flipped range collapses at its head");
}

#[test]
fn alt_comma_drops_the_primary_so_d_acts_at_the_two_left() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("C")]);
    frame(&ctx, &mut app, vec![typed("C")]);
    assert_eq!(crate::app::helix_run::selection_count(&ctx), 3, "three cursors");

    frame(&ctx, &mut app, vec![alt(egui::Key::Comma)]);
    assert_eq!(crate::app::helix_run::selection_count(&ctx), 2, "`A-,` dropped the primary");
    frame(&ctx, &mut app, vec![typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    // hx's `C C A-,` keeps the first two lines' cursors, so `d` takes one character from each.
    assert_eq!(doc.text(), "ne\nwo\nthree\n");
}
