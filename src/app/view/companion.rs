//! The source column beside a rendered page.
//!
//! A page configuration draws something other than the bytes; this column draws the bytes, so a
//! reader can check a mark without leaving the page. It takes its width out of the body, exactly as
//! the outline column does — a card over the text would hide the very line being compared.
//!
//! It is read-only for now: the switch, the column and the truth of the bytes come first, and
//! typing in it needs a second set of the view's caches (see `docs/companion-column.md`).

use egui::Ui;

use crate::theme;

/// The share of the body the source column asks for, and the window in which it lives.
pub(crate) const SHARE: f32 = 0.42;
/// Below this the code is not readable, so the column never asks for less.
pub(crate) const MIN_WIDTH: f32 = 260.0;
/// Above this it stops taking more: a wider column only stretches lines out of the reader's reach.
pub(crate) const MAX_WIDTH: f32 = 520.0;
/// How many lines the column will draw in one frame. A page is read one screen at a time; a
/// million-line file must not turn the comparison into a stall.
pub(crate) const MAX_LINES: usize = 4000;

/// The width the source column takes out of the body.
/// The width the reader dragged the column to, or the share a fresh column gets.
///
/// A dragged width is remembered as is (clamped to the same bounds) so that the divider does not
/// spring back the moment it is released.
pub(crate) fn width_from(total: f32, picked: Option<f32>) -> f32 {
    match picked {
        Some(width) => width.clamp(MIN_WIDTH, MAX_WIDTH.min(total * 0.7)),
        None => width(total),
    }
}

pub(crate) fn width(total: f32) -> f32 {
    (total * SHARE).clamp(MIN_WIDTH, MAX_WIDTH).min((total * 0.55).max(0.0))
}

/// Whether the reader asked for the source beside the page.
///
/// Published by the shell each frame (it is a window-level switch, not a page-level one), so a
/// page drawn in a test — where nobody published anything — simply has no source column.
pub(crate) fn publish(ctx: &egui::Context, wanted: bool) {
    ctx.data_mut(|data| data.insert_temp(id(), wanted));
}

pub(crate) fn wanted(ctx: &egui::Context) -> bool {
    ctx.data_mut(|data| data.get_temp::<bool>(id()).unwrap_or(false))
}

fn id() -> egui::Id {
    egui::Id::unique("just-open/compare")
}

/// The byte each line starts at. A line ends at a `\n`, which stays part of that line.
pub(crate) fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (at, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(at + 1);
        }
    }
    starts
}

/// Draw the source column and answer the line the reader clicked, if any.
pub(crate) fn show(ui: &mut Ui, width: f32, text: &str, palette: &theme::Palette) -> Option<usize> {
    let inner = ui.available_rect_before_wrap().with_max_x(ui.cursor().left() + width);
    let mut column = ui.new_child(
        egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)),
    );
    column.set_clip_rect(inner);
    column.painter().vline(inner.left(), inner.y_range(), egui::Stroke::new(1.0, palette.border));
    let starts = line_starts(text);
    let shown = starts.len().min(MAX_LINES);
    let size = 12.5_f32;
    let row_h = (size * 1.5).round();
    let gutter = (shown.max(1) as f32).log10().floor() * size * 0.62 + 14.0;
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("source-companion").auto_shrink([false, false]).show(
        &mut column,
        |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), row_h * shown as f32),
                egui::Sense::click(),
            );
            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
            let font = egui::FontId::monospace(size);
            let painter = ui.painter();
            for row in 0..shown {
                let top = rect.top() + row as f32 * row_h;
                let from = starts[row];
                let to = starts.get(row + 1).copied().unwrap_or(text.len());
                let line = text[from..to].trim_end_matches(['\n', '\r']);
                painter.text(
                    egui::pos2(rect.left() + 4.0, top),
                    egui::Align2::LEFT_TOP,
                    format!("{}", row + 1),
                    font.clone(),
                    palette.gutter,
                );
                painter.text(
                    egui::pos2(rect.left() + gutter, top),
                    egui::Align2::LEFT_TOP,
                    line,
                    font.clone(),
                    palette.text,
                );
            }
            if shown < starts.len() {
                painter.text(
                    egui::pos2(rect.left() + gutter, rect.bottom() + 2.0),
                    egui::Align2::LEFT_TOP,
                    format!("（只画了前 {} 行，共 {} 行）", shown, starts.len()),
                    font.clone(),
                    palette.gutter,
                );
            }
            if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
            {
                let row =
                    (((pos.y - rect.top()) / row_h).floor() as usize).min(shown.saturating_sub(1));
                clicked = Some(starts[row]);
            }
        },
    );
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_never_takes_more_than_half_the_page() {
        assert_eq!(width(600.0), MIN_WIDTH, "a narrow body still gets the least readable width");
        assert!((width(1200.0) - 504.0).abs() < 0.01);
        assert_eq!(width(4000.0), MAX_WIDTH, "a wide body stops at the cap");
    }

    #[test]
    fn every_line_starts_where_the_last_one_ended() {
        assert_eq!(line_starts(""), vec![0]);
        assert_eq!(line_starts("a\nbb\n"), vec![0, 2, 5]);
    }
}
