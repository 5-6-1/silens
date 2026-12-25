//! The page laid out by egui itself, so a rectangle is what the window allocated and not what a
//! prediction said it would be.
//!
//! Everything here asks a real `Ui` to place a run; the answer is recorded for pointing at,
//! selecting and editing, which is the whole reason the flow exists.

use super::flow::{Drawn, Shape, Sheet};
use super::map;

/// Lay the page out by handing every run to egui, and record where egui put it.
///
/// This is the same answer `flow::drawn` gives, obtained the way the page itself works: each run
/// becomes a widget, so its rectangle is the one egui allocated rather than one we predicted, and
/// the height of a block is what the line actually took.
pub(crate) fn laid(ui: &mut egui::Ui, sheet: &Sheet, blocks: &[map::Block]) -> Vec<Drawn> {
    let width = sheet.width;
    let family = sheet.family.clone();
    let body = sheet.body;
    let origin = sheet.origin;
    let palette = sheet.palette;
    let mut placed = Vec::new();
    let mut y = origin.y;
    let table = super::flow_table::laid(ui.ctx(), blocks, &family, body);
    let mut table_base: Option<f32> = None;
    for (index, block) in blocks.iter().enumerate() {
        if matches!(block.kind, map::Kind::TableCell) {
            let base = *table_base.get_or_insert(y + Shape::of(block, body).gap);
            let offset = egui::vec2(origin.x, base);
            if let Some(content) = table.cells.get(index).and_then(|cell| *cell) {
                let content = content.translate(offset);
                let cell = table
                    .boxes
                    .get(index)
                    .and_then(|cell| *cell)
                    .map(|cell| cell.translate(offset));
                let size = body;
                // A run is placed at its own measured width, not the whole cell: a wide cell then
                // cannot move the columns of the row under it, and the alignment of the cell is
                // what decides where inside the column that width starts.
                let mut laid = Vec::new();
                for run in &block.runs {
                    laid.push((run, galley_of(ui.ctx(), run, &family, size)));
                }
                let total = laid.iter().map(|(_, galley)| galley.size().x).sum::<f32>();
                let mut at = super::flow_table::place(content, total, block.align);
                for (run, galley) in laid {
                    let put = egui::Rect::from_min_size(at, galley.size());
                    ui.put(put, label_for(run, &family, size, palette));
                    at.x = put.max.x;
                    placed.push(Drawn {
                        run: run.clone(),
                        rect: put,
                        block: index,
                        galley: Some(galley),
                        cell,
                    });
                }
            }
            y = base + table.height_of(index);
            continue;
        }
        if table_base.take().is_some() {
            // A table ends with a rule; the block under it keeps the air every block keeps from
            // its neighbour, or that rule reads as an underline of the list below.
            y += body * 0.9;
        }
        let shape = Shape::of(block, body);
        y += shape.gap;
        if let Some((picture, bottom)) =
            super::flow_picture::draw(ui, sheet, block, index, egui::pos2(origin.x, y))
        {
            placed.push(picture);
            y = bottom + shape.gap * 0.6;
            continue;
        }
        let mut block_origin = origin.x;
        let mut block_width = width;
        if block.kind == map::Kind::Code {
            let anchor = super::flow_code::start(ui, block, index, egui::pos2(origin.x, y), width);
            super::flow_code_row::row(ui, block, anchor.rect, sheet.source, sheet.palette);
            // The code sits directly under the row that names it: the fence's own padding is what
            // separates them, and adding air here pushed the first line down away from its label.
            // The row sits `TOP` points down inside its paper; the code follows its bottom edge.
            y += anchor.rect.height() + super::flow_code::TOP;
            block_origin += 10.0;
            block_width = (block_width - 20.0).max(40.0);
            placed.push(anchor);
            let (body, bottom) = super::flow_code::body(
                ui,
                block,
                index,
                egui::pos2(block_origin, y),
                block_width,
                shape.size,
            );
            placed.push(body);
            y = bottom + shape.gap * 0.6;
            continue;
        }
        if block.kind == map::Kind::Quote {
            placed.push(super::flow_quote::start(index, egui::pos2(origin.x, y), width));
            block_origin += 14.0;
            block_width = (block_width - 22.0).max(40.0);
        }
        let top = y;
        let list_indent = block.list.as_ref().map_or(0.0, |list| list.indent as f32 * 8.0);
        let indent = super::flow::gutter(block, shape.size);
        if let Some(text) = super::flow::marker(block) {
            let galley = galley_of_text(ui.ctx(), text, &family, shape.size);
            let rect = egui::Rect::from_min_size(
                egui::pos2(origin.x + list_indent, y),
                egui::vec2(galley.size().x, shape.size.max(galley.size().y)),
            );
            // The dot and the ring are drawn in a square at the gutter's start, so their left
            // edge lines up with the `1` of an ordered item; the recorded run keeps the glyph's
            // own box, which is what a click is measured against.
            let boxed = egui::Rect::from_min_size(
                egui::pos2(origin.x + list_indent, y),
                egui::vec2(shape.size, shape.size.max(galley.size().y)),
            );
            // The marker is a bullet or a task box, so it has to be painted, not only recorded.
            // A task box is drawn rather than typed: its character falls back to a square.
            match block.task {
                Some(checked) => super::flow_task::draw(ui, boxed, checked, palette),
                None => match super::flow::marker(block) {
                    // A bullet is a dot the page draws: `•` is whatever the font carries, which is
                    // smaller and dimmer than the dot the approved page showed.
                    Some("• ") => super::flow_marker::draw(ui, boxed, false, palette),
                    Some("◦ ") => super::flow_marker::draw(ui, boxed, true, palette),
                    _ => ui.painter().galley(boxed.min, galley.clone(), palette.text3),
                },
            }
            placed.push(Drawn {
                run: map::Run {
                    text: text.to_owned(),
                    source: block.source.start..block.source.start,
                    style: map::Style::Plain,
                    url: None,
                    picture: None,
                },
                rect,
                block: index,
                galley: Some(galley),
                cell: None,
            });
        }
        if block.runs.is_empty() {
            let rect = egui::Rect::from_min_size(
                egui::pos2(origin.x + list_indent + indent, y),
                egui::vec2(width - list_indent - indent, shape.size),
            );
            // An item with no text is still a line the reader can type on, and what they type
            // belongs after the marker: a caret at the start of the line would write in front of
            // the bullet and turn the item back into plain text.
            let content = super::prefix::marker(sheet.source, block.source.start)
                .map_or(block.source.start, |marker| marker.end);
            placed.push(Drawn {
                run: map::Run {
                    text: String::new(),
                    source: content..content,
                    style: map::Style::Plain,
                    url: None,
                    picture: None,
                },
                rect,
                block: index,
                galley: None,
                cell: None,
            });
            y += shape.size + shape.gap * 0.6;
            continue;
        }
        // The runs of a block are handed to a wrapping line, so egui breaks the line and reports
        // the rectangle of every run it placed; the height of the block is what the line took.
        let area = egui::Rect::from_min_size(
            egui::pos2(block_origin + list_indent + indent, y),
            egui::vec2((block_width - list_indent - indent).max(40.0), f32::INFINITY),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
        let mut here = Vec::new();
        let room = (block_width - list_indent - indent).max(40.0);
        let line = child.horizontal_wrapped(|ui| {
            // The runs of one sentence are drawn as separate labels; egui would otherwise put its
            // item spacing between them and every style change would read as a space in the text.
            ui.spacing_mut().item_spacing.x = 0.0;
            for run in &block.runs {
                // A line break the source wrote ends the line here: the next run starts a new one,
                // and the break itself keeps a rectangle at the start of the line it opened, so the
                // caret that sits just after it is drawn on that line rather than on the old one.
                if super::breaks::is_break(run) {
                    ui.end_row();
                    let at = ui.next_widget_position();
                    let rect = egui::Rect::from_min_size(at, egui::vec2(0.0, shape.size));
                    here.push((run.clone(), rect, false));
                    continue;
                }
                // A picture in the middle of a sentence takes its own room in the line, so the
                // words around it are placed after it instead of over it.
                if let Some(rect) = super::flow_picture::inline(ui, run, sheet, room) {
                    here.push((run.clone(), rect, true));
                    continue;
                }
                let response = match super::skew::needs(run) {
                    true => {
                        let galley = galley_of(ui.ctx(), run, &family, shape.size);
                        let (rect, response) =
                            ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                        super::skew::paint_at(ui, rect, &galley, palette);
                        response
                    }
                    false => ui.add(label_for(run, &family, shape.size, palette)),
                };
                here.push((run.clone(), response.rect, false));
            }
        });
        for (run, rect, picture) in here {
            // A picture has no text to point into: its rectangle is what a click lands on, and the
            // whole construct is what gets selected.
            // A line break has no glyph either: its rectangle is where the line ended.
            let galley = (!picture && !super::breaks::is_break(&run))
                .then(|| galley_of(ui.ctx(), &run, &family, shape.size));
            placed.push(Drawn { run, rect, block: index, galley, cell: None });
        }
        let bottom = line.response.rect.bottom().max(top + shape.size);
        y = bottom + shape.gap * 0.6;
    }
    placed
}

/// Draw a page that was already laid out, without measuring anything again.
///
/// Typing does not re-project the page: the reader keeps looking at the shape the last projection
/// gave them, and the caret moves over it. This pass puts the galleys the layout already made back
/// on screen, and redraws the boxes, dots and pictures the same rectangles asked for.
pub(crate) fn paint(ui: &mut egui::Ui, drawn: &[Drawn], blocks: &[map::Block], sheet: &Sheet) {
    let palette = sheet.palette;
    // A long page keeps thousands of runs below the window, and drawing those is the whole cost of
    // a repaint. The band is the clip grown by a hair so a run half over the edge still draws.
    let window = ui.clip_rect().expand(4.0);
    for run in drawn {
        if !run.rect.intersects(window) {
            continue;
        }
        if let Some(block) = blocks.get(run.block)
            && block.kind == map::Kind::Code
            && run.galley.is_none()
            && run.run.picture.is_none()
            && run.rect.height() > 0.0
        {
            super::flow_code_row::row(ui, block, run.rect, sheet.source, palette);
            continue;
        }
        if run.run.text.starts_with(['☐', '☑']) {
            let checked = run.run.text.starts_with('☑');
            super::flow_task::draw(ui, run.rect, checked, palette);
            continue;
        }
        if run.run.text == "• " || run.run.text == "◦ " {
            super::flow_marker::draw(ui, run.rect, run.run.text == "◦ ", palette);
            continue;
        }
        if run.run.picture.is_some() {
            super::flow_picture::cached(ui, run, sheet);
            continue;
        }
        if let Some(galley) = &run.galley {
            match super::skew::needs(&run.run) {
                true => {
                    super::skew::paint_at(ui, run.rect, galley, palette);
                    if super::flow_link::opens_something(&run.run) {
                        super::flow_link::underline(ui.painter(), run.rect, palette.link);
                    }
                }
                false if super::flow_link::opens_something(&run.run) => {
                    ui.painter().galley(run.rect.min, galley.clone(), palette.link);
                    super::flow_link::underline(ui.painter(), run.rect, palette.link);
                }
                false => {
                    ui.put(run.rect, egui::Label::new(galley.clone()).selectable(false));
                }
            }
        }
    }
}

/// A run as a label in the face its style asks for.
fn label_for(
    run: &map::Run, family: &egui::FontFamily, size: f32, palette: &crate::theme::Palette,
) -> egui::Label {
    let face = face_of(run, family, size);
    let colour = super::flow_link::ink(run, palette);
    let mut text = egui::RichText::new(run.text.clone()).font(face).color(colour);
    if run.style == map::Style::Strike {
        text = text.strikethrough();
    }
    if super::flow_link::opens_something(run) {
        text = text.underline();
    }
    egui::Label::new(text).wrap_mode(egui::TextWrapMode::Extend).selectable(false)
}

/// The face a run is set in.
///
/// egui has one weight per family, so `strong()` only asks for a stronger colour — a bold word
/// needs a family of its own. `src/app/ui/appearance/fonts.rs` registers `bold` / `italic` as real faces with
/// the bold CJK face behind them, which is what keeps 中文 bold inside a sentence.
fn face_of(run: &map::Run, family: &egui::FontFamily, size: f32) -> egui::FontId {
    match run.style {
        // Inline code is the body size: the monospace face already sets it apart from the
        // sentence around it, and shrinking it only made the one word worth reading hardest.
        map::Style::Code => egui::FontId::monospace(size),
        map::Style::Bold => egui::FontId::new(size, egui::FontFamily::Name("bold".into())),
        map::Style::Italic => egui::FontId::new(size, egui::FontFamily::Name("italic".into())),
        map::Style::BoldItalic => {
            egui::FontId::new(size, egui::FontFamily::Name("bolditalic".into()))
        }
        _ => egui::FontId::new(size, family.clone()),
    }
}

pub(crate) fn galley_of(
    ctx: &egui::Context, run: &map::Run, family: &egui::FontFamily, size: f32,
) -> std::sync::Arc<egui::Galley> {
    let face = face_of(run, family, size);
    ctx.fonts_mut(|fonts| {
        fonts.layout_job(egui::text::LayoutJob::simple(
            run.text.clone(),
            face,
            egui::Color32::PLACEHOLDER,
            f32::INFINITY,
        ))
    })
}

fn galley_of_text(
    ctx: &egui::Context, text: &str, family: &egui::FontFamily, size: f32,
) -> std::sync::Arc<egui::Galley> {
    ctx.fonts_mut(|fonts| {
        fonts.layout_job(egui::text::LayoutJob::simple(
            text.to_owned(),
            egui::FontId::new(size, family.clone()),
            egui::Color32::PLACEHOLDER,
            f32::INFINITY,
        ))
    })
}

#[cfg(test)]
#[path = "flow_draw_tests.rs"]
mod tests;
