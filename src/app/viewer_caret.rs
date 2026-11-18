//! The caret: where it goes this frame, and scrolling it back into view.
//!
//! It used to live in `viewer_cues`, one arithmetic slip away from the rows it sits on; a
//! separate module makes the shared geometry (`text_util::row_y`) the only way to place it.

use super::doc::Doc;
use super::viewer_cues::caret_x;

/// Where the caret is drawn from this frame.
pub(crate) struct Caret {
    pub(crate) clip: egui::Rect,
    pub(crate) gutter: f32,
    pub(crate) row_h: f32,
    pub(crate) first: super::coords::Visual,
    pub(crate) top: f32,
    pub(crate) offset: f32,
    pub(crate) max_x: f32,
    pub(crate) x_offset: f32,
}

impl Caret {
    /// Screen y of a row, through the one geometry function the text and the band use.
    ///
    /// The block used to be placed as `top + (row - first) * row_h - offset`, which subtracts
    /// the scroll *twice*: the band and the glyphs were right, and the caret floated up by a
    /// whole page as soon as the reader scrolled — the further they scrolled, the further off.
    fn row_y(&self, line: super::coords::Visual) -> f32 {
        super::text_util::row_y(
            self.clip.top(),
            self.top - self.clip.top(),
            self.first,
            line,
            self.row_h,
            self.offset,
        )
    }
}

/// Draw the caret and, when it moved, scroll it into view horizontally.
///
/// The reveal runs on the read-only side too: a search jumps the caret to the hit, and without
/// it the hit sat off screen to the right — the highlight was there, just not in view.
pub(crate) fn caret(
    ui: &egui::Ui, painter: &egui::Painter, doc: &Doc,
    settings: &super::viewer_settings::ViewSettings<'_>, long: Option<(usize, usize, usize, f32)>,
    (place, follow, font): (Caret, bool, &egui::FontId),
) -> f32 {
    let (line, column) = doc.line_col(doc.caret());
    let x = caret_x(ui, doc, settings, long, place.gutter, place.x_offset, font);
    let x_offset = if follow {
        super::viewer_xscroll::reveal(place.clip, x, place.x_offset, place.max_x, 24.0)
    } else {
        place.x_offset
    };
    // hx's normal mode has no thin line: the cursor is a block over the character it sits on,
    // and at the end of a line it is a half block.
    if settings.editable {
        let visual = settings.mapping().visual_of_doc(
            doc,
            super::coords::Row::of(line),
            super::coords::Column::of(column),
        );
        let y = place.row_y(visual);
        let block = super::helix_run::block_caret(ui.ctx());
        // hx never draws the cursor at the range's exclusive end. `doc_selection_highlights` in
        // `helix-term/src/ui/editor.rs` splits every range into a selection span and a one-cell
        // cursor span: forward (`head > anchor`) the cursor cell is `prev_grapheme(head)..head`,
        // reverse it is `head..next_grapheme(head)`, and the selection span stops at that cell.
        // So the block sits on `range.cursor(text)`, always on the row that character is on —
        // no special case for linewise ranges, which is what the earlier heuristic invented.
        let selection = doc.selection();
        let cursor = match selection {
            Some((anchor, head)) if head > anchor => doc.prev_char(head),
            _ => doc.caret(),
        };
        let next = doc.next_char(cursor);
        let glyph = if next == cursor {
            0.0
        } else {
            let ch = doc.slice(cursor, next).chars().next().unwrap_or(' ');
            ui.fonts_mut(|fonts| fonts.glyph_width(font, ch))
        };
        let (width, colour) = if block {
            if glyph > 0.5 {
                (glyph, settings.palette.accent)
            } else {
                (place.row_h * 0.5, settings.palette.accent)
            }
        } else {
            (1.5, settings.palette.text)
        };
        // `caret_x` was asked about the document caret, which for a forward range is one character
        // past the cursor cell: step back over exactly that glyph.
        let x = if cursor != doc.caret() {
            x - ui.fonts_mut(|fonts| {
                let ch = doc.slice(cursor, doc.caret()).chars().next().unwrap_or(' ');
                fonts.glyph_width(font, ch)
            })
        } else {
            x
        };
        let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, place.row_h));
        painter.rect_filled(rect, 1.0, colour);
        // hx's block cursor inverts the character under it: the cell keeps its glyph and swaps the
        // two colours. The glyph is placed through the same call the rows use (`painter.galley`
        // with the galley's top-left at the row's y), never through `painter.text` with its own
        // alignment — that laid the glyph out a few pixels higher than the row it belongs to.
        if block && glyph > 0.5 {
            let ch = doc.slice(cursor, next).chars().next().unwrap_or(' ');
            let galley = ui.fonts_mut(|fonts| {
                fonts.layout_no_wrap(ch.to_string(), font.clone(), settings.palette.card)
            });
            painter.galley(egui::pos2(rect.left(), y), galley, settings.palette.card);
        }
        // The extra selections `C` and `s` make are real: hx draws one block per range, so the
        // reader can see how many cursors a command will act on.
        for range in super::helix_run::others(ui.ctx()) {
            let at = range.cursor(doc);
            let (line, column) = doc.line_col(at);
            let visual = settings.mapping().visual_of_doc(
                doc,
                super::coords::Row::of(line),
                super::coords::Column::of(column),
            );
            let y = place.row_y(visual);
            let row = doc.index_of(line, 0);
            let before = doc.slice(row, at);
            let x = place.gutter
                + ui.fonts_mut(|fonts| {
                    fonts.layout_no_wrap(before.to_owned(), font.clone(), colour).size().x
                })
                - x_offset;
            let next = doc.next_char(at);
            let glyph = if next == at {
                place.row_h * 0.5
            } else {
                let ch = doc.slice(at, next).chars().next().unwrap_or(' ');
                ui.fonts_mut(|fonts| fonts.glyph_width(font, ch))
            };
            let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(glyph, place.row_h));
            // The copies are a shade lighter than the primary cursor: hx keeps one selection
            // primary, and the reader needs to see which block a lone command will use.
            painter.rect_filled(rect, 1.0, settings.palette.accent.gamma_multiply(0.4));
            painter.rect_stroke(
                rect,
                1.0,
                egui::Stroke::new(1.0, settings.palette.accent.gamma_multiply(0.6)),
                egui::StrokeKind::Inside,
            );
        }
    }
    x_offset
}

#[cfg(test)]
mod caret_tests {
    use super::*;

    fn place(first: usize, offset: f32) -> Caret {
        let clip = egui::Rect::from_min_max(egui::pos2(0.0, 100.0), egui::pos2(500.0, 600.0));
        Caret {
            clip,
            gutter: 30.0,
            row_h: 19.5,
            first: super::super::coords::Visual::of(first),
            top: clip.top() + 6.0,
            offset,
            max_x: 0.0,
            x_offset: 0.0,
        }
    }

    #[test]
    fn the_block_and_the_band_agree_at_every_scroll_position() {
        // The report: after scrolling, the caret block floated above the row the reader clicked,
        // further the more they had scrolled, while the text and the band stayed put. The block
        // was placed as `top + (row - first) * row_h - offset`, which takes the scroll off twice.
        for (first, offset) in
            [(0usize, 0.0f32), (27, 534.3), (500, 9_753.0), (200_000, 3_900_000.0)]
        {
            let place = place(first, offset);
            for row in first..first + 20 {
                let block = place.row_y(super::super::coords::Visual::of(row));
                let band = super::super::text_util::row_y(
                    place.clip.top(),
                    6.0,
                    place.first,
                    super::super::coords::Visual::of(row),
                    place.row_h,
                    offset,
                );
                assert!(
                    (block - band).abs() < 0.01,
                    "row {row} at first {first}, offset {offset}: block {block}, band {band}"
                );
                // And it must sit on the page, not a page above it: the top row may be half
                // scrolled out, so one row of slack is the right allowance.
                assert!(
                    block >= place.clip.top() - place.row_h && block < place.clip.bottom(),
                    "row {row} drawn at {block}, outside {:?}",
                    place.clip
                );
            }
        }
    }
}
