//! The caret: where it goes this frame.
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
    pub(crate) x_offset: f32,
}

impl Caret {
    /// Screen y of a row, through the one geometry function the text and the band use.
    ///
    /// The block used to be placed as `top + (row - first) * row_h - offset`, which subtracts
    /// the scroll *twice*: the band and the glyphs were right, and the caret floated up by a
    /// whole page as soon as the reader scrolled — the further they scrolled, the further off.
    pub(crate) fn row_y(&self, line: super::coords::Visual) -> f32 {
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

/// Draw the caret.
///
/// The horizontal scroll it needs was already decided by the caller, before the rows were
/// painted: revealing here drew the block over text from the old scroll position.
///
/// What the decision needs, gathered so the caller passes one value.
pub(crate) struct Follow<'a> {
    pub(crate) clip: egui::Rect,
    pub(crate) gutter: f32,
    pub(crate) x_offset: f32,
    pub(crate) max_x: f32,
    pub(crate) long: Option<(usize, usize, usize, f32)>,
    pub(crate) font: &'a egui::FontId,
}

/// The horizontal scroll this frame wants, so the caret is on screen.
///
/// Decided before a single row is drawn: revealing the caret from inside the drawing left the rows
/// painted at the old scroll position, so a jump to the end of a long line put the block over text
/// that was no longer under it.
pub(crate) fn hscroll(
    ui: &egui::Ui, doc: &Doc, settings: &super::viewer_settings::ViewSettings<'_>, caret: usize,
    follow: Follow<'_>,
) -> f32 {
    let Follow { clip, gutter, x_offset, max_x, long, font } = follow;
    if settings.wrap_enabled {
        return x_offset;
    }
    let at = super::helix_state::caret(ui.ctx(), doc).max(caret.min(doc.len()));
    let wanted =
        caret_x(ui, doc, at, settings, long, super::viewer_cues::Origin { gutter, x_offset }, font);
    super::viewer_xscroll::reveal(clip, wanted, x_offset, max_x, 24.0)
}

pub(crate) fn caret(
    ui: &egui::Ui, painter: &egui::Painter, doc: &Doc,
    settings: &super::viewer_settings::ViewSettings<'_>, long: Option<(usize, usize, usize, f32)>,
    (place, font): (Caret, &egui::FontId),
) {
    // hx never draws the cursor at the range's exclusive end. `doc_selection_highlights` in
    // `helix-term/src/ui/editor.rs` splits every range into a selection span and a one-cell cursor
    // span at `range.cursor(text)`: forward that is the last covered character, reverse the head,
    // and there is no special case for linewise ranges. The helix range is the only thing that
    // knows the direction, so ask it — reading the document's own selection back lost the
    // direction (`sync` mirrors a reverse range in document order) and put the block one cell off.
    let cursor = super::helix_state::caret(ui.ctx(), doc);
    let (line, column) = doc.line_col(cursor);
    let origin = super::viewer_cues::Origin { gutter: place.gutter, x_offset: place.x_offset };
    let x = caret_x(ui, doc, cursor, settings, long, origin, font);
    // A caret blinks, the way every editor's does, and a keystroke brings it back solid: one that
    // is dark at the moment a key is pressed makes the reader think the key was lost. The Markdown
    // page has done this for a while; drawing a steady one here meant two carets in one window
    // depending on which configuration the file opened in (m32564).
    let lit = if settings.caret {
        let focused = ui.input(|input| input.focused);
        let typed = ui.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Text(_) | egui::Event::Key { .. }))
        });
        match settings.woken {
            // Only a focused window blinks: an unfocused one keeps the caret lit and stops asking
            // to be repainted twice a second.
            Some(_) if !focused => true,
            Some(woken) => {
                let now = ui.input(|input| input.time);
                let (lit, left) = woken.beat(now, cursor, typed);
                ui.ctx().request_repaint_after(left);
                lit
            }
            None => true,
        }
    } else {
        false
    };
    // hx's normal mode has no thin line: the cursor is a block over the character it sits on,
    // and at the end of a line it is a half block.
    if settings.caret && lit {
        let visual = settings.mapping().visual_of_doc(
            doc,
            super::coords::Row::of(line),
            super::coords::Column::of(column),
        );
        let y = place.row_y(visual);
        let block = super::helix_run::block_caret(ui.ctx());
        let next = doc.next_char(cursor);
        let glyph = if next == cursor {
            0.0
        } else {
            let ch = doc.slice(cursor, next).chars().next().unwrap_or(' ');
            ui.fonts_mut(|fonts| fonts.glyph_width(font, ch))
        };
        let (width, colour) = if block {
            let ink = settings.palette.cursor();
            if glyph > 0.5 { (glyph, ink) } else { (place.row_h * 0.5, ink) }
        } else {
            (1.5, settings.palette.text)
        };
        let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, place.row_h));
        painter.rect_filled(rect, 1.0, colour);
        // hx's block cursor inverts the character under it: the cell keeps its glyph and swaps the
        // two colours. The glyph is placed through the same call the rows use (`painter.galley`
        // with the galley's top-left at the row's y), never through `painter.text` with its own
        // alignment — that laid the glyph out a few pixels higher than the row it belongs to.
        if block && glyph > 0.5 {
            let ch = doc.slice(cursor, next).chars().next().unwrap_or(' ');
            // One layout for the rows and for this glyph: same font, same line height. Laid out
            // on its own it got a shorter line box, so its baseline sat higher and the inverted
            // character floated above the text beside it.
            let galley =
                super::viewer_cache::glyph(ui, ch, font, settings.palette.card, place.row_h);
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
            // The same measurement the primary uses: a prefix's own total width drifts from where
            // the row's glyphs land, which showed up as an extra block sitting 0.8 px right of the
            // character it covers.
            let x = caret_x(ui, doc, at, settings, long, origin, font);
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
            painter.rect_filled(rect, 1.0, settings.palette.cursor().gamma_multiply(0.4));
            painter.rect_stroke(
                rect,
                1.0,
                egui::Stroke::new(1.0, settings.palette.cursor().gamma_multiply(0.6)),
                egui::StrokeKind::Inside,
            );
        }
    }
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
