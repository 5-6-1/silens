use super::*;
use crate::configure::markdown::{flow, map};

fn page(source: &str) -> Vec<flow::Drawn> {
    let blocks = map::blocks(source);
    let ctx = egui::Context::default();
    let mut drawn = Vec::new();
    crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        drawn = flow::drawn(
            ui.ctx(),
            &blocks,
            600.0,
            egui::FontFamily::Proportional,
            egui::pos2(10.0, 5.0),
            13.0,
        );
    });
    drawn
}

#[test]
fn the_caret_after_a_written_break_is_on_the_line_it_opened() {
    let source = "abc\\\ndef\n";
    let drawn = page(source);
    let first = drawn.iter().find(|run| run.run.text == "abc").expect("the first line");
    let second = drawn.iter().find(|run| run.run.text == "def").expect("the second line");
    // The break is written at the caret, so the caret ends up two bytes later: the start of `def`.
    let rect = caret(&drawn, source, 5).expect("the caret sits at the start of the second line");
    assert!(
        rect.min.y >= first.rect.max.y - 1.0,
        "the caret left the line it broke: {rect:?} against {first:?}"
    );
    assert!(
        (rect.min.y - second.rect.min.y).abs() < 1.0,
        "the caret is on the second line: {rect:?} against {second:?}"
    );
}

/// The middle of the caret at a byte: a point that is certainly over that character.
fn point_of(drawn: &[flow::Drawn], source: &str, at: usize) -> egui::Pos2 {
    caret(drawn, source, at).unwrap_or_else(|| panic!("a caret at {at}")).center()
}

#[test]
fn a_point_over_a_word_lands_inside_it() {
    let source = "plain **bold** tail\n";
    let drawn = page(source);
    let word = source.find("bold").expect("the word");
    let at = near(&drawn, source, point_of(&drawn, source, word + 2)).expect("a byte over text");
    assert!(at >= word && at <= word + 4, "{at} is inside {word}..{}", word + 4);
}

#[test]
fn a_point_in_the_margin_lands_on_the_nearest_line() {
    let source = "one\n\ntwo\n";
    let drawn = page(source);
    let at = near(&drawn, source, egui::pos2(10_000.0, 10_000.0)).expect("the last line");
    let two = source.find("two").expect("the word");
    assert!(at >= two, "{at} should be on the line holding {two}");
}

#[test]
fn left_and_right_step_one_character_at_a_time() {
    let source = "一二级标题\n";
    let middle = "一".len();
    assert_eq!(left(source, middle), 0);
    assert_eq!(right(source, 0), middle);
    assert_eq!(right(source, source.len() - 1), source.len(), "the end stays put");
}

#[test]
fn a_line_down_keeps_the_column() {
    let source = "alpha\n\nbeta\n";
    let drawn = page(source);
    let two = source.find("beta").expect("the word");
    let at = below(&drawn, source, 0).expect("a line below");
    assert!(at >= two, "landed at {at}, expected the line at {two}");
    let up = above(&drawn, source, at).expect("a line above");
    assert!(up < two, "came back to {up}, expected above {two}");
}

#[test]
fn home_and_end_hold_the_two_ends_of_a_line() {
    let source = "alpha beta\n\nsecond\n";
    let drawn = page(source);
    let middle = source.find("beta").expect("the word");
    assert_eq!(line_start(&drawn, source, middle), Some(0));
    assert_eq!(line_end(&drawn, source, middle), Some(source.find("\n\n").expect("the break")));
}

#[test]
fn a_line_with_no_text_still_answers_on_the_line_it_is() {
    let source = "alpha\n\nbeta\n";
    let drawn = page(source);
    let at = source.find("beta").expect("the word");
    assert!(line_start(&drawn, source, at).is_some());
    assert!(line_end(&drawn, source, at).is_some());
}

#[test]
fn a_selection_paints_a_band_for_each_line_it_covers() {
    let text = "word ".repeat(60);
    let drawn = page(&text);
    let bands = bands(&drawn, &text, 0..text.len());
    assert!(bands.len() > 3, "a wrapped paragraph is several lines: {}", bands.len());
    for band in &bands {
        assert!(band.width() > 1.0 && band.height() > 1.0);
    }
}

#[test]
fn a_picture_is_selected_as_its_whole_rectangle() {
    let source = "![alt](pic.png)\n";
    let span = 0..15;
    let drawn = vec![flow::Drawn {
        run: map::Run {
            text: source[..15].to_owned(),
            source: span.clone(),
            style: map::Style::Plain,
            url: Some("pic.png".into()),
            picture: Some(span),
        },
        rect: egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(120.0, 80.0)),
        block: 0,
        galley: None,
        cell: None,
    }];
    assert_eq!(bands(&drawn, source, 0..15), vec![drawn[0].rect]);
    let caret = caret(&drawn, source, 15).expect("a caret beside the picture");
    assert!(caret.width() > 0.0 && caret.height() > 0.0);
}

#[test]
fn a_double_click_takes_the_word_under_the_pointer() {
    let source = "alpha beta\n";
    let drawn = page(source);
    let word = source.find("beta").expect("the word");
    let taken = word_at(&drawn, source, point_of(&drawn, source, word + 1)).expect("a word");
    assert_eq!(taken, word..word + 4);
}

#[test]
fn a_triple_click_takes_the_run_under_the_pointer() {
    let source = "## 二级标题\n";
    let drawn = page(source);
    let word = source.find("二级标题").expect("the heading");
    let taken = run_at(&drawn, source, point_of(&drawn, source, word + 1)).expect("a run");
    assert!(taken.contains(&word), "{taken:?} should hold {word}");
    assert_eq!(&source[taken.clone()], "二级标题");
}

#[test]
fn a_press_beside_a_quote_stays_on_the_quote_row() {
    // The bug this pins: clicking in the margin beside a quote used to take the nearest run
    // anywhere in the page, which is the heading at the top of the file.
    let source = "# 标题\n\n> 引用文字\n\n末段。\n";
    let drawn = page(source);
    let quote = source.find("引用").expect("the quote");
    let run =
        drawn.iter().find(|run| run.run.source.contains(&quote)).expect("a run for the quote");
    let beside = egui::pos2(run.rect.left() - 80.0, run.rect.center().y);
    let picked = row(&drawn, beside).expect("a row");
    assert!(
        (picked.rect.center().y - run.rect.center().y).abs() < 1.0,
        "the press went to another row: {:?}",
        picked.rect
    );
}

#[test]
fn a_press_below_every_row_stays_on_the_last_one() {
    let source = "# 标题\n\n最后一段。\n";
    let drawn = page(source);
    let last = drawn.last().expect("a run");
    let picked =
        row(&drawn, egui::pos2(last.rect.center().x, last.rect.bottom() + 200.0)).expect("a row");
    assert_eq!(picked.rect, last.rect);
}

#[test]
fn a_press_off_the_text_still_lands_on_its_own_row_byte() {
    let source = "# 标题\n\n> 引用文字\n";
    let drawn = page(source);
    let quote = source.find("引用").expect("the quote");
    let run =
        drawn.iter().find(|run| run.run.source.contains(&quote)).expect("a run for the quote");
    let at = near_row(&drawn, source, egui::pos2(run.rect.left() - 80.0, run.rect.center().y))
        .expect("a byte");
    assert!(at >= quote - 2, "the caret fell outside the quote line: {at}");
}

#[test]
fn a_press_on_a_link_lands_inside_its_text_not_on_the_line() {
    let source = "see [ab](https://x.y) end\n";
    let drawn = page(source);
    let link = source.find("[ab]").expect("the link");
    // The middle of the link's own characters, so the widest rectangle cannot win.
    let over = point_of(&drawn, source, link + 2);
    let at = near_row(&drawn, source, over).expect("a byte under the press");
    assert!(
        (link + 1..link + 3).contains(&at),
        "{at} sits in the link's text {}, not on the line",
        &source[link..link + 4]
    );
}

#[test]
fn two_presses_along_one_line_land_on_different_bytes() {
    let source = "see [ab](https://x.y) end\n";
    let drawn = page(source);
    let left = near_row(&drawn, source, point_of(&drawn, source, 1)).expect("a byte");
    let right = near_row(&drawn, source, point_of(&drawn, source, 17)).expect("a byte");
    assert!(left < right, "{left} sits left of {right}");
}

/// Shapes drawn by one paint pass over `drawn` with `selection`, as the screen would get them.
fn painted(
    drawn: &[flow::Drawn], source: &str, selection: std::ops::Range<usize>,
) -> Vec<egui::Shape> {
    let palette = crate::theme::active();
    let ctx = egui::Context::default();
    let out = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        paint(ui.painter(), drawn, source, selection.clone(), palette, false);
    });
    out.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

/// The runs a quote block leaves behind: an anchor with no text, no galley, and the whole column.
fn quote_anchor() -> flow::Drawn {
    flow::Drawn {
        run: map::Run {
            text: String::new(),
            source: 0..0,
            style: map::Style::Plain,
            url: None,
            picture: None,
        },
        rect: egui::Rect::from_min_size(egui::pos2(10.0, 40.0), egui::vec2(600.0, 0.0)),
        block: 0,
        galley: None,
        cell: None,
    }
}

fn picture_run() -> flow::Drawn {
    flow::Drawn {
        run: map::Run {
            text: "![alt](pic.png)".to_owned(),
            source: 0..15,
            style: map::Style::Plain,
            url: Some("pic.png".into()),
            picture: Some(0..15),
        },
        rect: egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(120.0, 80.0)),
        block: 0,
        galley: None,
        cell: None,
    }
}

fn outlined(shapes: &[egui::Shape]) -> bool {
    shapes.iter().any(|shape| match shape {
        egui::Shape::Rect(rect) => rect.stroke.width > 0.0,
        egui::Shape::Vec(shapes) => outlined(shapes),
        _ => false,
    })
}

#[test]
fn a_quote_anchor_is_never_outlined() {
    // The bug this pins: a quote's anchor has no galley and its source is `0..0`, so the picture
    // outline fired on every frame where the caret sat at the start of the file and drew a rule
    // across the top of the quote.
    let drawn = [quote_anchor()];
    for selection in [0..0, 0..12, 3..3] {
        let shapes = painted(&drawn, "> 引用一行\n", selection.clone());
        assert!(!outlined(&shapes), "{selection:?} outlined a quote: {shapes:?}");
    }
}

#[test]
fn a_picture_inside_the_selection_is_still_outlined() {
    let drawn = [picture_run()];
    let shapes = painted(&drawn, "![alt](pic.png)\n", 0..15);
    assert!(outlined(&shapes), "a selected picture keeps its outline: {shapes:?}");
    let outside = painted(&drawn, "![alt](pic.png)\n", 15..15);
    assert!(!outlined(&outside), "a caret beside it draws no box: {outside:?}");
}

#[test]
fn a_page_move_lands_several_rows_away_and_stops_at_the_ends() {
    let source = "one\ntwo\nthree\nfour\nfive\nsix\n";
    let drawn = page(source);
    let step = |at: usize, rows: usize, down: bool| {
        crate::configure::markdown::caret::page(&drawn, source, at, rows, down)
    };
    let three = source.find("three").expect("the third line");
    let six = source.find("six").expect("the last line");
    // Two rows down from the first line is the third line, byte for byte.
    assert_eq!(step(0, 2, true), three, "two rows down from `one` is `three`");
    // Asking for more rows than exist stops at the last line instead of running off it.
    assert!(step(0, 99, true) >= six, "a long page down reaches the last line");
    // And a page up from the third line clamps at the first.
    assert_eq!(step(three, 99, false), 0, "a long page up stops at the first line");
}

#[test]
fn a_page_move_of_one_row_is_the_arrow_key() {
    let source = "one\ntwo\nthree\n";
    let drawn = page(source);
    let two = source.find("two").expect("the second line");
    assert_eq!(crate::configure::markdown::caret::page(&drawn, source, 0, 1, true), two);
    assert_eq!(crate::configure::markdown::caret::page(&drawn, source, two, 1, false), 0);
}
