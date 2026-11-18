//! The Ctrl- and Alt- chords, driven through the real viewer.
//!
//! `helix_chords_tests.rs` checks the key map; these check that a chord reaches it from a window
//! and that the verb it names changes what hx changes. The expected text of each test is a row
//! measured against hx 25.07.1 through a pty (see `docs/helix-parity.md`).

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

fn alt_shift(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::ALT.plus(egui::Modifiers::SHIFT),
    }
}

/// Where the document's caret sits, which is what the view draws the block around.
fn caret(app: &crate::App) -> usize {
    app.state[0].edit.editor.as_ref().expect("an editor").caret()
}

/// The translator's live range, which is what the block caret is drawn from.
fn helix_state(ctx: &egui::Context) -> crate::app::helix::Range {
    let id = crate::app::helix_run::state_id();
    ctx.data(|data| data.get_temp::<crate::app::helix::Helix>(id).unwrap_or_default()).range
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

#[test]
fn alt_backtick_makes_the_selection_uppercase() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("x")]);
    frame(&ctx, &mut app, vec![alt(egui::Key::Backtick)]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    // hx's `x Alt-`` uppercases the line the selection covers.
    assert_eq!(doc.text(), "ONE\ntwo\n");
}

#[test]
fn alt_j_joins_the_lines_the_selection_covers() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("x"), typed("j")]);
    frame(&ctx, &mut app, vec![alt(egui::Key::J)]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    // hx's `x j A-J` on three lines leaves the second and third joined with one space.
    assert_eq!(doc.text(), "one\ntwo three\n");
}

#[test]
fn alt_d_deletes_without_taking_the_text() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("x")]);
    frame(&ctx, &mut app, vec![alt(egui::Key::D)]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "two\nthree\n", "the line went, as with `d`");
    // Nothing went into the register, so a paste has nothing to write: hx's `x Alt-d p`.
    frame(&ctx, &mut app, vec![typed("p")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.text(), "two\nthree\n", "`Alt-d` took no text");
}

#[test]
fn alt_shift_c_copies_the_selection_onto_the_line_above() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("j")]);
    frame(&ctx, &mut app, vec![alt_shift(egui::Key::C)]);
    assert_eq!(crate::app::helix_run::selection_count(&ctx), 2, "a copy went up a line");
    frame(&ctx, &mut app, vec![typed("d")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    // hx's `j A-C d` deletes at both cursors: "ne\nwo\nthree".
    assert_eq!(doc.text(), "ne\nwo\nthree\n");
}

#[test]
fn alt_star_fills_the_search_register_from_the_selection() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two one two\n");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![typed("w")]);
    frame(&ctx, &mut app, vec![alt_shift(egui::Key::Num8)]);
    let state = crate::app::helix_run::search_state(&ctx);
    let search = state.search.expect("`Alt-*` leaves a query behind");
    assert_eq!(search.query, "one ", "the escaped selection text became the pattern");
    assert_eq!(
        state.message.as_deref(),
        Some("register '/' set to 'one '"),
        "hx says so on the status line"
    );
    // And `n` replays it: the second `one ` is at 8..12.
    frame(&ctx, &mut app, vec![typed("n")]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.selection(), Some((8, 12)), "`n` found the next one");
}

#[test]
fn control_o_goes_back_to_where_a_jump_started_and_control_i_forward_again() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    // `2G` jumps to the second line; hx's `goto_line_impl` is one of the three keys that push.
    frame(&ctx, &mut app, vec![typed("2G")]);
    assert_eq!(caret(&app), 4, "`2G` landed on the second line");
    frame(&ctx, &mut app, vec![ctrl(egui::Key::O)]);
    assert_eq!(caret(&app), 0, "`Ctrl-o` came back to where the jump started");
    frame(&ctx, &mut app, vec![ctrl(egui::Key::I)]);
    assert_eq!(caret(&app), 4, "`Ctrl-i` went forward again");
}

#[test]
fn control_c_comments_the_line_the_selection_covers() {
    let path = std::env::temp_dir().join("just-open-comment-chord.rs");
    std::fs::write(&path, "one\ntwo\n").expect("a temp file");
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::open(&path).expect("a document"));
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new("one\ntwo\n".to_owned())),
            saved: crate::Snapshot::of("one\ntwo\n", false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app.settings.key_mode = crate::settings::KeyMode::Helix;
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, Vec::new());
    // `x` takes the whole first line, which is what `C-c` comments.
    frame(&ctx, &mut app, vec![typed("x")]);
    frame(&ctx, &mut app, vec![ctrl(egui::Key::C)]);
    let doc = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(doc.bytes_in(0, doc.len()), "// one\ntwo\n", "the line is commented out");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_macro_records_and_replays_through_the_window() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\n");
    frame(&ctx, &mut app, Vec::new());
    // `Q` names a recording, `a` is the name, `w` is recorded and run, `Q` stores it.
    frame(&ctx, &mut app, vec![typed("QawQ")]);
    assert_eq!(caret(&app), 4, "the recorded key ran while recording");
    // `q` names the macro to play back.
    frame(&ctx, &mut app, vec![typed("qa")]);
    assert_eq!(caret(&app), 8, "the recorded `w` ran a second time");
}

#[test]
fn space_y_puts_the_selection_on_the_clipboard() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two\n");
    frame(&ctx, &mut app, Vec::new());
    // `x` selects the first line; `Space y` copies what it covers.
    frame(&ctx, &mut app, vec![typed("x")]);
    frame(&ctx, &mut app, vec![typed(" ")]);
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events: vec![typed("y")],
        ..Default::default()
    };
    let out = crate::test_frame::run(&ctx, input, |ui| app.viewer_body(ui, true));
    let copied = out.platform_output.commands.iter().find_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    assert_eq!(copied.as_deref(), Some("one two\n"), "the clipboard holds the line");
}

#[test]
fn a_control_caller_can_type_for_the_window() {
    // The MCP `keys` tool and `--cmd keys` feed one event per frame through `control_keys::feed`,
    // so the chords the desktop tools cannot inject (`4C`, `&`, `(`, `)` and upper case) are
    // reachable from a script.
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\nfour\nfive\n");
    let spec = "x4C";
    let queued = crate::app::control_keys::parse(spec).expect("the spec parses");
    app.pending_keys = queued;
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
            ..Default::default()
        };
        let _ = crate::test_frame::run(&ctx, input, |ui| {
            crate::app::control_keys::feed(&mut app, ui.ctx());
            app.viewer_body(ui, true);
        });
    }
    assert!(app.pending_keys.is_empty(), "every key was typed");
    assert_eq!(
        crate::app::helix_multi::others(&ctx).len(),
        4,
        "`x` selected a line and `4C` copied it onto four lines below"
    );
}

#[test]
fn a_control_caller_key_reaches_the_translator() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\n");
    app.pending_keys = crate::app::control_keys::parse("w").expect("the spec parses");
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        ..Default::default()
    };
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        crate::app::control_keys::feed(&mut app, ui.ctx());
        app.viewer_body(ui, true);
    });
    let state = app.state[0].edit.editor.as_ref().expect("an editor");
    assert_eq!(state.selection(), Some((0, 4)), "`w` covered the first word");
}
