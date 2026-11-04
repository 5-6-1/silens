//! Per-row layout cache.
//!
//! Shaping a row costs ~1 ms; a keystroke changes one row but the frame re-shaped all of the
//! visible ones (~30), which is why typing a large file felt heavy. Rows are cached by their
//! text, so a keystroke re-shapes exactly the row that changed.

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
        let key = hash(text);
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

/// A cheap content hash; the cache only needs to notice a change, not survive collisions
/// between different fonts (the cache is cleared when those change).
fn hash(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}
