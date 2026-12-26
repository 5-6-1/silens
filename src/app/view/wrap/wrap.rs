//! Soft wrap: splitting a logical row into the visual lines it occupies.
//!
//! Wrapping needs the *same answer* for painting, hit-testing and the scroll range, so it uses one
//! model of character widths and every consumer goes through this module. That is what keeps the
//! caret on the glyph it belongs to: one geometry, not two.
//!
//! The model is measured from the real font rather than assumed from its size: a family change
//! keeps the size but changes the widths, and a fixed `0.6 em` assumption then wrapped where the
//! old font needed and let the new one overflow the right edge.
//! Before a row has measured metrics, `Metrics::estimate` falls back to `0.6 em` narrow and
//! `1 em` wide.

/// How wide a character is in the current font, in points, by class.
///
/// Two classes because that is what the layout needs: ordinary text advances by one amount and
/// CJK by another, and both are measured from the font itself.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Metrics {
    /// Advance of ordinary (narrow) characters.
    pub(crate) narrow: f32,
    /// Advance of East-Asian wide characters.
    pub(crate) wide: f32,
}

impl Metrics {
    /// The fallback when no font has been measured: `0.6 em` and `1 em`, the proportions egui's
    /// default monospace face has.
    pub(crate) fn estimate(font_size: f32) -> Self {
        let narrow = font_size * super::text_util::ADVANCE_EM;
        Self { narrow, wide: font_size }
    }

    /// How far the cursor moves after this character.
    pub(crate) fn advance(&self, character: char) -> f32 {
        if super::visual_width::is_wide(character) {
            self.wide.max(self.narrow)
        } else {
            self.narrow
        }
    }

    /// Whether two measurements would lay text out the same way.
    pub(crate) fn same_as(&self, other: &Self) -> bool {
        (self.narrow - other.narrow).abs() < 0.05 && (self.wide - other.wide).abs() < 0.05
    }
}

/// Where each visual line of `line` starts, as a **character** index.
///
/// The returned vector always starts with `0`, so the number of visual lines is its length. Text
/// that fits is a single chunk, which is the unwrapped case.
pub(crate) fn chunk_starts(line: &str, usable: f32, metrics: Metrics) -> Vec<usize> {
    let mut starts = vec![0usize];
    if usable <= 0.0 {
        return starts;
    }
    let mut width = 0.0;
    for (index, character) in line.chars().enumerate() {
        let advance = metrics.advance(character);
        // A character that would cross the edge starts the next visual line, unless it is the
        // first one on this line (then it simply overflows, which is unavoidable).
        if width + advance > usable && index > *starts.last().unwrap_or(&0) {
            starts.push(index);
            width = 0.0;
        }
        width += advance;
    }
    starts
}

/// The chunk holding `column`: the last boundary not past it, or the first chunk.
pub(crate) fn chunk_at(starts: &[usize], column: usize) -> usize {
    starts.iter().rposition(|start| *start <= column).unwrap_or(0)
}

/// How many visual lines one logical row occupies.
pub(crate) fn visual_lines(line: &str, usable: f32, metrics: Metrics) -> usize {
    chunk_starts(line, usable, metrics).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: f32 = 13.0;
    /// Ten ASCII characters fit one visual line at this size (0.6 em each).
    const WIDTH: f32 = 78.0;

    fn metrics() -> Metrics {
        Metrics::estimate(SIZE)
    }

    #[test]
    fn short_text_is_one_visual_line() {
        assert_eq!(chunk_starts("hello", WIDTH, metrics()), vec![0]);
        assert_eq!(visual_lines("hello", WIDTH, metrics()), 1);
    }

    #[test]
    fn an_empty_row_is_one_visual_line() {
        assert_eq!(chunk_starts("", WIDTH, metrics()), vec![0]);
    }

    #[test]
    fn long_ascii_wraps_every_ten_characters() {
        let line = "a".repeat(25);
        assert_eq!(chunk_starts(&line, WIDTH, metrics()), vec![0, 10, 20]);
    }

    #[test]
    fn chinese_characters_take_two_cells() {
        // A wide character is a full em (13 pt), so six fill 78 pt exactly and the seventh
        // starts a new visual line.
        let line = "中".repeat(7);
        assert_eq!(chunk_starts(&line, WIDTH, metrics()), vec![0, 6]);
    }

    #[test]
    fn a_row_that_fits_exactly_does_not_wrap() {
        let line = "a".repeat(10);
        assert_eq!(chunk_starts(&line, WIDTH, metrics()), vec![0], "10 × 7.8 = 78 fits");
    }

    #[test]
    fn a_zero_width_means_no_wrapping_at_all() {
        let line = "a".repeat(1000);
        assert_eq!(chunk_starts(&line, 0.0, metrics()), vec![0]);
    }

    #[test]
    fn the_chunks_cover_the_whole_row_without_gaps() {
        let line = "中文abc中文abc中文";
        let starts = chunk_starts(line, WIDTH, metrics());
        let mut rebuilt = String::new();
        for (index, start) in starts.iter().enumerate() {
            let end = starts.get(index + 1).copied().unwrap_or(line.chars().count());
            rebuilt.extend(line.chars().skip(*start).take(end - start));
        }
        assert_eq!(rebuilt, line, "splitting must not lose or duplicate a character");
    }

    #[test]
    fn a_wider_font_wraps_earlier() {
        // The bug this pins: the model came from the size alone, so a wider family kept the old
        // split points and its text ran past the right edge.
        let line = "a".repeat(40);
        let narrow = chunk_starts(&line, WIDTH, metrics());
        let wide = chunk_starts(&line, WIDTH, Metrics { narrow: 11.0, wide: 13.0 });
        assert!(wide.len() > narrow.len(), "{wide:?} vs {narrow:?}");
    }

    #[test]
    fn measurements_compare_themselves() {
        let one = Metrics::estimate(13.0);
        assert!(one.same_as(&Metrics::estimate(13.0)));
        assert!(!one.same_as(&Metrics::estimate(14.0)));
        assert!(!one.same_as(&Metrics { narrow: 9.0, wide: 13.0 }));
    }
}
