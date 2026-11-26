//! The geometry and the editing state behind a block session, without a window.
//!
//! What can be tested here is the arithmetic a click depends on: which rectangle a point falls
//! in, which bytes an editor replaces, and what a record from the viewer turns into.

use super::{BlockBox, Editing, blocks, hit, trim_break};
use egui::{Rect, pos2};

fn block(start: f32, end: f32, span: std::ops::Range<usize>) -> BlockBox {
    BlockBox {
        span,
        rect: Rect::from_min_max(pos2(0.0, start), pos2(400.0, end)),
        code: false,
        task: None,
    }
}

/// A block covers the text between its own boundaries, not the space around it.
#[test]
fn a_block_covers_the_text_between_its_boundaries() {
    let origin = pos2(10.0, 100.0);
    let points = vec![
        (0..5, pos2(0.0, 0.0), pos2(200.0, 20.0)),
        (7..12, pos2(0.0, 20.0), pos2(200.0, 44.0)),
    ];
    let made = blocks(origin, &points);
    assert_eq!(made.len(), 2);
    assert_eq!(made[0].rect.top(), 100.0);
    assert_eq!(made[0].rect.bottom(), 120.0);
    assert_eq!(made[1].rect.top(), 120.0);
    assert_eq!(made[1].rect.bottom(), 144.0);
}

/// A boundary whose end is above its start is shortened to the next block, not left inverted.
#[test]
fn an_unreliable_end_falls_back_to_the_next_top() {
    let origin = pos2(0.0, 0.0);
    let points =
        vec![(0..5, pos2(0.0, 0.0), pos2(200.0, 0.0)), (7..12, pos2(0.0, 30.0), pos2(200.0, 40.0))];
    let made = blocks(origin, &points);
    assert_eq!(made[0].rect.bottom(), 30.0);
}

/// The click lands in the block it is inside, and nowhere when it is between blocks.
#[test]
fn a_click_lands_in_the_block_under_it() {
    let blocks = [block(0.0, 20.0, 0..5), block(30.0, 50.0, 7..12)];
    assert_eq!(hit(&blocks, pos2(100.0, 10.0)), Some(0));
    assert_eq!(hit(&blocks, pos2(100.0, 40.0)), Some(1));
    assert_eq!(hit(&blocks, pos2(100.0, 25.0)), None);
    assert_eq!(hit(&blocks, pos2(500.0, 10.0)), None);
}

/// When two blocks overlap, the smaller one is the one with the characters on it.
#[test]
fn the_smaller_of_two_overlapping_blocks_wins() {
    let outer = BlockBox {
        span: 0..40,
        rect: Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 200.0)),
        code: false,
        task: None,
    };
    let inner = block(20.0, 40.0, 8..20);
    let blocks = [outer, inner];
    assert_eq!(hit(&blocks, pos2(100.0, 30.0)), Some(1));
    assert_eq!(hit(&blocks, pos2(100.0, 120.0)), Some(0));
}

/// The line break that ends a block belongs to the block after it: replacing it would join them.
#[test]
fn the_trailing_break_stays_out_of_the_edit() {
    let source = "first\n\nsecond\n";
    assert_eq!(trim_break(source, 0..6), 0..5);
    assert_eq!(trim_break(source, 7..14), 7..13);
    // A range with no break is untouched, and an empty one stays empty.
    assert_eq!(trim_break(source, 0..5), 0..5);
    assert_eq!(trim_break(source, 5..5), 5..5);
}

/// A session starts with the block's own text and the range that text came from.
#[test]
fn a_session_starts_from_the_blocks_text() {
    let source = "# Title\n\nbody text\n";
    let editing = Editing::start(source, &block(0.0, 20.0, 0..8));
    assert_eq!(editing.text, "# Title");
    assert_eq!(editing.span, 0..7);
    assert_eq!(&source[editing.span.clone()], editing.text.as_str());
}
