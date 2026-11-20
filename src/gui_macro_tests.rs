//! Macros and the jumplist's own key, driven through the real viewer.
//!
//! `Q` records into the register the `"` prefix names (`@` when there is none) and `q` plays that
//! register back — hx 25.07.1's `record_macro` / `replay_macro` (`helix-term/src/keymap/
//! default.rs:158-159`). `Ctrl-s` is hx's `save_selection`, the key that makes `Ctrl-o` useful
//! without any motion having pushed a jump. The split from `gui_chord_tests.rs` is only the line
//! budget.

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

fn caret(app: &crate::App) -> usize {
    app.state[0].edit.editor.as_ref().expect("an editor").caret()
}

#[test]
fn a_macro_records_and_replays_through_the_window() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three\n");
    frame(&ctx, &mut app, Vec::new());
    // `Q` records at once into the unnamed `@`; `w` is recorded and run; the second `Q` stores it.
    frame(&ctx, &mut app, vec![typed("QwQ")]);
    assert_eq!(caret(&app), 4, "the recorded key ran while recording");
    // `q` plays the unnamed register back.
    frame(&ctx, &mut app, vec![typed("q")]);
    assert_eq!(caret(&app), 8, "the recorded `w` ran a second time");
}

#[test]
fn the_quote_prefix_names_the_macro_register() {
    let ctx = egui::Context::default();
    let mut app = app_with("one two three four\n");
    frame(&ctx, &mut app, Vec::new());
    // `"bQ` records into `b`; `"bq` plays `b` back, and a bare `q` finds nothing in `@`.
    // One key per frame: `"` only reads as a prefix when it arrives on its own.
    for key in ["\"", "b", "Q", "w", "Q"] {
        frame(&ctx, &mut app, vec![typed(key)]);
    }
    assert_eq!(caret(&app), 4);
    frame(&ctx, &mut app, vec![typed("q")]);
    assert_eq!(caret(&app), 4, "the unnamed register holds nothing");
    for key in ["\"", "b", "q"] {
        frame(&ctx, &mut app, vec![typed(key)]);
    }
    assert_eq!(caret(&app), 8, "`\"bq` replayed the named recording");
}

#[test]
fn control_s_saves_the_selection_to_the_jumplist() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    // hx's `C-s` is `save_selection`: whatever the selection covers becomes a jump target.
    frame(&ctx, &mut app, vec![typed("j")]);
    assert_eq!(caret(&app), 4);
    frame(&ctx, &mut app, vec![ctrl(egui::Key::S)]);
    frame(&ctx, &mut app, vec![typed("j")]);
    assert_eq!(caret(&app), 8, "moved on to the third line");
    frame(&ctx, &mut app, vec![ctrl(egui::Key::O)]);
    assert_eq!(caret(&app), 4, "`Ctrl-o` came back to the saved selection");
}

#[test]
fn a_recording_keeps_the_escape_a_list_took() {
    // The completion list takes Escape out of the frame before the translator reads it, so a
    // recording made while a list was up used to lose the key that ends an insert — the replay
    // then stayed in insert mode and the next line's typing ran into the line above.
    let ctx = egui::Context::default();
    let mut app = app_with("alpha beta alphabet\nalpha beta alphabet\n");
    frame(&ctx, &mut app, Vec::new());
    for key in ["Q", "i", "a", "l"] {
        frame(&ctx, &mut app, vec![typed(key)]);
    }
    frame(&ctx, &mut app, vec![ctrl(egui::Key::X)]);
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    frame(&ctx, &mut app, vec![typed("Q")]);
    frame(&ctx, &mut app, vec![typed("j")]);
    frame(&ctx, &mut app, vec![typed("q")]);
    let doc = app.state[0].edit.editor.as_mut().expect("an editor");
    assert_eq!(doc.text().as_ref(), "alalpha beta alphabet\nalalpha beta alphabet\n");
    assert_eq!(
        crate::app::helix_run::current_mode(&ctx),
        crate::app::helix::Mode::Normal,
        "the replay left insert mode where the recording did"
    );
}

// The three below came from gui_chord_tests.rs when this file took over its macro section;
// they stay here so the suite keeps every case it had.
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
