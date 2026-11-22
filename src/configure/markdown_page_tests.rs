//! What a point on the drawn page means: the byte behind it.
//!
//! These build the galley the page builds and ask `byte_at` about points inside it, which is the
//! half of "click to edit" a headless test can prove — the other half (a real pointer) needs a
//! window, and the frame that receives one is covered by `gui_markdown_tests`.
//!
//! Everything runs inside one frame: egui has no fonts before the first pass, so a galley cannot be
//! built outside `ui`.

use egui::text::LayoutJob;
use egui::{FontFamily, FontId, TextFormat};

use crate::app::view::markdown_map::blocks;
use crate::configure::markdown_page::byte_at;

fn galley(ui: &egui::Ui, text: &str) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: FontId::new(14.0, FontFamily::Monospace),
            color: egui::Color32::WHITE,
            ..Default::default()
        },
    );
    ui.ctx().fonts_mut(|fonts| fonts.layout_job(job))
}

fn at(galley: &egui::Galley, index: usize) -> egui::Vec2 {
    let pos = galley.pos_from_cursor(egui::text::CCursor::new(index));
    egui::vec2(pos.center().x, pos.center().y)
}

/// Ask the page what a point means, inside a frame that has fonts.
fn byte_at_character(source: &str, drawn_prefix: &str, index: usize) -> usize {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut got = None;
    crate::test_frame::run(&ctx, input, |ui| {
        let block = &blocks(source)[0];
        let drawn = galley(ui, &format!("{drawn_prefix}{}", block.text()));
        got = Some(byte_at(block, &drawn, at(&drawn, index)));
    });
    got.expect("the frame ran")
}

#[test]
fn a_bold_run_is_drawn_in_a_bold_face() {
    // Emphasis in the source is emphasis on the page: the run gets the bold family, so the reader
    // sees the same words the source says. A colour change alone reads as a different word.
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut faces = Vec::new();
    crate::test_frame::run(&ctx, input, |_ui| {
        let block = &blocks("a **bold** and *soft* word\n")[0];
        let job = super::job_for(block, 14.0, crate::theme::active(), false);
        for section in &job.sections {
            let start = section.byte_range.start.0;
            let end = section.byte_range.end.0;
            let text = job.text[start..end].to_owned();
            faces.push((text, section.format.font_id.family.clone()));
        }
    });
    let bold = egui::FontFamily::Name("bold".into());
    let italic = egui::FontFamily::Name("italic".into());
    assert!(faces.iter().any(|(text, family)| text == "bold" && *family == bold), "{faces:?}");
    assert!(faces.iter().any(|(text, family)| text == "soft" && *family == italic), "{faces:?}");
    assert!(
        faces
            .iter()
            .any(|(text, family)| text == "a " && *family == egui::FontFamily::Proportional),
        "plain text keeps the body face: {faces:?}"
    );
}

#[test]
fn a_point_on_a_letter_names_the_byte_behind_it() {
    // A heading's four letters sit at characters 0..4; the `# ` before them is markup.
    assert_eq!(byte_at_character("# Head\n", "", 0), 2);
    assert_eq!(byte_at_character("# Head\n", "", 1), 3);
    assert_eq!(byte_at_character("# Head\n", "", 3), 5);
}

#[test]
fn a_point_inside_bold_lands_in_the_word_not_the_markers() {
    // "a bold run" is what the page draws; character 2 is the `b` of "bold", byte 4 of the source.
    assert_eq!(byte_at_character("a **bold** run\n", "", 2), 4);
    assert_eq!(byte_at_character("a **bold** run\n", "", 5), 7);
}

#[test]
fn a_list_bullet_is_not_part_of_the_text() {
    // The bullet the page draws in front of the text is two characters the block does not own.
    assert_eq!(byte_at_character("- item\n", "• ", 2), 2);
}

/// A task item draws a box where a plain item draws a bullet, and both are two characters wide, so
/// a click still lands on the item's own text.
#[test]
fn a_task_box_takes_the_bullet_s_place() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut drawn = Vec::new();
    crate::test_frame::run(&ctx, input, |_ui| {
        for source in ["- [x] done\n", "- [ ] todo\n", "- plain\n"] {
            let block = &blocks(source)[0];
            let job = super::job_for(block, 14.0, crate::theme::active(), false);
            drawn.push(job.text.clone());
        }
    });
    assert_eq!(drawn, vec!["☑ done", "☐ todo", "• plain"]);
}

/// A picture is drawn as a picture, and only when the file is really beside the document.
#[test]
fn only_an_existing_picture_is_drawn() {
    let directory = std::env::temp_dir().join("just-open-page-image");
    std::fs::create_dir_all(&directory).expect("a place for the probe");
    let picture = directory.join("shot.png");
    std::fs::write(&picture, b"\x89PNG\r\n\x1a\n").expect("a byte-identical stub");
    let found = blocks("![shot](shot.png)\n");
    let drawn = super::image_path(&found[0], Some(&directory));
    assert_eq!(drawn.as_deref(), Some(picture.as_path()));

    // The page is handed file URIs: the source's relative targets are rewritten before it draws.
    let uri = format!("![shot]({})\n", picture.to_string_lossy().replace('\\', "/"));
    let as_uri = blocks(&uri);
    assert_eq!(super::image_path(&as_uri[0], None).as_deref(), Some(picture.as_path()));

    let missing = blocks("![shot](gone.png)\n");
    assert!(super::image_path(&missing[0], Some(&directory)).is_none(), "no file, no picture");
    let not_a_picture = blocks("[docs](notes.txt)\n");
    assert!(
        super::image_path(&not_a_picture[0], Some(&directory)).is_none(),
        "a link is not a picture"
    );
    std::fs::remove_file(&picture).ok();
}

/// The page is drawn beside the outline, i.e. inside a horizontal row, and it has to open its own
/// column there: drawn straight into the row every block would sit to the right of the last one.
#[test]
fn the_page_takes_one_column_inside_a_horizontal_row() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut sizes = Vec::new();
    crate::test_frame::run(&ctx, input, |ui| {
        let column = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(300.0, 600.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
            ui.horizontal_top(|ui| {
                let page = ui
                    .scope(|ui| {
                        super::page(ui, "one\n\ntwo\n\nthree\n", 14.0, crate::theme::active(), None)
                    })
                    .response
                    .rect;
                sizes.push(page.width());
            });
        });
    });
    let width = sizes[0];
    assert!(width <= 320.0, "three paragraphs stacked inside one 300px column: {width}");
}

/// A tap on a table cell names a byte inside that cell's word, which is what makes the cell
/// editable: the caret goes to the word the reader pointed at.
#[test]
fn a_tap_on_a_cell_lands_in_that_cell_s_word() {
    let source = "| name | age |\n| --- | --- |\n| Ada | 36 |\n";
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut bytes = Vec::new();
    crate::test_frame::run(&ctx, input, |ui| {
        for cell in blocks(source).iter().filter(|block| block.text() == "Ada") {
            let drawn = galley(ui, &cell.text());
            bytes.push(byte_at(cell, &drawn, at(&drawn, 1)));
        }
    });
    let start = source.find("Ada").expect("the word in the source");
    assert_eq!(bytes, vec![start + 1]);
}

/// A fence is drawn with the editor's own colours, and its text is still the block's text: the
/// colouring must be a face on the same characters, or a click would map through a different galley.
#[test]
fn a_code_fence_is_drawn_in_the_editor_s_colours() {
    let source = "```rust\nfn main() {}\n```\n";
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut drawn = Vec::new();
    crate::test_frame::run(&ctx, input, |_ui| {
        let block = blocks(source)
            .into_iter()
            .find(|block| block.kind == crate::app::view::markdown_map::Kind::Code)
            .expect("the fence is a code block");
        assert_eq!(block.lang.as_deref(), Some("rust"), "the fence names its language");
        let job = super::job_for(&block, 14.0, crate::theme::active(), false);
        let colours: std::collections::BTreeSet<[u8; 4]> =
            job.sections.iter().map(|section| section.format.color.to_array()).collect();
        drawn.push((job.text, colours.len()));
    });
    let (text, colours) = drawn.pop().expect("the frame ran");
    assert_eq!(text, "fn main() {}\n", "the job has to carry the block's own text");
    assert!(colours >= 2, "a Rust fence should not be one colour, sections: {colours}");
}

/// The box is the two characters a bullet stands in for, so a point anywhere on them is a box
/// click and a point on the words is not.
#[test]
fn the_box_is_painted_in_the_bullet_s_two_cells() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut got = Vec::new();
    crate::test_frame::run(&ctx, input, |ui| {
        let block = &blocks("- [ ] todo\n")[0];
        let drawn = galley(ui, &format!("\u{2610} {}", block.text()));
        let rect = super::box_rect(&drawn, egui::Pos2::ZERO);
        got.push((
            rect.min.x,
            rect.max.x,
            drawn.size().x,
            super::in_box(&drawn, egui::vec2(4.0, 4.0)),
            super::in_box(&drawn, egui::vec2(rect.max.x + 40.0, 4.0)),
        ));
    });
    let (left, right, width, on_box, past) = got.pop().expect("the frame ran");
    assert_eq!(left, 0.0, "the box starts at the bullet");
    assert!(right > left && right < width, "the box ends before the words: {right} of {width}");
    assert!(on_box, "a point on the box is a box click");
    assert!(!past, "a point after the box is a text click");
}
