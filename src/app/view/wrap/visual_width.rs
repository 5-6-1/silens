//! Display cells: the width a character takes on screen, for movements that aim by sight.
//!
//! hx's `move_vertically` reads its column from `visual_offset_from_block` and maps it back with
//! `char_idx_at_visual_block_offset` (`helix-core/src/movement.rs`), so its aim is a count of
//! display cells, not characters. Counting characters instead walked the block sideways on every
//! mixed-script line: six cells into `中文测试` is its fourth character, six cells into `abcdefgh`
//! is its seventh, and `j` between them has to land on the same screen column.
//!
//! The table below is the East Asian Wide/Fullwidth set plus the zero-width marks a text viewer
//! meets. It is deliberately not the whole Unicode data file: this app draws with a monospace face
//! and a CJK fallback, where a wide glyph takes two cells, a combining mark none, a tab four, and
//! everything else one.

/// What a tab counts for. hx defaults to four, and so does this app's indent unit.
pub(crate) const TAB_CELLS: usize = 4;

/// The cells `ch` occupies when drawn.
pub(crate) fn cells(ch: char) -> usize {
    match ch {
        '\t' => TAB_CELLS,
        _ if combining(ch) => 0,
        _ if is_wide(ch) => 2,
        _ => 1,
    }
}

/// Whether `ch` occupies two cells.
///
/// The one table for East-Asian width. `wrap` kept a second, coarser copy beside it, and the two
/// disagreed on characters like 〈 and 〉 (0x2329–0x232A): the column arithmetic here counted them
/// one cell while the wrap estimator counted two, so the two halves of the same line disagreed
/// about where a column was.
pub(crate) fn is_wide(ch: char) -> bool {
    let c = ch as u32;
    matches!(
        c,
        0x1100..=0x115F
            | 0x2329..=0x232A
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1B000..=0x1B001
            | 0x1F300..=0x1F64F
            | 0x1F900..=0x1F9FF
            | 0x20000..=0x3FFFD
    )
}

fn combining(ch: char) -> bool {
    let c = ch as u32;
    matches!(c, 0x0300..=0x036F | 0x200B..=0x200F | 0x20D0..=0x20F0 | 0xFE00..=0xFE0F)
}

/// The cells `text` occupies.
pub(crate) fn width(text: &str) -> usize {
    text.chars().map(cells).sum()
}

/// The byte offset of the character that holds the given cell of `line`, counting from its start.
///
/// A column past the end of the line stays on the line, on its last character — the reader asked
/// for a column the text does not reach, and hx lands at the end rather than on the break.
pub(crate) fn index(line: &str, column: usize) -> usize {
    let mut at = 0;
    let mut seen = 0;
    for ch in line.chars() {
        let span = cells(ch);
        if seen + span > column {
            return at;
        }
        seen += span;
        at += ch.len_utf8();
    }
    line.char_indices().next_back().map_or(0, |(last, _)| last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_glyph_takes_two_cells() {
        assert_eq!(width("中文测试"), 8);
        assert_eq!(width("abcdefgh"), 8);
        assert_eq!(width("中a"), 3);
    }

    /// The wrap estimator and the column arithmetic read one table; the two disagreed on the
    /// angle brackets of a CJK quote, which is how a caret ended up inside the last glyph.
    #[test]
    fn the_wrap_estimator_agrees_with_the_cell_table() {
        let metrics = crate::app::view::wrap::Metrics::estimate(13.0);
        for ch in ['中', '〈', '〉', 'あ', 'a', ' ', '\u{FF01}'] {
            let two = cells(ch) == 2;
            let advance = metrics.advance(ch);
            assert_eq!(
                advance > metrics.advance('a'),
                two,
                "{ch:?}: cells says {two}, the estimator advances {advance}"
            );
        }
    }

    #[test]
    fn a_tab_takes_the_indent_step_and_a_mark_none() {
        assert_eq!(width("\t"), TAB_CELLS);
        assert_eq!(width("a\u{0301}"), 1, "a combining accent rides on its base");
    }

    #[test]
    fn a_column_lands_inside_the_wide_glyph_that_holds_it() {
        let line = "中文测试";
        assert_eq!(index(line, 0), 0);
        assert_eq!(index(line, 1), 0, "the second cell of 中 is still 中");
        assert_eq!(index(line, 3), 3);
        assert_eq!(index(line, 6), 9);
    }

    #[test]
    fn a_column_past_the_text_stays_on_its_last_character() {
        assert_eq!(index("ab", 6), 1);
        assert_eq!(index("", 3), 0);
    }
}
