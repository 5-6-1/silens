//! Soft wrap: splitting a logical row into the visual lines it occupies.
#![allow(dead_code)] // the painter is wired in the next commit of this goal

//!
//! The rest of the viewer measures text with real font metrics (`viewer_metrics`), which is
//! right for the caret but far too slow to run over every row of a document. Wrapping needs
//! the *same answer* for painting, hit-testing and the scroll range, so it uses one cheap
//! model — a fixed advance per character class — and every consumer goes through this module.
//! That is what keeps the caret on the glyph it belongs to: one geometry, not two.
//!
//! The model is deliberately conservative: a chunk may be a little narrower than the space it
//! is given, never wider, so a row cannot spill out of the text area.

/// The advance of one character at this font size, by class.
///
/// Monospace ASCII is `0.6 em`; CJK and other wide characters are a full em box in most
/// monospace faces, which the viewer already assumes when it estimates how many characters
/// fit on a row.
pub(crate) fn advance(character: char, font_size: f32) -> f32 {
    if is_wide(character) { font_size } else { font_size * 0.6 }
}

/// East-Asian wide characters: the ranges the viewer treats as two cells.
pub(crate) fn is_wide(character: char) -> bool {
    matches!(character as u32,
        0x1100..=0x115F
        | 0x2E80..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1FAFF
        | 0x20000..=0x3FFFD)
}

/// Where each visual line of `line` starts, as a **character** index.
///
/// The returned vector always starts with `0`, so the number of visual lines is its length.
/// Text that fits is a single chunk, which is the unwrapped case.
pub(crate) fn chunk_starts(line: &str, usable: f32, font_size: f32) -> Vec<usize> {
    let mut starts = vec![0usize];
    if usable <= 0.0 || font_size <= 0.0 {
        return starts;
    }
    let mut width = 0.0;
    let mut column = 0usize;
    for (index, character) in line.chars().enumerate() {
        let advance = advance(character, font_size);
        // A wide character that would cross the edge starts the next visual line, unless it is
        // the first one on this line (then it simply overflows, which is unavoidable).
        if width + advance > usable && index > *starts.last().unwrap_or(&0) {
            starts.push(index);
            width = 0.0;
            let _ = column;
        }
        width += advance;
        column = index;
    }
    starts
}

/// How many visual lines one logical row occupies.
pub(crate) fn visual_lines(line: &str, usable: f32, font_size: f32) -> usize {
    chunk_starts(line, usable, font_size).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: f32 = 13.0;
    /// 10 ASCII characters per visual line at this size (0.6 em each).
    const WIDTH: f32 = 78.0;

    #[test]
    fn short_text_is_one_visual_line() {
        assert_eq!(chunk_starts("hello", WIDTH, SIZE), vec![0]);
        assert_eq!(visual_lines("hello", WIDTH, SIZE), 1);
    }

    #[test]
    fn an_empty_row_is_one_visual_line() {
        assert_eq!(chunk_starts("", WIDTH, SIZE), vec![0]);
    }

    #[test]
    fn long_ascii_wraps_every_ten_characters() {
        let line = "a".repeat(25);
        assert_eq!(chunk_starts(&line, WIDTH, SIZE), vec![0, 10, 20]);
    }

    #[test]
    fn chinese_characters_take_two_cells() {
        // A wide character is a full em (13 pt), so six fill 78 pt exactly and the seventh
        // starts a new visual line.
        let line = "中".repeat(7);
        assert_eq!(chunk_starts(&line, WIDTH, SIZE), vec![0, 6]);
    }

    #[test]
    fn a_row_that_fits_exactly_does_not_wrap() {
        let line = "a".repeat(10);
        assert_eq!(chunk_starts(&line, WIDTH, SIZE), vec![0], "10 × 7.8 = 78 fits");
    }

    #[test]
    fn a_zero_width_means_no_wrapping_at_all() {
        let line = "a".repeat(1000);
        assert_eq!(chunk_starts(&line, 0.0, SIZE), vec![0]);
    }

    #[test]
    fn the_chunks_cover_the_whole_row_without_gaps() {
        let line = "中文abc中文abc中文";
        let starts = chunk_starts(line, WIDTH, SIZE);
        let mut rebuilt = String::new();
        for (index, start) in starts.iter().enumerate() {
            let end = starts.get(index + 1).copied().unwrap_or(line.chars().count());
            rebuilt.extend(line.chars().skip(*start).take(end - start));
        }
        assert_eq!(rebuilt, line, "splitting must not lose or duplicate a character");
    }
}
