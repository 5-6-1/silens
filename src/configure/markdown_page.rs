//! The editable page: the rendered side drawn from the same run list the map was built from.
//!
//! `egui_commonmark` draws a prettier page, but it keeps no link from what it painted back to the
//! source, so a click on it cannot become an edit. This page trades some typography for that link:
//! every block is drawn from `markdown_map`'s runs, so the rectangle that was painted and the byte
//! range behind it are one fact. Bold and italic are not synthesised — egui ships no bold face — so
//! what a run carries here is its *position* and its code/quote colouring.
//!
//! Drawn: headings, paragraphs, list items (with their task boxes), quotes, code blocks, images
//! and table rows. A click on a word reports the source byte behind it, which is what makes the
//! page an editing surface rather than a picture.

use egui::text::LayoutJob;
use egui::{FontFamily, FontId, TextFormat};

use crate::app::view::markdown_map::{self, Block, Kind, Style};

/// What a click on the page asked for.
///
/// A click on a letter names the source byte behind it (the page is an editing surface, not a
/// picture); a click on a task box asks for the box to be flipped, which is a write and therefore
/// travels to the shell as a command instead of happening here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tap {
    Text(usize),
    Task(usize),
}

/// Draw the page and report what a click on it asked for.
pub(crate) fn page(
    ui: &mut egui::Ui, source: &str, size: f32, palette: &crate::theme::Palette,
    directory: Option<&std::path::Path>,
) -> Option<Tap> {
    // The caller puts the page beside the outline, in a *horizontal* row, and a block list drawn
    // straight into that row lays every block out to the right of the last one. The page owns its
    // own column, so it opens one however narrow the parent's remaining space is.
    ui.vertical(|ui| blocks_ui(ui, source, size, palette, directory)).inner
}

fn blocks_ui(
    ui: &mut egui::Ui, source: &str, size: f32, palette: &crate::theme::Palette,
    directory: Option<&std::path::Path>,
) -> Option<Tap> {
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
) -> Option<Tap> {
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
) -> Option<Tap> {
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
    Some(Tap::Text(byte_at(cell, &galley, pointer - inner.min)))
}

fn draw_block(
    ui: &mut egui::Ui, block: &Block, size: f32, palette: &crate::theme::Palette,
    directory: Option<&std::path::Path>,
) -> Option<Tap> {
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
    // A task item's box is interactive: hover says so, and a click asks the shell to flip the
    // brackets in the source. Nothing is painted at rest, so the page looks the same as before.
    let task = block.kind == Kind::Item && block.task.is_some();
    let mut boxed_clicked = false;
    if task {
        let hit = box_rect(&galley, origin);
        let boxed = ui.interact(
            hit,
            ui.scope_id().with(("markdown-task", block.source.start)),
            egui::Sense::click(),
        );
        if boxed.hovered() {
            ui.painter().rect_filled(hit, crate::theme::radius_sm(), crate::theme::hover());
        }
        // The box is registered after the block, so it is the widget the pointer lands on; asking
        // the block's own response would leave a click on the box unanswered.
        boxed_clicked = boxed.clicked();
    }
    ui.painter().galley(origin, galley.clone(), palette.text);
    if boxed_clicked {
        return Some(Tap::Task(block.source.start));
    }
    if !response.clicked() {
        return None;
    }
    let pointer = response.interact_pointer_pos()?;
    let inside = pointer - origin;
    if task && in_box(&galley, inside) {
        return Some(Tap::Task(block.source.start));
    }
    // A list item draws a bullet that is not part of its text, so the character index shifts.
    Some(Tap::Text(byte_at(block, &galley, inside)))
}

/// The two cells a task box occupies, in page coordinates.
pub(crate) fn box_rect(galley: &egui::Galley, min: egui::Pos2) -> egui::Rect {
    let left = galley.pos_from_cursor(egui::text::CCursor::new(0)).left();
    let right = galley.pos_from_cursor(egui::text::CCursor::new(2)).left();
    egui::Rect::from_min_max(min + egui::vec2(left, 0.0), min + egui::vec2(right, galley.size().y))
}

/// Whether a point inside the block falls on the box rather than on its text.
pub(crate) fn in_box(galley: &egui::Galley, inside: egui::Vec2) -> bool {
    inside.x <= galley.pos_from_cursor(egui::text::CCursor::new(2)).left()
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
    // A fence is the one place the page knows its own grammar: the editor already colours code, so
    // the block is drawn with that same job instead of one flat monospace run.
    if block.kind == Kind::Code
        && let Some(job) = fence_job(block, size, palette)
    {
        return job;
    }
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

/// A code fence, coloured by the highlighter the editor uses for the same palette.
///
/// The job has to keep the block's own text byte for byte, or a click would still map to the source
/// through a galley that no longer matches it: syntect is asked for the text as one buffer and every
/// section keeps its colour, with the page's own line height and face forced back on.
fn fence_job(block: &Block, size: f32, palette: &crate::theme::Palette) -> Option<LayoutJob> {
    let font = FontId::new(size * 0.95, FontFamily::Monospace);
    let mut job = crate::highlight::fence_job(&block.text(), block.lang.as_deref(), font, palette)?;
    if job.text != block.text() {
        return None;
    }
    for section in &mut job.sections {
        section.format.line_height = None;
        section.format.font_id = FontId::new(size * 0.95, FontFamily::Monospace);
    }
    job.wrap.max_width = f32::INFINITY;
    Some(job)
}

#[cfg(test)]
#[path = "markdown_page_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "markdown_golden_tests.rs"]
mod golden_tests;

fn air(kind: Kind, size: f32) -> f32 {
    match kind {
        Kind::Heading(_) => size * 0.75,
        Kind::Code | Kind::Quote | Kind::TableCell => size * 0.5,
        Kind::Item => size * 0.12,
        Kind::Paragraph => size * 0.5,
    }
}
