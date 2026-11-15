//! Where a click lands: the canvas, the row under the pointer, and the drag-scroll rule.
//!
//! It lives apart from the keyboard so the geometry a click depends on has one home; wrap
//! also changes this file (a click resolves to a *visual* line) and nowhere else.

use egui::Rect;

use super::doc::Doc;

/// How many characters a screen can hold at this size, with slack.
///
/// A click needs the text under the pointer and nothing else; measuring a fixed 20 000 characters
/// was a second limit on where a click could land, on top of the one the scroll bar had.
fn window_chars(width: f32, font_size: f32) -> usize {
    ((width / (font_size * 0.5)).max(1.0) as usize).saturating_add(64)
}
pub(crate) struct Canvas {
    pub(crate) clip: Rect,
    pub(crate) gutter: f32,
    pub(crate) row_h: f32,
    pub(crate) font_size: f32,
    /// Scroll offset of the view, in pixels.
    pub(crate) offset: f32,
    /// Horizontal scroll of the text, in points.
    pub(crate) x_offset: f32,
    /// Screen-space top of the viewport.
    pub(crate) screen_top: f32,
    /// First visible row, and the padding above it: with these, a row's y is computed
    /// relative to the viewport instead of from the document's top (f32 loses 8 px a row
    /// at 80 million points).
    pub(crate) first: usize,
    pub(crate) top_pad: f32,
    pub(crate) lines: usize,
    /// The row drawn from part-way in, and where: `(row, start char, start byte, x)`.
    pub(crate) long: Option<(usize, usize, usize, f32)>,
}

impl Canvas {
    /// The geometry of one frame: everything the painter, the pointer and the caret share.
    pub(crate) fn new(
        clip: egui::Rect, gutter: f32, row_h: f32,
        settings: &super::viewer_settings::ViewSettings<'_>, first: usize, top_pad: f32,
        lines: usize,
    ) -> Self {
        Self {
            clip,
            gutter,
            row_h,
            font_size: settings.font_size,
            offset: settings.offset,
            x_offset: settings.x_offset,
            screen_top: clip.top(),
            first,
            top_pad,
            lines,
            long: None,
        }
    }

    /// Screen y of a row, through the single geometry function the rows themselves use.
    pub(crate) fn row_y(&self, line: usize) -> f32 {
        super::text_util::row_y(
            self.screen_top,
            self.top_pad,
            self.first,
            line,
            self.row_h,
            self.offset,
        )
    }

    /// Character index under a screen position.
    ///
    /// The column is found by measuring prefixes with the real font, the same way the
    /// row is drawn: an estimate put the click and the glyph ~15% apart on Chinese text.
    pub(crate) fn index_at(
        &self, ui: &egui::Ui, doc: &Doc, map: super::mapping::Mapping<'_>, y: f32, x: f32,
    ) -> usize {
        // Relative, for the same reason: the absolute product is quantised at huge rows.
        let first_top = self.first as f64 * self.row_h as f64;
        let down = (y - self.screen_top - self.top_pad) as f64 + (self.offset as f64 - first_top);
        let visual = self.first + (down / self.row_h as f64).floor().max(0.0) as usize;
        let visual = visual.min(self.lines.saturating_sub(1));
        if std::env::var_os("JUST_OPEN_CLICK").is_some() {
            eprintln!(
                "[click] y={y:.1} top={:.1} pad={:.1} first={} row_h={:.2} offset={:.1} visual={}",
                self.screen_top, self.top_pad, self.first, self.row_h, self.offset, visual
            );
        }
        // A visual line is a row when wrap is off, and a chunk of a row when it is on.
        let (row, base, bytes, end) = match map.wrap() {
            Some(map) => {
                let (row, chunk) = map.resolve(visual);
                let text = doc.line_text(row);
                let starts = super::wrap::chunk_starts(&text, map.usable(), map.metrics());
                let base = starts.get(chunk).copied().unwrap_or(0);
                let end = starts.get(chunk + 1).copied().unwrap_or_else(|| text.chars().count());
                (row, base, 0, end)
            }
            None => {
                // A row too long to draw from its first character is drawn from a step boundary;
                // the click is measured from the same place, or it would land at the start of the
                // row while the reader looks at its millionth column.
                let row = map.row(visual);
                let (base, bytes) = match self.long {
                    Some((long_row, start, at, _)) if long_row == row => (start, at),
                    _ => (0, 0),
                };
                (row, base, bytes, usize::MAX)
            }
        };
        // A window, not the row. On a file that is one 500 MB line this copied the row twice per
        // pointer event — the drag froze the window — and a click can only land on screen. The
        // window starts where the drawing starts, so its first character is column `base`.
        let chars = window_chars(self.clip.width(), self.font_size);
        let mut chunk: String = if base == 0 {
            doc.line_prefix(row, chars)
        } else {
            doc.row_chunk(row, bytes, chars).0
        };
        if end != usize::MAX {
            // A visual line is a *slice* of the row, not its beginning. Taking `end - base`
            // characters without skipping `base` measured the row's opening instead, so a
            // click on the second visual line of Chinese text landed on its second character:
            // ASCII has one width per character, so the wrong text measured the same and the
            // mistake was invisible there.
            chunk = visual_window(chunk, base, end);
        }
        // Measure with the size the row was drawn at: the configuration's, not a global copy.
        let font = egui::FontId::monospace(self.font_size);
        // The text is painted `x_offset` to the left, so a click has to add it back; a long row is
        // painted from its boundary, whose own x is subtracted the same way.
        let start_px = match self.long {
            Some((long_row, _, _, px)) if long_row == row && base != 0 => px,
            _ => 0.0,
        };
        let target = x - self.gutter + self.x_offset - start_px;
        let local = super::viewer_metrics::column_at(ui, &chunk, &font, target);
        doc.index_of(row, base + local)
    }
}

/// One visual line's text, cut out of the row window that starts at column zero.
fn visual_window(window: String, base: usize, end: usize) -> String {
    window.chars().skip(base).take(end.saturating_sub(base)).collect()
}

/// Rows to scroll for a pointer at `y`, when a drag has left the view.
///
/// The further outside the pointer is, the faster it scrolls — that is what turns a drag
/// past the edge into a usable selection instead of ~1000 rows/second.
pub(crate) fn scroll_rows(canvas: &Canvas, y: f32) -> Option<i32> {
    let overshoot = if y < canvas.clip.top() {
        canvas.clip.top() - y
    } else if y > canvas.clip.bottom() {
        y - canvas.clip.bottom()
    } else {
        return None;
    };
    if overshoot <= 0.0 {
        return None;
    }
    let rows = (overshoot / canvas.row_h).ceil().clamp(1.0, 40.0);
    let direction = if y < canvas.clip.top() { -1 } else { 1 };
    Some(direction * rows as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas() -> Canvas {
        Canvas {
            clip: Rect::from_min_max(egui::pos2(0.0, 100.0), egui::pos2(500.0, 600.0)),
            gutter: 30.0,
            row_h: 20.0,
            font_size: 13.0,
            offset: 0.0,
            x_offset: 0.0,
            screen_top: 100.0,
            first: 0,
            top_pad: 0.0,
            lines: 1000,
            long: None,
        }
    }

    #[test]
    fn inside_the_view_asks_for_nothing() {
        assert_eq!(scroll_rows(&canvas(), 300.0), None);
    }

    #[test]
    fn the_further_out_the_faster_it_scrolls() {
        // 10 px past the bottom is one row; 200 px is ten; huge overshoot is capped.
        assert_eq!(scroll_rows(&canvas(), 610.0), Some(1));
        assert_eq!(scroll_rows(&canvas(), 800.0), Some(10));
        assert_eq!(scroll_rows(&canvas(), 99_999.0), Some(40));
        assert_eq!(scroll_rows(&canvas(), -10_000.0), Some(-40));
    }

    #[test]
    fn dragging_above_the_view_scrolls_up() {
        assert_eq!(scroll_rows(&canvas(), 80.0), Some(-1));
        assert_eq!(scroll_rows(&canvas(), 0.0), Some(-5));
    }
    #[test]
    fn a_click_maps_back_to_its_row_far_down_a_huge_file() {
        // The same f32 trap the painter had: at row 4 million, `line * row_h` is quantised.
        let row_h = 19.5;
        let first = 4_145_700usize;
        let mut canvas = canvas();
        canvas.row_h = row_h;
        canvas.first = first;
        canvas.offset = first as f32 * row_h;
        for line in [first, first + 1, first + 17, first + 32] {
            let y = canvas.row_y(line) + 2.0;
            let drawn = canvas.row_h;
            let mapped = (y - canvas.screen_top - canvas.top_pad) as f64
                + (canvas.offset as f64 - first as f64 * drawn as f64);
            let row = canvas.first + (mapped / drawn as f64).floor().max(0.0) as usize;
            assert_eq!(row, line, "row {line} mapped back to {row}");
        }
    }
    #[test]
    fn a_click_on_a_wrapped_continuation_lands_in_that_chunk() {
        // One row of 60 characters, wrapped at 20 characters per visual line.
        let doc = Doc::new("a".repeat(60));
        let font_size = 13.0;
        // A hair over twenty characters, so the boundary is not a floating-point tie.
        let usable = 20.5 * font_size * 0.6;
        let mut map = crate::app::wrap_map::WrapMap::new(
            usable,
            crate::app::wrap::Metrics::estimate(font_size),
            1,
        );
        map.extend(&doc, 1);
        assert_eq!(map.total(), 3, "60 characters at 20 a line");
        let ctx = egui::Context::default();
        let mut canvas = canvas();
        canvas.lines = map.total();
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            for (visual, expected) in [(0usize, 0usize), (1, 20), (2, 40)] {
                let y = canvas.screen_top + visual as f32 * canvas.row_h + 2.0;
                let index = canvas.index_at(
                    ui,
                    &doc,
                    crate::app::mapping::Mapping::new(Some(&map), None),
                    y,
                    canvas.gutter + 1.0,
                );
                assert_eq!(
                    doc.line_col(index).1,
                    expected,
                    "visual line {visual} starts at character {expected}"
                );
            }
        });
    }

    #[test]
    fn without_wrap_a_click_is_the_plain_row_under_the_pointer() {
        let doc = Doc::new("first\nsecond\n".to_owned());
        let ctx = egui::Context::default();
        let canvas = canvas();
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            let y = canvas.screen_top + canvas.row_h + 2.0;
            let index = canvas.index_at(
                ui,
                &doc,
                crate::app::mapping::Mapping::plain(),
                y,
                canvas.gutter + 1.0,
            );
            assert_eq!(doc.line_col(index), (1, 0), "the second row, first column");
        });
    }

    /// The report: after wrapping, the first character of a continuation line could not be
    /// selected. The click measured a slice of the row — but the slice was taken from the row's
    /// *beginning*, so a wide character at the head of the row decided where a click on a narrow
    /// continuation landed. English was exact because there every character is one cell wide.
    #[test]
    fn a_wrapped_line_is_measured_from_its_own_first_character() {
        assert_eq!(visual_window("abcdefgh".to_owned(), 3, 6), "def");
        assert_eq!(visual_window("中文字符".to_owned(), 2, 4), "字符");
        // A window that does not reach the chunk is empty, not the row's head.
        assert_eq!(visual_window("abc".to_owned(), 2, 9), "c");
    }
}
