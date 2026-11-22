//! The editable page: the rendered side drawn from the same run list the map was built from.
//!
//! `egui_commonmark` draws a prettier page, but it keeps no link from what it painted back to the
//! source, so a click on it cannot become an edit. This page trades some typography for that link:
//! every block is drawn from `markdown_map`'s runs, so the rectangle that was painted and the byte
//! range behind it are one fact. Bold and italic are not synthesised — egui ships no bold face — so
//! what a run carries here is its *position* and its code/quote colouring.
//!
//! Drawn: headings, paragraphs, list items (with their task boxes), quotes, code blocks, images
//! and table rows. Tapping a block returns the source byte under the pointer.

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

/// A cheap fingerprint of the text a page is about to draw.
///
/// The viewer keys its parse cache by an id, and that id used to carry the *document's* size —
/// the file's, which does not move when the buffer is edited. Keying it by the text instead is
/// what makes the page follow the buffer.
pub(crate) fn fingerprint(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Draw the page and report the byte a click landed on.
pub(crate) fn page(
    ui: &mut egui::Ui, source: &str, size: f32, palette: &crate::theme::Palette,
    directory: Option<&std::path::Path>,
) -> Option<usize> {
    // The caller puts the page beside the outline, in a *horizontal* row, and a block list drawn
    // straight into that row lays every block out to the right of the last one. The page owns its
    // own column, so it opens one however narrow the parent's remaining space is.
    ui.vertical(|ui| blocks_ui(ui, source, size, palette, directory)).inner
}

fn blocks_ui(
    ui: &mut egui::Ui, source: &str, size: f32, palette: &crate::theme::Palette,
    directory: Option<&std::path::Path>,
) -> Option<usize> {
    let blocks = markdown_map::blocks(source);
    let mut tapped = None;
    let mut cells: Vec<&Block> = Vec::new();
    let mut row = 0;
    for block in &blocks {
        if block.kind == Kind::TableCell {
            // A new row flushes the one before it, so a table keeps its lines instead of running
            // every cell of the table together.
            if row != block.row && !cells.is_empty() {
                tapped = tapped.or(flush_cells(ui, &mut cells, size, palette));
            }
            row = block.row;
            cells.push(block);
            continue;
        }
        tapped = tapped.or(flush_cells(ui, &mut cells, size, palette));
        row = 0;
        tapped = tapped.or(draw_block(ui, block, size, palette, directory));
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
    directory: Option<&std::path::Path>,
) -> Option<usize> {
    // An image is drawn as a picture, so there is no text to hit.
    if let Some(path) = image_path(block, directory) {
        // A URI, not a Windows path: the loader wants forward slashes and three of them after the
        // scheme for an absolute path.
        let uri = format!("file:///{}", path.display().to_string().replace('\\', "/"));
        ui.add(
            egui::Image::new(uri)
                .max_width(crate::configure::markdown::PAGE_MEASURE)
                .max_height(size * 24.0)
                .corner_radius(crate::theme::radius_sm()),
        );
        return None;
    }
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

/// The picture a block stands for, when its first run is an image that exists on disk.
///
/// A relative address is resolved against the page's own directory: that is how a document with
/// its pictures beside it renders.
fn image_path(block: &Block, directory: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    let url = block.runs.iter().find_map(|run| run.url.as_deref())?;
    // The page is handed the source with its relative targets already rewritten to file URIs
    // (`file:///D:/docs/a.png`), which is not a path on its own.
    let url = url.strip_prefix("file://").unwrap_or(url);
    let url = match url.strip_prefix('/') {
        Some(rest) if rest.get(1..2) == Some(":") => rest,
        _ => url,
    };
    let lower = url.to_ascii_lowercase();
    if !matches!(
        lower.rsplit('.').next()?,
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "svg"
    ) {
        return None;
    }
    let path = std::path::Path::new(url);
    let path = if path.is_absolute() { path.to_path_buf() } else { directory?.join(path) };
    path.is_file().then_some(path)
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
        // A task item's box is drawn in the bullet's place, and both are two characters wide, so
        // the character index a click produces still lines up with the block's text.
        let bullet = match block.task {
            Some(true) => "☑ ",
            Some(false) => "☐ ",
            None => "• ",
        };
        job.append(
            bullet,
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
        let family = match run.style {
            // Emphasis is a face, not a colour: a bold word has to look bold, or the page and the
            // source disagree about what the reader is looking at.
            _ if code || block.kind == Kind::Code => FontFamily::Monospace,
            Style::Bold => FontFamily::Name("bold".into()),
            Style::Italic => FontFamily::Name("italic".into()),
            _ => FontFamily::Proportional,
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
