use super::laid;
use crate::configure::markdown::flow::Sheet;
use crate::configure::markdown::map;

fn sheet<'a>(source: &'a str, directory: Option<&'a std::path::Path>) -> Sheet<'a> {
    Sheet {
        source,
        width: 600.0,
        family: egui::FontFamily::Proportional,
        body: 13.0,
        origin: egui::pos2(10.0, 5.0),
        palette: crate::theme::active(),
        directory,
    }
}

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn placed(source: &str) -> Vec<crate::configure::markdown::flow::Drawn> {
    let blocks = map::blocks(source);
    let folder = fixtures();
    let sheet = sheet(source, Some(&folder));
    let ctx = egui::Context::default();
    let mut placed = Vec::new();
    let mut rows = crate::configure::markdown::flow_code_row::CodeRows::default();
    // A picture is decoded between frames, so the frame that first asks for it only has a
    // placeholder: the page settles when the texture arrives.
    for _ in 0..3 {
        crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
            egui_extras::install_image_loaders(ui.ctx());
            placed = laid(ui, &sheet, &blocks, &mut rows);
        });
    }
    placed
}

#[test]
fn an_image_inside_a_line_takes_room_in_the_line() {
    let drawn = placed("before ![alt](picture.png) after\n");
    let picture =
        drawn.iter().find(|run| run.run.picture.is_some()).expect("the picture run is drawn");
    assert!(picture.galley.is_none(), "a picture has no text to point into");
    // The picture's own size arrives with its texture (checked on screen); a headless context
    // never decodes one, so the rectangle here is the placeholder the loader leaves behind.
    assert!(
        picture.rect.width() > 0.0 && picture.rect.height() > 0.0,
        "the picture claims room in the line: {:?}",
        picture.rect
    );
    let after = drawn
        .iter()
        .find(|run| run.run.text.contains("after"))
        .expect("the word after the picture is drawn");
    assert!(
        after.rect.min.x >= picture.rect.max.x - 1.0,
        "the words after the picture start past it: {:?} then {:?}",
        picture.rect,
        after.rect
    );
    assert!(after.galley.is_some(), "words keep their text");
}

#[test]
fn a_picture_that_is_not_there_leaves_the_words_alone() {
    let drawn = placed("before ![alt](gone.png) after\n");
    assert!(
        drawn.iter().all(|run| run.galley.is_some()),
        "nothing to draw, so the alt text stays a word: {drawn:?}"
    );
}

#[test]
fn a_picture_still_decoding_keeps_the_page_open_to_layout() {
    let source = "![alt](picture.png)\n";
    let blocks = map::blocks(source);
    let folder = fixtures();
    let picture_sheet = sheet(source, Some(&folder));
    let ctx = egui::Context::default();
    let mut rows = crate::configure::markdown::flow_code_row::CodeRows::default();
    let mut waiting = false;
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        egui_extras::install_image_loaders(ui.ctx());
        let drawn = laid(ui, &picture_sheet, &blocks, &mut rows);
        waiting = crate::configure::markdown::flow_picture::waiting(ui, &drawn, &picture_sheet);
    });
    assert!(waiting, "the first frame only has the loading placeholder, not its kept size");
    let plain = "just words\n";
    let plain_sheet = sheet(plain, None);
    let plain_blocks = map::blocks(plain);
    let mut rows = crate::configure::markdown::flow_code_row::CodeRows::default();
    let mut waiting = false;
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        let drawn = laid(ui, &plain_sheet, &plain_blocks, &mut rows);
        waiting = crate::configure::markdown::flow_picture::waiting(ui, &drawn, &plain_sheet);
    });
    assert!(!waiting, "a page without pictures has nothing to wait for");
}

/// A repaint puts back only what the window can see: a long page keeps thousands of runs below it,
/// and drawing those is the whole cost of a scroll frame.
///
/// The boxes and dots are counted rather than the text, because egui drops out-of-clip text on its
/// own and would hide a page that redrew everything.
#[test]
fn a_repaint_leaves_out_what_the_window_cannot_show() {
    let source: String = (0..40).map(|n| format!("- [ ] item {n}\n")).collect();
    let blocks = map::blocks(&source);
    let folder = fixtures();
    let sheet = sheet(&source, Some(&folder));
    let ctx = egui::Context::default();
    let mut drawn = Vec::new();
    let mut rows = crate::configure::markdown::flow_code_row::CodeRows::default();
    for _ in 0..3 {
        crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
            drawn = laid(ui, &sheet, &blocks, &mut rows);
        });
    }
    assert!(drawn.len() > 20, "the page has the runs to leave out: {}", drawn.len());
    let top = drawn.first().expect("a first run").rect.top();
    let mut paint_at = |top: f32| {
        let out = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
            ui.set_clip_rect(egui::Rect::from_min_size(
                egui::pos2(0.0, top),
                egui::vec2(600.0, 40.0),
            ));
            super::paint(ui, &drawn, &blocks, &sheet, &mut rows);
        });
        out.shapes.iter().filter(|c| !matches!(&c.shape, egui::Shape::Text(_))).count()
    };
    let near = paint_at(top);
    let far = paint_at(top + 4_000.0);
    assert!(near > 0, "the boxes of the runs on screen are drawn: {near}");
    assert_eq!(far, 0, "nothing is drawn for a run the window cannot show: {far} from {near}");
}

#[test]
fn the_break_of_a_line_sits_where_the_next_line_starts() {
    let drawn = placed("abc\\\ndef\n");
    let first = drawn.iter().find(|run| run.run.text == "abc").expect("the first line");
    let brk = drawn.iter().find(|run| run.run.text == "\n").expect("the break");
    let second = drawn.iter().find(|run| run.run.text == "def").expect("the second line");
    assert!(
        brk.rect.min.y >= first.rect.max.y - 1.0,
        "the break is on the line it opened, not the one it closed: {:?} then {:?}",
        first.rect,
        brk.rect
    );
    assert!(
        (brk.rect.min.y - second.rect.min.y).abs() < 1.0,
        "the break shares its line with the words that follow it: {:?} then {:?}",
        brk.rect,
        second.rect
    );
}

/// The fence's first line of code follows the row that names it, with no air between: the row's
/// hairline is the whole separation, and anything else pushed the code away from its label.
#[test]
fn the_code_starts_where_the_language_row_ends() {
    let drawn = placed("```rust\nfn main() {}\n```\n");
    let row = drawn.iter().find(|run| run.galley.is_none()).expect("the language row");
    let code =
        drawn.iter().find(|run| run.run.style == map::Style::Code).expect("the code below the row");
    assert!(
        (code.rect.top() - row.rect.bottom()).abs() < 1.0,
        "the code starts at the row's edge: row ends {:?}, code starts {:?}",
        row.rect,
        code.rect
    );
}
