//! Cache for plain (unhighlighted) row galleys.
//!
//! Shaping a row costs about a millisecond, so caching by a fingerprint of its text, font, colour
//! and row height avoids reshaping unchanged rows. Rows with a syntax highlight job bypass this
//! cache: `viewer_rows` slices and lays out each visible highlighted row again every frame.

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Color32, FontId, Galley, Ui};

/// How many rows to remember; a screenful and a half is enough to scroll without thrashing.
const LIMIT: usize = 96;

/// Cached galleys, keyed by line number.
#[derive(Default)]
pub(crate) struct RowCache {
    rows: HashMap<usize, (u64, Arc<Galley>)>,
}

impl RowCache {
    /// The galley for `text` on `line`, shaping it only when the text changed.
    pub(crate) fn galley(
        &mut self, ui: &Ui, line: usize, text: &str, font: &FontId, colour: Color32,
        row_height: f32,
    ) -> Arc<Galley> {
        // The key covers everything that changes the shaped result. Keying by text alone
        // meant a face change reused galleys from the previous font until something else
        // happened to invalidate them.
        let key = hash_with(text, font, colour, row_height);
        if let Some((cached, galley)) = self.rows.get(&line)
            && *cached == key
        {
            return galley.clone();
        }
        let mut job = egui::text::LayoutJob::default();
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: colour,
                line_height: Some(row_height),
                ..Default::default()
            },
        );
        job.wrap.max_width = f32::INFINITY;
        let galley = ui.ctx().fonts_mut(|fonts| fonts.layout_job(job));
        if self.rows.len() >= LIMIT {
            self.rows.clear();
        }
        self.rows.insert(line, (key, galley.clone()));
        galley
    }

    /// Drop everything: the appearance or the font changed.
    pub(crate) fn clear(&mut self) {
        self.rows.clear();
    }
}

/// One glyph, shaped the way the rows shape theirs.
///
/// The caret inverts the character it covers by drawing that glyph again in the card colour. Laid
/// out with `layout_no_wrap` it got its own line height — smaller than the row's, since the rows
/// set `line_height` to the row height — so its baseline sat higher and the inverted character
/// floated above the text around it. Same job, same line height, one baseline.
pub(crate) fn glyph(
    ui: &egui::Ui, ch: char, font: &egui::FontId, colour: egui::Color32, row_height: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        ch.encode_utf8(&mut [0u8; 4]),
        0.0,
        egui::TextFormat {
            font_id: font.clone(),
            color: colour,
            line_height: Some(row_height),
            ..Default::default()
        },
    );
    job.wrap.max_width = f32::INFINITY;
    ui.ctx().fonts_mut(|fonts| fonts.layout_job(job))
}

/// A cheap key: the text plus the font, colour and row height it was shaped with.
///
/// `FontId` has no `Hash`, so its name and size are folded in by hand — that is the whole of
/// what decides a glyph run.
fn hash_with(text: &str, font: &FontId, colour: Color32, row_height: f32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    format!("{:?}", font.family).hash(&mut hasher);
    font.size.to_bits().hash(&mut hasher);
    colour.to_array().hash(&mut hasher);
    row_height.to_bits().hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_galley_is_not_reused_across_fonts() {
        // The bug this guards: keyed by text alone, a face change kept painting the old
        // font until something else invalidated the row.
        let ctx = egui::Context::default();
        let mut cache = RowCache::default();
        let mut widths = Vec::new();
        let _ = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
            for font in [
                egui::FontId::monospace(13.0),
                egui::FontId::new(13.0, egui::FontFamily::Proportional),
            ] {
                let galley = cache.galley(ui, 0, "MMMM", &font, Color32::WHITE, 19.5);
                widths.push(galley.size().x);
            }
        });
        assert!(
            (widths[0] - widths[1]).abs() > 0.5,
            "monospace and proportional text cannot measure the same: {widths:?}"
        );
    }
}
