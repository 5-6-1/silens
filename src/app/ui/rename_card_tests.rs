//! Renaming in place: a real field inside the active tab chip, not a floating dialog.

use egui::{Event, Key, Modifiers};

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, 800.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn key(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

fn text(text: &str) -> Event {
    Event::Text(text.to_owned())
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join("silens-tests").join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    dir
}

fn app_with(name: &str, file: &str, body: &str) -> (crate::App, std::path::PathBuf) {
    let dir = scratch(name);
    let path = dir.join(file);
    std::fs::write(&path, body).expect("a file");
    let mut app = crate::App::new();
    app.open(path.clone());
    app.active = 0;
    app.begin_rename(0);
    (app, dir)
}

fn field_id(index: usize) -> egui::Id {
    egui::Id::unique(("tab-rename-field", index))
}

fn strings(output: &egui::FullOutput) -> Vec<String> {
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

/// The name is edited in the chip itself by a focused field that paints its text.
#[test]
fn the_tab_holds_a_focused_visible_field_not_a_modal() {
    let (mut app, _dir) = app_with("inline-focus", "note.txt", "body\n");
    let ctx = egui::Context::default();
    let output = frame(&ctx, &mut app, vec![]);
    assert!(ctx.memory(|memory| memory.has_focus(field_id(0))), "the inline field has the keys");
    let painted = strings(&output);
    assert!(
        painted.iter().any(|text| text == "note"),
        "the live field paints the name: {painted:?}"
    );
    assert!(
        !painted.iter().any(|text| text.as_str() == crate::i18n::t("rename")),
        "no dialog title"
    );
    assert!(
        !painted.iter().any(|text| text.as_str() == crate::i18n::t("rename-enter")),
        "no dialog button"
    );
    assert!(app.renaming.is_some());
}

/// The old stem starts selected, so typing replaces it at once, then editing continues normally.
#[test]
fn typing_replaces_the_selected_stem_then_edits_it() {
    let (mut app, _dir) = app_with("inline-typing", "old.txt", "body\n");
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    frame(&ctx, &mut app, vec![text("n")]);
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some("n"));
    frame(&ctx, &mut app, vec![text("ew"), key(Key::Backspace), text("w")]);
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some("new"));
}

/// Enter commits the field, moves the file and keeps the old extension when none was typed.
#[test]
fn enter_commits_an_inline_rename_and_does_not_touch_the_document() {
    let (mut app, dir) = app_with("inline-enter", "old.txt", "body\n");
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    frame(&ctx, &mut app, vec![text("renamed"), key(Key::Enter)]);
    assert!(app.renaming.is_none(), "the field closes after Enter");
    assert_eq!(app.tabs[0].name(), "renamed.txt", "the new stem keeps the suffix");
    assert!(!dir.join("old.txt").exists());
    assert!(dir.join("renamed.txt").exists(), "the disk name moved too");
    assert_eq!(
        app.state[0].edit.editor.as_ref().expect("an editor").text(),
        "body\n",
        "the rename text never reached the document"
    );
}

/// Escape withdraws the edit: the tab and the disk keep their old name.
#[test]
fn escape_cancels_an_inline_rename() {
    let (mut app, dir) = app_with("inline-escape", "old.txt", "body\n");
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    frame(&ctx, &mut app, vec![text("new")]);
    frame(&ctx, &mut app, vec![key(Key::Escape)]);
    assert!(app.renaming.is_none(), "Escape closes the field");
    assert_eq!(app.tabs[0].name(), "old.txt");
    assert!(dir.join("old.txt").exists());
    assert!(!dir.join("new.txt").exists());
    assert_eq!(app.state[0].edit.editor.as_ref().expect("an editor").text(), "body\n");
}

/// Backspace edits the real field; an empty Enter does not rename and keeps the field focused.
#[test]
fn backspace_clears_the_selection_and_empty_enter_stays_in_the_field() {
    let (mut app, _dir) = app_with("inline-backspace", "old.txt", "body\n");
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    frame(&ctx, &mut app, vec![key(Key::Backspace)]);
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some(""));
    frame(&ctx, &mut app, vec![key(Key::Enter)]);
    assert!(app.renaming.is_some(), "an empty name is not committed");
    assert_eq!(app.tabs[0].name(), "old.txt");
    frame(&ctx, &mut app, vec![text("draft")]);
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some("draft"));
    frame(&ctx, &mut app, vec![key(Key::Enter)]);
    assert_eq!(app.tabs[0].name(), "draft.txt");
}

/// A typed dot replaces the old suffix rather than appending it a second time.
#[test]
fn a_typed_extension_is_the_one_that_is_used() {
    let (mut app, dir) = app_with("inline-extension", "note.md", "body\n");
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    frame(&ctx, &mut app, vec![text("memo.txt"), key(Key::Enter)]);
    assert_eq!(app.tabs[0].name(), "memo.txt");
    assert!(dir.join("memo.txt").exists());
    assert!(!dir.join("memo.txt.md").exists());
}
