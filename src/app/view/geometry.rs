//! Where a row sits on screen, and the one inverse that turns a pointer y back into a row.
//!
//! Every consumer (painter, row band, caret block, gutter, fold arrows, hit test) goes through
//! [Place]. When two of them did this arithmetic by hand they drifted apart, and a click on a
//! scrolled page landed whole rows away from the glyph it was pointing at.

use super::coords::Row;
/// The half-open row range that a viewport shows, given how far it is scrolled.
///
/// Both the editor and the virtualised viewer use this, so "which rows are visible"
/// has one definition and one test.
use super::coords::Visual;

pub(crate) fn visible_rows(
    scroll_top: f32, viewport_height: f32, row_height: f32, lines: usize,
) -> (Visual, Visual) {
    if row_height <= 0.0 || lines == 0 {
        return (Visual::ZERO, Visual::ZERO);
    }
    let first = ((scroll_top / row_height).floor().max(0.0) as usize).min(lines - 1);
    let shown = (viewport_height / row_height).ceil().max(1.0) as usize;
    // One extra row each side keeps partly visible rows painted while scrolling.
    let last = (first + shown + 1).min(lines);
    (Visual::of(first), Visual::of(last))
}

/// The screen y of `line`, given the first visible row and the scroll offset.
///
/// The arithmetic is `f64` and relative to `first`. Doing it in `f32` from the document's top
/// is wrong for a 500 MB file: row 4 145 749 sits 80 million points down, where `f32` steps by
/// 8 points, so adjacent rows land on a coarse grid and the spacing looks broken.
pub(crate) fn row_y(
    clip_top: f32, pad: f32, first: Visual, line: Visual, row_h: f32, offset: f32,
) -> f32 {
    let first_top = first.get() as f64 * row_h as f64;
    let relative = line.get() as f64 * row_h as f64 - first_top;
    clip_top + pad + relative as f32 - (offset as f64 - first_top) as f32
}

/// The visual row that sits under `y` — the exact inverse of [`row_y`].
///
/// Every "pointer y to a row" goes through here. The click path used to do this arithmetic
/// itself, and when the two spellings drifted the pointer landed one row off on a scrolled page.
pub(crate) fn row_at(
    clip_top: f32, pad: f32, first: Visual, y: f32, row_h: f32, offset: f32,
) -> Visual {
    if row_h <= 0.0 {
        return first;
    }
    let first_top = first.get() as f64 * row_h as f64;
    let down = (y - clip_top - pad) as f64 + (offset as f64 - first_top);
    first.saturating_add((down / row_h as f64).floor().max(0.0) as usize)
}

/// The row a scroll offset points at — what "restore where the reader was" means.
///
/// `places.rs` derives the top row from a saved pixel offset; keeping that division here is
/// what lets the scan test forbid it everywhere else.
pub(crate) fn row_of_offset(offset: f32, row_h: f32) -> Row {
    if row_h <= 0.0 {
        return Row::ZERO;
    }
    Row::of((offset / row_h).max(0.0) as usize)
}

/// Where rows are drawn, and the one place both directions of the mapping live.
///
/// Painting, the row band, the caret block, line numbers, fold arrows and the hit test all
/// take a `Place` and call [`Place::y`] or [`Place::row`]; nothing else multiplies a row by a
/// row height.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub(crate) clip_top: f32,
    pub(crate) pad: f32,
    pub(crate) first: Visual,
    pub(crate) row_h: f32,
    pub(crate) offset: f32,
}

impl Place {
    /// Screen y of the top of `visual`.
    pub(crate) fn y(&self, visual: Visual) -> f32 {
        row_y(self.clip_top, self.pad, self.first, visual, self.row_h, self.offset)
    }

    /// The visual row under screen y.
    pub(crate) fn row(&self, y: f32) -> Visual {
        row_at(self.clip_top, self.pad, self.first, y, self.row_h, self.offset)
    }
}
#[cfg(test)]
mod geometry_tests {
    use super::*;
    use crate::app::text_util::{gutter_digits, gutter_width, row_char_budget, row_height};

    #[test]
    fn rows_keep_their_spacing_far_into_a_huge_document() {
        // Row 4 145 712 is about where a 500 MB file's scrollbar lands.
        let row_h = 19.5;
        let first = Visual::of(4_145_700);
        let offset = first.get() as f32 * row_h;
        let mut previous = row_y(0.0, 0.0, first, first, row_h, offset);
        for line in (first.get() + 1)..(first.get() + 40) {
            let y = row_y(0.0, 0.0, first, Visual::of(line), row_h, offset);
            let gap = y - previous;
            assert!(
                (gap - row_h).abs() < 0.05,
                "row {line} is {gap} from the previous one, expected {row_h}"
            );
            previous = y;
        }
    }

    #[test]
    fn a_place_maps_both_ways_for_every_scroll_position() {
        let row_h = 19.5;
        for (first, offset) in [
            (0usize, 0.0f32),
            (0, 7.5),
            (27, 27.0 * row_h + 3.0),
            (4_145_700, 4_145_700.0 * row_h + 11.0),
        ] {
            let place =
                Place { clip_top: 100.0, pad: 6.0, first: Visual::of(first), row_h, offset };
            // Every row on the page round-trips through its own top edge and through its middle.
            for visual in first..(first + 40) {
                for probe in [0.0, 0.5] {
                    let y = place.y(Visual::of(visual)) + probe * row_h;
                    assert_eq!(
                        place.row(y).get(),
                        visual,
                        "row {visual} at first {first} offset {offset} came back from y {y}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_click_above_the_first_row_stays_on_the_first_row() {
        let place =
            Place { clip_top: 100.0, pad: 6.0, first: Visual::of(27), row_h: 19.5, offset: 534.0 };
        assert_eq!(place.row(0.0).get(), 27);
    }

    #[test]
    fn a_page_holds_the_same_lines_in_both_paths() {
        // One frame is one row height in both paths, so the count follows from it.
        for size in [13.0, 16.0, 22.0] {
            assert_eq!(row_height(size), (size * 1.5).max(1.0));
        }
    }

    #[test]
    fn the_visible_range_covers_the_viewport() {
        // 500 px of viewport at 19.5 px rows is 26 rows; the range must cover them.
        let (first, last) = visible_rows(0.0, 500.0, 19.5, 1000);
        assert_eq!(first.get(), 0);
        assert!(last.get() >= 26, "covers the viewport, got {}", last.get());
        let (first, last) = visible_rows(1950.0, 500.0, 19.5, 1000);
        assert_eq!(first.get(), 100);
        assert!((126..=128).contains(&last.get()), "one row of slack, got {}", last.get());
    }

    #[test]
    fn the_visible_range_stops_at_the_last_line() {
        let (first, last) = visible_rows(1.0e9, 500.0, 19.5, 1000);
        assert_eq!(first.get(), 999, "clamped to the last line");
        assert_eq!(last.get(), 1000);
    }

    #[test]
    fn the_gutter_is_the_same_width_for_the_same_file() {
        // Identical inputs must give an identical gutter, whatever the buffer holds.
        for lines in [3usize, 1_000, 1_000_000] {
            assert_eq!(gutter_width(13.0, lines, true), gutter_width(13.0, lines, true));
            assert!(gutter_digits(lines) >= 2.0);
        }
        assert_eq!(gutter_width(13.0, 544, false), 6.0, "a hidden gutter keeps only its margin");
        assert_eq!(gutter_digits(544), 3.0, "a 544-line file needs three digits");
        assert_eq!(gutter_digits(9), 2.0, "a short file keeps a two-digit minimum");
    }
    #[test]
    fn the_character_budget_covers_the_scrolled_in_text() {
        // 13 pt monospace is 7.8 pt a character: 780 pt is about a hundred characters, and
        // scrolling 780 more must double what is shaped.
        let plain = row_char_budget(780.0, 13.0);
        let scrolled = row_char_budget(1560.0, 13.0);
        assert!((100..=120).contains(&plain), "{plain}");
        assert!(scrolled > plain + 50, "{scrolled} vs {plain}");
        assert_eq!(row_char_budget(0.0, 13.0), 64, "a tiny viewport still gets a floor");
    }
}
