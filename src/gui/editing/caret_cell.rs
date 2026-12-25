//! Reading the painted galleys back into the cell a caret should cover.

use super::gui_caret_tests::{Drawn, carets, shapes};
use egui::vec2;

pub(crate) struct Cell {
    pub(crate) ch: char,
    pub(crate) left: f32,
    pub(crate) right: f32,
    /// Past the last glyph, where hx draws a half block: the cell is the line's end.
    pub(crate) tail: bool,
    /// The row's painted band, so the block can be checked vertically too.
    pub(crate) top: f32,
    pub(crate) height: f32,
}

/// A gutter number: one run of digits, drawn to the left of where the row's text starts.
fn is_number(item: &Drawn) -> bool {
    let text = item.galley.text();
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
}

pub(crate) fn cell_under(out: &egui::FullOutput, caret: egui::Rect, row_h: f32) -> Cell {
    let (_, drawn) = shapes(out);
    // Rows are laid out at exactly `row_h`, so a galley of another height belongs to the chrome
    // (the find bar), not to a row. The gutter number is dropped too: it shares the row's top but
    // carries no character the caret could be covering, and measuring against it moved the block.
    let rows: Vec<&Drawn> =
        drawn.iter().filter(|item| (item.galley.size().y - row_h).abs() < 0.6).collect();
    let at_top: Vec<&Drawn> = rows
        .iter()
        .copied()
        .filter(|item| (item.pos.y - caret.top()).abs() < 0.6 && !is_number(item))
        .collect();
    // The row's own galley carries the line, so its x-range contains the caret. A long row that
    // has been scrolled sideways starts at a negative x — containment still finds it.
    let row = at_top
        .iter()
        .copied()
        .filter(|item| caret.left() < item.pos.x + item.galley.size().x - 0.6)
        .max_by(|a, b| a.galley.size().x.total_cmp(&b.galley.size().x));
    if row.is_none()
        && let Some(end) = at_top
            .iter()
            .copied()
            .max_by(|a, b| (a.pos.x + a.galley.size().x).total_cmp(&(b.pos.x + b.galley.size().x)))
    {
        // Past the end of the text: the block is the half cell that follows it.
        let right = end.pos.x + end.galley.size().x;
        return Cell {
            ch: ' ',
            left: right,
            right: right + row_h * 0.5,
            tail: true,
            top: end.pos.y,
            height: end.galley.size().y,
        };
    }
    let Some(row) = row else {
        // An empty row draws no text galley at all: nothing is there to measure, so the block can
        // only be checked against the row band, at the x every row's text starts at.
        let origin = rows
            .iter()
            .copied()
            .filter(|item| !is_number(item))
            .map(|item| item.pos.x)
            .reduce(f32::max)
            .unwrap_or_else(|| panic!("no row galley in the frame at {caret:?}"));
        return Cell {
            ch: ' ',
            left: origin,
            right: origin + row_h * 0.5,
            tail: true,
            top: caret.top(),
            height: caret.height(),
        };
    };

    let row_right = row.pos.x + row.galley.size().x;
    if caret.left() >= row_right - 0.6 {
        // `A` puts the caret after the last character, where hx paints a half block.
        return Cell {
            ch: ' ',
            left: row_right,
            right: row_right + row_h * 0.5,
            tail: true,
            top: row.pos.y,
            height: row.galley.size().y,
        };
    }
    let inside = vec2(caret.left() - row.pos.x + 0.5, row.galley.size().y * 0.5);
    let index: usize = row.galley.cursor_from_pos(inside).index.into();
    let text = row.galley.text();
    let count = text.chars().count();
    let ch = text.chars().nth(index).unwrap_or(' ');
    // The cell spans from this character's own insertion point to the next one's.
    let left = row.pos.x + row.galley.pos_from_cursor(egui::text::CCursor::new(index)).left();
    let right = if index + 1 < count {
        row.pos.x + row.galley.pos_from_cursor(egui::text::CCursor::new(index + 1)).left()
    } else {
        row_right
    };
    Cell { ch, left, right, tail: false, top: row.pos.y, height: row.galley.size().y }
}

/// Every painted caret must sit on the left edge of the glyph it covers.
pub(crate) fn assert_carets_land_on_glyphs(
    out: &egui::FullOutput, row_h: f32, what: &str,
) -> Vec<char> {
    let blocks = carets(out, row_h);
    assert!(!blocks.is_empty(), "{what}: a caret is painted");
    let mut covered = Vec::new();
    for block in blocks {
        let Cell { ch, left, right, tail, top, height } = cell_under(out, block, row_h);
        assert!(
            (block.left() - left).abs() < 0.6,
            "{what}: the block starts at {:.1} but its glyph '{ch}' starts at {left:.1}: {block:?}",
            block.left()
        );
        // The block covers the row's whole band, so its top is the row's top and its height is the
        // row height. A block that starts a few points higher than the text it covers is the
        // reader's "the caret sits one step too high".
        assert!(
            (block.top() - top).abs() < 0.6,
            "{what}: the block starts at y {:.1} but the row starts at y {top:.1}: {block:?}",
            block.top()
        );
        assert!(
            (block.height() - row_h).abs() < 0.6,
            "{what}: the block is {:.1} tall, not the row height {row_h}",
            block.height()
        );
        let _ = height;
        // The cell is one glyph wide, unless it is the half block at the end of the line.
        let widest = if tail { row_h * 0.5 } else { (right - left).max(row_h * 0.5) };
        assert!(
            block.right() <= left + widest + 0.6,
            "{what}: the block ends at {:.1}, past its glyph '{ch}' at {right:.1}",
            block.right()
        );
        covered.push(ch);
    }
    covered
}
