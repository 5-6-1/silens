use super::{Shape, blocks_touching, chrome, in_band};
use crate::configure::markdown::flow;
use crate::configure::markdown::map;

fn drawn_runs(source: &str) -> Vec<super::Drawn> {
    let blocks = map::blocks(source);
    let ctx = egui::Context::default();
    // Fonts are only available inside a pass, which is also when a real page lays its runs out.
    let mut placed = Vec::new();
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        placed = super::drawn(
            ui.ctx(),
            &blocks,
            600.0,
            egui::FontFamily::Proportional,
            egui::pos2(10.0, 5.0),
            13.0,
        );
    });
    placed
}

#[test]
fn every_run_of_the_page_gets_a_rectangle() {
    let source = "a **b** c\n";
    let drawn = drawn_runs(source);
    assert_eq!(drawn.len(), 3, "three runs: {drawn:?}");
    for run in &drawn {
        assert!(run.rect.width() > 0.0 && run.rect.height() > 0.0, "{run:?}");
    }
}

/// A fence sits on its own paper, as it does in the library's page.
#[test]
fn a_code_block_gets_a_surface_behind_it() {
    let source = "```\nfn main() {}\n```\n";
    let blocks = map::blocks(source);
    let drawn = drawn_runs(source);
    let palette = crate::theme::active();
    let furniture = chrome(&blocks, &drawn, palette);
    assert_eq!(furniture.len(), 1, "{furniture:?}");
    assert_eq!(furniture[0].1, palette.code_surface());
    assert!(furniture[0].0.width() > 0.0 && furniture[0].0.height() > 0.0);
}

/// A rule is drawn as a line, which is the one block that carries no text.
#[test]
fn a_rule_is_drawn_as_a_line() {
    let source = "above\n\n---\n\nbelow\n";
    let blocks = map::blocks(source);
    let drawn = drawn_runs(source);
    let palette = crate::theme::active();
    let furniture = chrome(&blocks, &drawn, palette);
    assert!(
        furniture.iter().any(|(rect, _)| rect.height() <= 1.0 && rect.width() > 0.0),
        "{furniture:?}"
    );
}

/// A bullet sits in its own gap, so the text of an item starts further right than a paragraph's.
#[test]
fn a_list_item_leaves_room_for_its_marker() {
    let source = "word\n\n- item\n";
    let drawn = drawn_runs(source);
    let paragraph = drawn.iter().find(|run| run.run.text == "word").expect("paragraph");
    let item = drawn.iter().find(|run| run.run.text == "item").expect("item");
    assert!(item.rect.left() > paragraph.rect.left(), "{item:?} {paragraph:?}");
    assert!(drawn.iter().any(|run| run.run.text == "• "), "{drawn:?}");
}

#[test]
fn neighbouring_list_items_stay_tight() {
    let drawn = drawn_runs("- one\n- two\n");
    let one = drawn.iter().find(|run| run.run.text == "one").expect("first item");
    let two = drawn.iter().find(|run| run.run.text == "two").expect("second item");
    let gap = two.rect.top() - one.rect.bottom();
    assert!((0.0..=6.0).contains(&gap), "the inter-item gap is {gap}");
}

#[test]
fn a_heading_is_drawn_larger_than_a_paragraph() {
    let heading = map::blocks("# Title\n").into_iter().next().expect("heading");
    let paragraph = map::blocks("plain\n").into_iter().next().expect("paragraph");
    assert!(Shape::of(&heading, 13.0).size > Shape::of(&paragraph, 13.0).size);
    assert!(Shape::of(&paragraph, 13.0).gap > 0.0);
}

#[test]
fn a_band_answers_with_the_runs_it_covers() {
    let drawn = drawn_runs("one\ntwo\n");
    let band = in_band(&drawn, 0.0, 10_000.0);
    assert_eq!(band.len(), drawn.len(), "a band over the whole page sees everything");
    assert!(in_band(&drawn, -1000.0, -900.0).is_empty());
}

#[test]
fn a_range_of_the_file_names_the_blocks_it_touches() {
    let source = "# Head\n\nbody\n";
    let blocks = map::blocks(source);
    let touched = blocks_touching(&blocks, source.find("body").expect("body")..source.len());
    assert_eq!(touched.len(), 1, "only the paragraph: {touched:?}");
    assert_eq!(blocks_touching(&blocks, 0..source.len()).len(), blocks.len());
}

/// The page can be drawn from the source alone: every visible word reaches the painter.
#[test]
fn the_page_is_drawn_from_the_source_alone() {
    let source = "# Head\n\nplain words and **bold**\n";
    let ctx = egui::Context::default();
    let mut painted = String::new();
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        let drawn = flow::paint(
            ui,
            source,
            600.0,
            egui::FontFamily::Proportional,
            ui.next_widget_position(),
            crate::theme::active(),
            13.0,
        );
        painted = drawn.iter().map(|run| run.run.text.clone()).collect::<Vec<_>>().join("");
    });
    for word in ["Head", "plain words", "bold"] {
        assert!(painted.contains(word), "{word} missing from {painted}");
    }
    assert!(!painted.contains('#'), "markers are not drawn: {painted}");
}

/// A heading is separated from the paragraph under it, not glued to it.
#[test]
fn a_heading_is_followed_by_a_gap() {
    let source = "# Title\n\nbody\n";
    let drawn = drawn_runs(source);
    let head = drawn.iter().find(|run| run.run.text == "Title").expect("heading");
    let body = drawn.iter().find(|run| run.run.text == "body").expect("paragraph");
    let gap = body.rect.top() - head.rect.bottom();
    assert!(gap > 6.0, "the gap under a heading is {gap}");
}

#[test]
fn cells_of_one_row_share_a_line_and_differ_across() {
    let source = "| a | b |\n|---|---|\n| c | d |\n";
    let drawn = drawn_runs(source);
    let first = drawn.first().expect("a cell");
    let second = drawn.iter().find(|run| run.run.text == "b").expect("the next cell");
    assert!((first.rect.min.y - second.rect.min.y).abs() < 0.5, "{first:?} {second:?}");
    assert!(second.rect.min.x > first.rect.max.x, "{first:?} {second:?}");
}

#[test]
fn a_column_keeps_its_left_edge_on_every_row() {
    let source = "| 左 | 中 | 右 |\n|:--|:-:|--:|\n| a | b | 3 |\n| 长一点的格 | x | 9 |\n";
    let ctx = egui::Context::default();
    let laid = std::cell::RefCell::new(Vec::new());
    let _ = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        let blocks = crate::configure::markdown::map::blocks(source);
        let runs = super::drawn(
            ui.ctx(),
            &blocks,
            600.0,
            egui::FontFamily::Proportional,
            egui::pos2(0.0, 0.0),
            13.0,
        );
        *laid.borrow_mut() = runs
            .iter()
            .map(|run| {
                let cell = run.cell.expect("a cell box").min.x;
                (blocks[run.block].row, blocks[run.block].column, cell)
            })
            .collect();
    });
    let runs = laid.borrow();
    for column in 0..3usize {
        let first =
            runs.iter().find(|(_, c, _)| *c == column).map(|(_, _, x)| *x).unwrap_or(f32::NAN);
        for (_, c, x) in runs.iter() {
            if *c == column {
                assert!(
                    (*x - first).abs() <= 1.0,
                    "column {column} starts at {first} but also at {x}: {runs:?}"
                );
            }
        }
    }
}

#[test]
fn a_click_inside_a_table_cell_names_a_byte_of_that_cell() {
    let source = "| a | b |\n|:--|--:|\n| c | d |\n";
    let blocks = crate::configure::markdown::map::blocks(source);
    let ctx = egui::Context::default();
    let laid = std::cell::RefCell::new(Vec::new());
    let _ = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        *laid.borrow_mut() = super::drawn(
            ui.ctx(),
            &blocks,
            400.0,
            egui::FontFamily::Proportional,
            egui::pos2(0.0, 0.0),
            13.0,
        );
    });
    let drawn = laid.borrow();
    let cell = drawn.iter().find(|run| run.run.text == "d").expect("the d cell");
    let hit = crate::configure::markdown::page::offset_at(source, &drawn, cell.rect.center())
        .expect("a byte under a cell");
    let span = &blocks[cell.block].source;
    assert!(span.contains(&hit), "byte {hit} sits in {span:?}, the cell the click landed in");
}

#[test]
fn a_cell_keeps_its_text_off_its_edges_and_obeys_its_alignment() {
    let source = "| 左 | 中 | 右 |\n|:-:|:-:|--:|\n| a | b | 3 |\n";
    let blocks = map::blocks(source);
    let ctx = egui::Context::default();
    let laid = std::cell::RefCell::new(Vec::new());
    let _ = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        *laid.borrow_mut() = super::drawn(
            ui.ctx(),
            &blocks,
            600.0,
            egui::FontFamily::Proportional,
            egui::pos2(0.0, 0.0),
            13.0,
        );
    });
    let drawn = laid.borrow();
    let pad = super::super::flow_table::pad(13.0);
    for run in drawn.iter() {
        let cell = run.cell.expect("a cell box");
        assert!(cell.contains_rect(run.rect), "{} leaves its cell: {run:?}", run.run.text);
        assert!(
            run.rect.left() - cell.left() >= pad - 0.5,
            "{} touches the left edge",
            run.run.text
        );
        assert!(
            cell.right() - run.rect.right() >= pad - 0.5,
            "{} touches the right edge",
            run.run.text
        );
    }
    let centred = drawn.iter().find(|run| run.run.text == "b").expect("the b cell");
    let cell = centred.cell.expect("a cell box");
    assert!((cell.center().x - centred.rect.center().x).abs() <= 0.5, "{centred:?}");
    let right = drawn.iter().find(|run| run.run.text == "3").expect("the 3 cell");
    let cell = right.cell.expect("a cell box");
    assert!((cell.right() - pad - right.rect.right()).abs() <= 0.5, "{right:?}");
}

#[test]
fn a_table_gets_a_tinted_header_and_one_rule_per_row() {
    let source = "| a | b |\n|---|---|\n| c | d |\n| e | f |\n";
    let blocks = map::blocks(source);
    let drawn = drawn_runs(source);
    let palette = crate::theme::active();
    let furniture = chrome(&blocks, &drawn, palette);
    let header = furniture.iter().find(|(_, colour)| *colour == palette.faint_surface());
    let header = header.expect("a tinted table header").0;
    let rules: Vec<_> = furniture.iter().filter(|(rect, _)| rect.height() == 1.0).collect();
    assert_eq!(rules.len(), 3, "header plus two body rows: {furniture:?}");
    assert!(rules.iter().all(|(rect, _)| rect.width() == header.width()));
    assert!(rules.iter().all(|(rect, _)| rect.left() == header.left()));
}

#[test]
fn table_furniture_uses_the_rectangles_it_is_given() {
    let source = "| a | b |\n|---|---|\n| c | d |\n";
    let blocks = map::blocks(source);
    let mut drawn = drawn_runs(source);
    let before = chrome(&blocks, &drawn, crate::theme::active());
    let shift = egui::vec2(137.0, 79.0);
    for run in &mut drawn {
        run.rect = run.rect.translate(shift);
        run.cell = run.cell.map(|cell| cell.translate(shift));
    }
    let after = chrome(&blocks, &drawn, crate::theme::active());
    assert_eq!(before.len(), after.len());
    for ((old, _), (new, _)) in before.iter().zip(&after) {
        assert_eq!(*new, old.translate(shift));
    }
}

/// The configuration says how large the page's text is; nothing on the page may outgrow it.
#[test]
fn the_page_takes_its_sizes_from_the_configuration() {
    let heading = map::blocks("# Title\n").into_iter().next().expect("heading");
    let paragraph = map::blocks("plain\n").into_iter().next().expect("paragraph");
    assert!((Shape::of(&paragraph, 13.0).size - 13.0).abs() < 0.01, "the body is the size asked");
    assert!((Shape::of(&heading, 13.0).size - 13.0 * 1.75).abs() < 0.01, "a title is 1.75 times");
    assert!(
        Shape::of(&heading, 20.0).size > Shape::of(&heading, 13.0).size,
        "a larger body makes a larger title"
    );
}

/// A table's cells keep their room as a share of the text, so a larger font gets a larger cell.
#[test]
fn a_table_cell_grows_with_the_text_it_holds() {
    let small = super::super::flow_table::pad(13.0);
    let large = super::super::flow_table::pad(20.0);
    assert!(large > small, "{large} should be more room than {small}");
}

/// A page may hold several tables, and each one is as tall as its own rows: a table counted from
/// the top of the file pushed every section under it down by the height of the tables before it.
#[test]
fn a_second_table_does_not_bury_the_page_under_the_first() {
    let source =
        "| h1 | h2 |\n|----|----|\n| a1 | a2 |\n\n段落\n\n| h3 | h4 |\n|----|----|\n| b1 | b2 |\n";
    let drawn = drawn_runs(source);
    let top = |text: &str| {
        drawn
            .iter()
            .find(|run| run.run.text == text)
            .unwrap_or_else(|| panic!("no run says {text:?}"))
            .rect
            .top()
    };
    // A row is 31.5 points at this size and the paragraph carries about a line of air either way;
    // the failure this pins started the second table a whole table's worth of rows lower.
    assert!(
        top("段落") - top("a1") < 100.0,
        "the paragraph after the first table sits {:.1} below its row",
        top("段落") - top("a1")
    );
    assert!(
        top("b1") - top("段落") < 100.0,
        "the second table starts {:.1} below the paragraph",
        top("b1") - top("段落")
    );
}

/// A blank line splits a list in two, and the parser stops reporting a list around the second
/// item; the box it says it has is still drawn, or the reader sees a task that lost its box.
#[test]
fn a_task_item_keeps_its_box_across_a_blank_line() {
    let drawn = drawn_runs("- [ ] 一\n\n- [x] 二\n");
    let empty = drawn.iter().filter(|run| run.run.text == "☐ ").count();
    let done = drawn.iter().filter(|run| run.run.text == "☑ ").count();
    assert_eq!((empty, done), (1, 1), "{drawn:?}");
}
