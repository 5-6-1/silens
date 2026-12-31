//! The plain editor's Ctrl table against helix mode, driven through the real viewer.
//!
//! The platform rewrites `Ctrl-x`/`Ctrl-c` into `Event::Cut`/`Event::Copy` before any code sees a
//! key: egui-winit's `is_cut_command` asks for Ctrl with *no* shift, so a plain `Ctrl-x` arrives
//! as a clipboard event and never as `Key::X` — which is why the chord looked dead in a window
//! while `Ctrl-Shift-X` stepped the number. In helix mode the clipboard event means what hx means
//! by the chord, and the classic Ctrl table does not fire at all; in the plain editor both keep
//! their old meaning.

use egui::{Event, Pos2, Rect, vec2};

fn app_with(text: &str, key_mode: crate::settings::KeyMode) -> crate::App {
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
    app.settings.key_mode = key_mode;
    // An editable document: the shortcuts only mean something where typing does.
    app.mode = crate::configure::Mode::Edit;
    app
}

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) {
    frame_with(ctx, app, events, egui::Modifiers::NONE);
}

/// The Ctrl table reads `input.modifiers`, not the per-event copy, and egui learns that from
/// `Event::ModifiersChanged` — the event the platform sends before a chord. A test that only
/// pushes the key event measures a keyboard with nothing held down.
fn frame_with(
    ctx: &egui::Context, app: &mut crate::App, mut events: Vec<Event>, modifiers: egui::Modifiers,
) {
    if modifiers != egui::Modifiers::NONE {
        events.insert(0, Event::ModifiersChanged(modifiers));
    }
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
        events,
        ..Default::default()
    };
    // The same order a real frame takes: the shortcut table first, then the text surface.
    let _ = crate::test_frame::run(ctx, input, |ui| {
        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        app.handle_keys(ui.ctx(), &facts);
        app.viewer_body(ui, true);
    });
}

/// What the platform has held down for a Ctrl chord on this machine: egui-winit sets
/// `command = ctrl` off macOS, and the app's shortcut table tests `command`.
fn command_modifiers() -> egui::Modifiers {
    egui::Modifiers::CTRL.plus(egui::Modifiers::COMMAND)
}

fn ctrl(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: command_modifiers(),
    }
}

fn text(app: &crate::App) -> String {
    app.state[0].edit.editor.as_ref().expect("an editor").text().into_owned()
}

/// One key as the platform sends it: no modifiers held, pressed once.
fn key(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// hx steps the digit under the cursor down; the platform delivers that chord as `Event::Cut`.
#[test]
fn a_cut_event_steps_the_number_down_where_hx_steps_it() {
    let ctx = egui::Context::default();
    let mut app = app_with("1) one\n", crate::settings::KeyMode::Helix);
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![Event::Cut]);
    assert_eq!(text(&app), "0) one\n", "a cut event did not step the number down");
}

/// The same event is the plain editor's cut, which leaves a point selection alone.
#[test]
fn a_cut_event_still_cuts_in_the_plain_editor() {
    let ctx = egui::Context::default();
    let mut app = app_with("1) one\n", crate::settings::KeyMode::Normal);
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![Event::Cut]);
    assert_eq!(text(&app), "1) one\n", "the plain editor changed the text on a cut");
}

/// `Ctrl-F` pages in hx and opens the find bar in the plain editor; the two must not both fire.
#[test]
fn the_ctrl_table_does_not_shadow_hx() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\n", crate::settings::KeyMode::Helix);
    frame(&ctx, &mut app, Vec::new());
    frame_with(&ctx, &mut app, vec![ctrl(egui::Key::F)], command_modifiers());
    assert!(!app.find.open, "Ctrl-F opened the find bar in helix mode");

    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\n", crate::settings::KeyMode::Normal);
    frame(&ctx, &mut app, Vec::new());
    frame_with(&ctx, &mut app, vec![ctrl(egui::Key::F)], command_modifiers());
    assert!(app.find.open, "Ctrl-F no longer opens the find bar in the plain editor");
}

/// `Ctrl-S` in helix mode is hx's `save_selection`, and nothing else: hx spells saving on `:w`,
/// so the file must stay untouched. (The window's save used to run on this chord as well.)
#[test]
fn control_s_is_hx_save_selection_and_not_a_save() {
    // The tab is a `.txt`, so the plain configuration owns the frame and helix mode is live:
    // a Markdown tab draws its page instead, and the plain chord reader never runs.
    let path = std::env::temp_dir().join("silens-shortcut-save.txt");
    std::fs::write(&path, "one\ntwo\n").expect("a temp file");
    let ctx = egui::Context::default();
    let mut app = app_with("one two", crate::settings::KeyMode::Helix);
    app.tabs[0] = crate::Document::open(&path).expect("a document");
    frame(&ctx, &mut app, Vec::new());
    for ch in ["i", "Z"] {
        frame(&ctx, &mut app, vec![Event::Text(ch.to_owned())]);
    }
    frame(&ctx, &mut app, vec![key(egui::Key::Escape)]);
    assert!(app.state[0].edit.dirty, "the insert left the tab dirty");
    frame_with(&ctx, &mut app, vec![ctrl(egui::Key::S)], command_modifiers());
    assert!(app.state[0].edit.dirty, "`Ctrl-s` saved the file; hx spells that `:w`");
    let written = std::fs::read_to_string(&path).expect("the file is still readable");
    assert_eq!(written, "one\ntwo\n", "the chord wrote to the disk");
}

/// `Ctrl-Z` is not in hx's keymap (undo is `u`), so in helix mode it must do nothing at all. It
/// used to fall through to the window's undo, which is how a helix user found `C-z` undoing.
#[test]
fn control_z_does_not_undo_in_helix_mode() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\n", crate::settings::KeyMode::Helix);
    for ch in ["i", "X", "Y"] {
        frame(&ctx, &mut app, vec![Event::Text(ch.to_owned())]);
    }
    frame(&ctx, &mut app, vec![key(egui::Key::Escape)]);
    assert_eq!(text(&app), "XYone\n", "the typing landed");
    frame_with(&ctx, &mut app, vec![ctrl(egui::Key::Z)], command_modifiers());
    assert_eq!(text(&app), "XYone\n", "`Ctrl-z` undid in helix mode; hx spells that `u`");
    // `u` is the chord that does undo, and it still does.
    frame(&ctx, &mut app, vec![Event::Text("u".to_owned())]);
    assert_eq!(text(&app), "one\n", "`u` no longer undoes");
}

/// `Ctrl-W` closes a tab in the window table and is hx's *window mode*; with no splits to manage
/// here it must do nothing rather than close the reader's file.
#[test]
fn control_w_does_not_close_the_tab_in_helix_mode() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\n", crate::settings::KeyMode::Helix);
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    frame(&ctx, &mut app, Vec::new());
    frame_with(&ctx, &mut app, vec![ctrl(egui::Key::W)], command_modifiers());
    assert_eq!(app.tabs.len(), 2, "`Ctrl-w` closed a tab in helix mode");
}

/// `Ctrl-P`, `Ctrl-O` and `Ctrl-N` are window chords (quick open, open file, new tab). hx has no
/// binding on any of them, so none may fire — `Ctrl-O` used to open a native file dialog, which
/// also froze the control channel while it was up.
#[test]
fn the_window_chords_that_hx_does_not_bind_are_quiet() {
    let ctx = egui::Context::default();
    let mut app = app_with("one\n", crate::settings::KeyMode::Helix);
    frame(&ctx, &mut app, Vec::new());
    frame_with(&ctx, &mut app, vec![ctrl(egui::Key::P)], command_modifiers());
    assert!(app.quick.is_none(), "`Ctrl-p` opened the palette in helix mode");
    frame_with(&ctx, &mut app, vec![ctrl(egui::Key::N)], command_modifiers());
    assert_eq!(app.tabs.len(), 1, "`Ctrl-n` opened a tab in helix mode");
}

/// Tab is hx's while helix keeps the keys: `A` then `Shift-tab` types ONE indent unit. The
/// classic indent-the-line step used to run first, so the line got four spaces *and* the unit —
/// five in front of the text, which is what the reader saw in the release build.
#[test]
fn tab_types_one_unit_in_helix_insert() {
    let ctx = egui::Context::default();
    let mut app = app_with("ab\n", crate::settings::KeyMode::Helix);
    frame(&ctx, &mut app, Vec::new());
    // `A` reaches the translator as text (the control channel types characters), then the key.
    let events = crate::app::control_keys::parse("A S-Tab").expect("the keys parse");
    for event in events {
        frame(&ctx, &mut app, vec![event]);
    }
    assert_eq!(
        text(&app),
        "ab \n",
        "Shift-tab in helix insert must type one unit, not indent the line as well"
    );
}

/// The plain editor keeps the indent-the-line behaviour the reader had before helix mode.
#[test]
fn tab_still_indents_the_line_outside_helix() {
    let ctx = egui::Context::default();
    let mut app = app_with("ab\n", crate::settings::KeyMode::Normal);
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![key(egui::Key::Tab)]);
    assert_eq!(text(&app), "    ab\n", "Tab no longer indents the line in the plain editor");
}

/// Ctrl+B wraps the selection in bold markers and stops there: the chord used to be noticed without
/// being taken, so the page read the same press too and typed a `b` inside the new bold span.
#[test]
fn a_markdown_chord_is_taken_and_not_typed() {
    let ctx = egui::Context::default();
    let mut app = app_with("word", crate::settings::KeyMode::Normal);
    let index = crate::configure::by_name("Markdown").expect("the Markdown configuration");
    app.chose_config(index);
    app.state[0].edit.editor.as_mut().expect("an editor").select_all();
    frame_with(
        &ctx,
        &mut app,
        vec![ctrl(egui::Key::B), Event::Text("b".to_owned())],
        command_modifiers(),
    );
    assert_eq!(text(&app), "**word**", "the selection is bold, and nothing else was typed");
}

/// Ctrl+E belongs to the window: it switches a Markdown tab between source and rendered view.
/// Inline code formatting used to consume this chord before the window could see it.
#[test]
fn ctrl_e_toggles_markdown_mode_and_leaves_the_text_alone() {
    let ctx = egui::Context::default();
    let path = std::env::temp_dir().join("silens-shortcut-ctrl-e.md");
    std::fs::write(&path, "word").expect("a temp file");
    let mut app = app_with("word", crate::settings::KeyMode::Normal);
    app.tabs[0] = crate::Document::open(&path).expect("a Markdown document");
    frame(&ctx, &mut app, Vec::new());
    app.state[0].edit.editor.as_mut().expect("an editor").select_all();
    frame_with(
        &ctx,
        &mut app,
        vec![ctrl(egui::Key::E), Event::Text("e".to_owned())],
        command_modifiers(),
    );
    assert_eq!(text(&app), "word", "switching views must not edit or type");
    assert_eq!(app.mode, crate::configure::Mode::View, "Ctrl+E renders Markdown");
    frame(&ctx, &mut app, Vec::new());
    frame(&ctx, &mut app, vec![ctrl(egui::Key::E)]);
    assert_eq!(app.mode, crate::configure::Mode::Edit, "Ctrl+E returns to editing");
    assert_eq!(text(&app), "word");
}

#[test]
fn one_u_takes_back_the_whole_helix_insert() {
    // B7 said five characters took five presses of `u`. Typed one frame apart, the session is
    // still one step: this guards the grouping that makes `i … Escape` a single change.
    let ctx = egui::Context::default();
    let mut app = app_with("", crate::settings::KeyMode::Helix);
    for ch in ["i", "H", "E", "L", "L", "O"] {
        frame(&ctx, &mut app, vec![Event::Text(ch.to_owned())]);
    }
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
    assert_eq!(text(&app), "HELLO", "the characters were typed");
    frame(&ctx, &mut app, vec![Event::Text("u".to_owned())]);
    assert_eq!(text(&app), "", "one `u` takes the whole session back");
}
