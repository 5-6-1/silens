//! A dump row has two spellings of the same byte, and a copy must follow the one the reader used.
//!
//! A reader asked for exactly this: "拖中间栏就复制中间的，拖右边栏就复制右边的". The bands already
//! said which bytes were chosen; the clipboard said `41 42 43` either way, so a character column a
//! reader dragged across left the window as hex pairs. These cases drive the real renderer and read
//! what it hands the clipboard.

use egui::Event;

/// A file of printable bytes, opened in the hex configuration.
fn hex_app() -> crate::App {
    // A NUL makes the bytes "not text", so the page really is the dump rather than a text view of
    // the same bytes; the printable run in front of it is what a reader would drag across.
    hex_app_of("silens-hex-copy.bin", b"ABCDEFGH\x00\x01")
}

fn hex_app_of(name: &str, bytes: &[u8]) -> crate::App {
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, bytes).expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    let index = crate::configure::hex::index().expect("the hex configuration");
    assert_eq!(app.chose_config(index), index, "the hex page was refused");
    assert_eq!(app.resolved_config(), index, "the tab fell back to another configuration");
    app
}

fn input(events: Vec<Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))),
        events,
        ..Default::default()
    }
}

fn frame(ctx: &egui::Context, app: &mut crate::App, events: Vec<Event>) -> egui::FullOutput {
    // The real dispatch, not `viewer_body`: the latter is the *plain* configuration's body, and a
    // dump page is drawn by the hex configuration's renderer.
    crate::test_frame::run(ctx, input(events), |ui| app.body(ui, ctx))
}

/// Where a row's text was painted, found by the text itself: the dump draws no labels to query.
fn painted(out: &egui::FullOutput, text: &str) -> egui::Pos2 {
    let mut seen = Vec::new();
    for clipped in &out.shapes {
        if let egui::Shape::Text(drawn) = &clipped.shape {
            seen.push((drawn.galley.text().to_owned(), drawn.pos));
            if drawn.galley.text() == text {
                return drawn.pos;
            }
        }
    }
    panic!("nothing painted {text:?}; painted: {seen:?}");
}

/// Click two points into a row that starts at `left`, then press Ctrl+C, and read the clipboard.
fn copy_at(ctx: &egui::Context, app: &mut crate::App, left: egui::Pos2) -> Option<String> {
    let at = left + egui::vec2(2.0, 4.0);
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    // Down and up in separate frames, the way a hand does it: egui decides a click on the release,
    // and the selection is made there.
    let _ = frame(ctx, app, vec![Event::PointerMoved(at), button(true)]);
    let _ = frame(ctx, app, vec![button(false)]);
    let command = egui::Modifiers::CTRL.plus(egui::Modifiers::COMMAND);
    let chord = vec![
        Event::ModifiersChanged(command),
        Event::Key {
            key: egui::Key::C,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: command,
        },
    ];
    let out = frame(ctx, app, chord);
    out.platform_output.commands.iter().find_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    })
}

/// A press in the character column copies characters.
#[test]
fn a_press_in_the_character_column_copies_characters() {
    let ctx = egui::Context::default();
    let mut app = hex_app();
    let out = frame(&ctx, &mut app, Vec::new());
    let text = painted(&out, "ABCDEFGH..");
    let copied = copy_at(&ctx, &mut app, text);
    assert_eq!(copied.as_deref(), Some("A"), "the character column says what it shows");
}

/// A press in the hex column copies hex pairs.
#[test]
fn a_press_in_the_hex_column_copies_hex_pairs() {
    let ctx = egui::Context::default();
    let mut app = hex_app();
    let out = frame(&ctx, &mut app, Vec::new());
    // The row keeps hx's half-gap between the eighth pair and the ninth, so the painted text has
    // two spaces there.
    let hex = painted(&out, "41 42 43 44 45 46 47 48  00 01");
    let copied = copy_at(&ctx, &mut app, hex);
    assert_eq!(copied.as_deref(), Some("41"), "the hex column says what it shows");
}

/// A long dump draws its scroll rail, and the rail must sit in its own gutter rather than on top
/// of the last characters of the ASCII column.
#[test]
fn the_scroll_rail_leaves_the_last_ascii_column_uncovered() {
    let ctx = egui::Context::default();
    let mut app = hex_app_of("silens-hex-rail.bin", &b"ABCDEFGHIJKLMNOP".repeat(256));
    let out = frame(&ctx, &mut app, Vec::new());
    let text = out
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(drawn) if drawn.galley.text() == "ABCDEFGHIJKLMNOP" => {
                Some((drawn.pos, drawn.galley.size()))
            }
            _ => None,
        })
        .expect("the ASCII column is painted");
    let rail = out
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.fill == crate::theme::text3()
                    && rect.rect.width() <= 2.5
                    && rect.rect.height() >= 16.0 =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("a dump taller than the window draws its scroll thumb");
    let text_right = text.0.x + text.1.x;
    assert!(
        rail.top() <= text.0.y + 1.0 && rail.bottom() >= text.0.y + 1.0,
        "the thumb shares the row's vertical band: text {text:?}, rail {rail:?}"
    );
    assert!(
        text_right <= rail.left(),
        "the rail covers the last characters: text ends at {text_right}, rail starts at {}",
        rail.left()
    );
}
