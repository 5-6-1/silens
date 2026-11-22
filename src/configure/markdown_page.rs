//! The editable page: the rendered side drawn from the same run list the map was built from.
//!
//! `egui_commonmark` draws a prettier page, but it keeps no link from what it painted back to the
//! source, so a click on it cannot become an edit. This page trades some typography for that link:
//! every block is drawn from `markdown_map`'s runs, so the rectangle that was painted and the byte
//! range behind it are one fact. Bold and italic are not synthesised — egui ships no bold face — so
//! what a run carries here is its *position* and its code/quote colouring.
//!
//! Drawn: headings, paragraphs, list items, quotes, code blocks and table rows. Tapping a block
//! returns the source byte under the pointer.

use egui::text::LayoutJob;
use egui::{FontFamily, FontId, TextFormat};

use crate::app::view::markdown_map::{self, Block, Kind, Style};

/// Whether the reader asked for this page instead of the library one. It lives in temp data
/// because the configuration that draws has no settings of its own; `App` sets it every frame.
pub(crate) fn set_wanted(ctx: &egui::Context, wanted: bool) {
    ctx.data_mut(|data| data.insert_temp(wanted_id(), wanted));
}
pub(crate) fn wanted(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(wanted_id()).unwrap_or(false))
}

/// The byte a tap landed on, waiting for `App` to act on it this frame.
pub(crate) fn tap(ctx: &egui::Context, at: usize) {
    ctx.data_mut(|data| data.insert_temp(tap_id(), at));
}

pub(crate) fn take_tap(ctx: &egui::Context) -> Option<usize> {
    ctx.data_mut(|data| data.remove_temp::<usize>(tap_id()))
}

fn wanted_id() -> egui::Id {
    egui::Id::unique("just-open/markdown-page")
}

fn tap_id() -> egui::Id {
    egui::Id::unique("just-open/markdown-tap")
}

/// Publish the text the page should draw: the live buffer, never the bytes on disk.
///
/// The page and its source are one document, so a page reading `Document` would show what was
/// saved rather than what the reader typed. `App` writes the snapshot every frame before the
/// renderer runs; the configuration has no way to reach the buffer itself.
pub(crate) fn publish_source(ctx: &egui::Context, text: Option<String>) {
    if let Some(text) = text {
        ctx.data_mut(|data| data.insert_temp(source_id(), text));
    } else {
        ctx.data_mut(|data| data.remove_temp::<String>(source_id()));
    }
}

/// The snapshot `publish_source` left, if any. A renderer with a buffer in front of it reads this
/// instead of the file's text; without one it falls back to the document.
pub(crate) fn published_source(ctx: &egui::Context) -> Option<String> {
    ctx.data(|data| data.get_temp::<String>(source_id()))
}

fn source_id() -> egui::Id {
    egui::Id::unique("just-open/markdown-source")
}

/// Draw the page and report the byte a click landed on.
pub(crate) fn page(
    ui: &mut egui::Ui, source: &str, size: f32, palette: &crate::theme::Palette,
) -> Option<usize> {
    let blocks = markdown_map::blocks(source);
    let mut tapped = None;
    let mut cells: Vec<&Block> = Vec::new();
    for block in &blocks {
        if block.kind == Kind::TableCell {
            cells.push(block);
            continue;
        }
        tapped = tapped.or(flush_cells(ui, &mut cells, size, palette));
        tapped = tapped.or(draw_block(ui, block, size, palette));
        ui.add_space(air(block.kind, size));
    }
    flush_cells(ui, &mut cells, size, palette).or(tapped)
}

/// A row of table cells: one wrapped line of small chips, each clickable on its own.
fn flush_cells(
    ui: &mut egui::Ui, cells: &mut Vec<&Block>, size: f32, palette: &crate::theme::Palette,
) -> Option<usize> {
    if cells.is_empty() {
        return None;
    }
    let mut tapped = None;
    ui.horizontal_wrapped(|ui| {
        for cell in cells.iter() {
            tapped = tapped.or(draw_cell(ui, cell, size, palette));
            ui.add_space(size * 0.5);
        }
    });
    cells.clear();
    tapped
}

fn draw_cell(
    ui: &mut egui::Ui, cell: &Block, size: f32, palette: &crate::theme::Palette,
) -> Option<usize> {
    let job = job_for(cell, size * 0.9, palette, true);
    let galley = ui.ctx().fonts_mut(|fonts| fonts.layout_job(job));
    let pad = egui::vec2(size * 0.4, size * 0.15);
    let size = galley.size() + pad * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let inner = rect.shrink2(pad);
    ui.painter().rect_filled(rect, crate::theme::radius_sm(), palette.code_surface());
    ui.painter().galley(inner.min, galley.clone(), palette.text);
    if !response.clicked() {
        return None;
    }
    let pointer = response.interact_pointer_pos()?;
    Some(byte_at(cell, &galley, pointer - inner.min))
}

fn draw_block(
    ui: &mut egui::Ui, block: &Block, size: f32, palette: &crate::theme::Palette,
) -> Option<usize> {
    let job = job_for(block, size, palette, false);
    let galley = ui.ctx().fonts_mut(|fonts| fonts.layout_job(job));
    let left = if block.kind == Kind::Quote { size * 0.6 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), galley.size().y),
        egui::Sense::click(),
    );
    if block.kind == Kind::Quote {
        let bar = egui::Rect::from_min_size(rect.min, egui::vec2(2.0, rect.height()));
        ui.painter().rect_filled(bar, 0.0, palette.border);
    }
    let origin = egui::pos2(rect.min.x + left, rect.min.y);
    ui.painter().galley(origin, galley.clone(), palette.text);
    if !response.clicked() {
        return None;
    }
    let pointer = response.interact_pointer_pos()?;
    // A list item draws a bullet that is not part of its text, so the character index shifts.
    Some(byte_at(block, &galley, pointer - origin))
}

/// The source byte a point inside a drawn block names.
///
/// The galley's character index is measured against the block's *visible* text, which is exactly
/// what `Block::source_at` expects — and a list item's bullet is not text, so its two characters
/// are taken off before the lookup.
pub(crate) fn byte_at(block: &Block, galley: &egui::Galley, inside: egui::Vec2) -> usize {
    let marker = if block.kind == Kind::Item { 2 } else { 0 };
    let offset = galley.cursor_from_pos(inside).index.0.saturating_sub(marker);
    block.source_at(offset)
}

/// One block as one job, run by run, so the galley's character positions are the block's.
fn job_for(block: &Block, size: f32, palette: &crate::theme::Palette, cell: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    let body = match block.kind {
        Kind::Heading(level) => size * (1.45 - 0.12 * f32::from(level.clamp(1, 4) - 1)),
        Kind::Code => size * 0.95,
        _ => size,
    };
    let plain = palette.text;
    if block.kind == Kind::Item {
        job.append(
            "• ",
            0.0,
            TextFormat {
                font_id: FontId::new(body, FontFamily::Proportional),
                color: palette.text2,
                ..Default::default()
            },
        );
    }
    for run in &block.runs {
        let code = run.style == Style::Code;
        let family = if code || block.kind == Kind::Code {
            FontFamily::Monospace
        } else {
            FontFamily::Proportional
        };
        let colour = match (code, block.kind) {
            (true, _) => palette.accent,
            (_, Kind::Quote) => palette.text2,
            _ => plain,
        };
        job.append(
            &run.text,
            0.0,
            TextFormat { font_id: FontId::new(body, family), color: colour, ..Default::default() },
        );
    }
    job.wrap.max_width = if cell || block.kind == Kind::Code {
        f32::INFINITY
    } else {
        crate::configure::markdown::PAGE_MEASURE
    };
    job
}

#[cfg(test)]
#[path = "markdown_page_tests.rs"]
mod tests;

fn air(kind: Kind, size: f32) -> f32 {
    match kind {
        Kind::Heading(_) => size * 0.75,
        Kind::Code | Kind::Quote | Kind::TableCell => size * 0.5,
        Kind::Item => size * 0.12,
        Kind::Paragraph => size * 0.5,
    }
}
