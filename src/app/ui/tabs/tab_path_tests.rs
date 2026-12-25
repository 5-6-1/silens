//! Copying a tab's address: the clipboard text, the two entrances, and the tabs without a path.

use std::path::{Path, PathBuf};

use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};

use super::*;

fn labels(output: &egui::FullOutput) -> Vec<(String, Pos2)> {
    fn gather(shape: &egui::epaint::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                out.push((text.galley.text().to_owned(), text.pos + text.galley.size() * 0.5));
            }
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    gather(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &output.shapes {
        gather(&clipped.shape, &mut out);
    }
    out
}

fn frame(ctx: &egui::Context, app: &mut App, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 900.0))),
        focused: true,
        events,
        ..Default::default()
    };
    crate::test_frame::run(ctx, input, |ui| app.frame_body(ui))
}

fn button(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE }
}

fn click(
    ctx: &egui::Context, app: &mut App, pos: Pos2, button_kind: PointerButton,
) -> Vec<egui::OutputCommand> {
    let _ = frame(ctx, app, Vec::new());
    let out = frame(
        ctx,
        app,
        vec![
            Event::PointerMoved(pos),
            button(pos, button_kind, true),
            button(pos, button_kind, false),
        ],
    );
    out.platform_output.commands
}

fn copied(commands: &[egui::OutputCommand]) -> Option<String> {
    commands.iter().find_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    })
}

fn centre_label(ctx: &egui::Context, app: &mut App, wanted: &str) -> Pos2 {
    let _ = frame(ctx, app, Vec::new());
    let out = frame(ctx, app, Vec::new());
    labels(&out)
        .into_iter()
        .find(|(text, _)| text == wanted)
        .unwrap_or_else(|| panic!("missing {wanted:?}: {:?}", labels(&out)))
        .1
}

fn fixture(tag: &str, name: &str, body: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir()
        .join("silens-tests")
        .join(format!("copy-path-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    (dir, path)
}

#[test]
fn addresses_are_absolute_and_have_no_verbatim_prefix() {
    let relative = Path::new("fixtures").join("note.txt");
    let text = copy_path_text(&relative);
    assert_eq!(Path::new(&text), std::path::absolute(&relative).unwrap());
    assert!(Path::new(&text).is_absolute());
    #[cfg(windows)]
    {
        assert_eq!(copy_path_text(Path::new(r"\\?\C:\notes\readme.md")), r"C:\notes\readme.md");
        assert_eq!(
            copy_path_text(Path::new(r"\\?\UNC\server\share\a.txt")),
            r"\\server\share\a.txt"
        );
    }
}

#[test]
fn only_disk_documents_have_an_address() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let mut app = App::new();
        app.new_untitled();
        assert!(!app.has_file_path(0));
        app.apply_rename(0, "still-unsaved.txt".into());
        assert!(app.tabs[0].name() == "still-unsaved.txt");
        assert!(!app.copy_file_path(&ctx, 0), "renaming an untitled tab does not create a file");

        let (_dir, path) = fixture("member", "real-unused.txt", "text");
        let archive = Document::from_member(path.into(), "inside.txt".into(), 5);
        app.tabs.push(archive);
        app.state.push(TabState::default());
        assert!(!app.has_file_path(1), "an archive member has no address of its own");

        let (_other, disk) = fixture("disk", "real.txt", "text");
        app.open(disk.clone());
        assert_eq!(app.file_path_of(app.active), Some(disk));
        assert!(app.copy_file_path(&ctx, app.active));
        assert_eq!(app.notice_text(), Some(i18n::t("notice-copied-path").as_str()));
    });
}

#[test]
fn file_menu_offers_the_active_address_and_nothing_for_an_untitled_tab() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let (_dir, path) = fixture("menu", "menu.txt", "hello");
        let mut app = App::new();
        app.open(path.clone());
        let file = centre_label(&ctx, &mut app, "File");
        let _ = click(&ctx, &mut app, file, PointerButton::Primary);
        let out = frame(&ctx, &mut app, Vec::new());
        let shown = labels(&out);
        assert!(shown.iter().any(|(text, _)| text == "Save as…"), "{shown:?}");
        let row = shown
            .iter()
            .find(|(text, _)| text == "Copy file address")
            .expect("the File menu offers the address");
        let commands = click(&ctx, &mut app, row.1, PointerButton::Primary);
        assert_eq!(copied(&commands).as_deref(), Some(path.to_string_lossy().as_ref()));
        assert_eq!(app.notice_text(), Some(i18n::t("notice-copied-path").as_str()));

        let mut blank = App::new();
        blank.new_untitled();
        let file = centre_label(&ctx, &mut blank, "File");
        let _ = click(&ctx, &mut blank, file, PointerButton::Primary);
        let out = frame(&ctx, &mut blank, Vec::new());
        let shown = labels(&out);
        assert!(shown.iter().any(|(text, _)| text == "Save as…"), "the menu did open: {shown:?}");
        assert!(!shown.iter().any(|(text, _)| text == "Copy file address"));
    });
}

#[test]
fn right_click_copies_the_clicked_tab_even_when_it_is_not_active() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        let ctx = egui::Context::default();
        let (_dir, alpha) = fixture("right-click", "copy-address-alpha.txt", "alpha");
        let name = alpha.file_name().unwrap().to_string_lossy().into_owned();
        let mut app = App::new();
        app.open(alpha.clone());
        app.new_untitled();
        assert_eq!(app.active, 1, "the unsaved tab stays in front");
        let title = centre_label(&ctx, &mut app, &name);
        let _ = click(&ctx, &mut app, title, PointerButton::Secondary);
        let out = frame(&ctx, &mut app, Vec::new());
        let shown = labels(&out);
        assert!(shown.iter().any(|(text, _)| text == "Rename"), "{shown:?}");
        let row = shown
            .iter()
            .find(|(text, _)| text == "Copy file address")
            .expect("a disk tab has a file address");
        let commands = click(&ctx, &mut app, row.1, PointerButton::Primary);
        assert_eq!(copied(&commands).as_deref(), Some(alpha.to_string_lossy().as_ref()));
        assert_eq!(app.active, 1, "copying does not switch tabs");
        assert_eq!(app.notice_text(), Some(i18n::t("notice-copied-path").as_str()));

        let untitled_title = centre_label(&ctx, &mut app, "Untitled");
        let _ = click(&ctx, &mut app, untitled_title, PointerButton::Secondary);
        let out = frame(&ctx, &mut app, Vec::new());
        let shown = labels(&out);
        assert!(shown.iter().any(|(text, _)| text == "Rename"), "{shown:?}");
        assert!(!shown.iter().any(|(text, _)| text == "Copy file address"));
    });
}
