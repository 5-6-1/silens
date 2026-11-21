//! Drawing the completion list.
//!
//! It is a floating card under the row the caret is on, not part of the text layout: the list is
//! about what is *not* in the document yet, so it must not push rows around while it is open.

use egui::Color32;

use super::complete::Popup;
use super::mapping::Mapping;
use crate::app::doc::Doc;
use crate::theme;

/// Rows shown at once; longer lists scroll rather than run off the window.
const VISIBLE: usize = 10;

/// Height of one row of the list, in points.
const ROW_H: f32 = 20.0;

/// Where the text is, so the list can hang under the caret's row.
pub(crate) struct Place {
    pub(crate) clip: egui::Rect,
    pub(crate) gutter_width: f32,
    pub(crate) row_h: f32,
    pub(crate) offset: f32,
    pub(crate) top: f32,
    pub(crate) first: super::coords::Visual,
}

/// Draw the list under the caret's row, if that row is on screen.
pub(crate) fn paint(
    ui: &egui::Ui, popup: &Popup, doc: &Doc, map: Mapping<'_>, place: Place,
    last: super::coords::Visual,
) {
    let (line, column) = doc.line_col(doc.caret());
    let visual =
        map.visual_of_doc(doc, super::coords::Row::of(line), super::coords::Column::of(column));
    if visual < place.first || visual >= last {
        return;
    }
    let y = place.top + (visual - place.first) as f32 * place.row_h + place.row_h - place.offset;
    let anchor = egui::pos2(place.clip.left() + place.gutter_width + 8.0, y);
    card(ui, popup, anchor);
}

/// Draw the list at `anchor` (the bottom left of the caret row) and report whether it is open.
fn card(ui: &egui::Ui, popup: &Popup, anchor: egui::Pos2) {
    if !popup.open || popup.items.is_empty() {
        return;
    }
    // The rows are painted, not laid out: a fill drawn after a label would cover the label, and
    // the list is a picture of choices, not a widget the reader clicks.
    let rows = popup.items.len().min(VISIBLE);
    let start = popup.selected.saturating_sub(rows.saturating_sub(1));
    let height = rows as f32 * ROW_H + 10.0;
    let width = 320.0_f32;
    // Keep the card inside the window: a list that hangs off the right edge is unreadable.
    let screen = ui.ctx().content_rect();
    let x = anchor.x.clamp(screen.left() + 4.0, (screen.right() - width - 4.0).max(screen.left()));
    let y = if anchor.y + height > screen.bottom() {
        (anchor.y - height - ROW_H).max(screen.top())
    } else {
        anchor.y
    };
    egui::Area::new(ui.scope_id().with("complete"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, y))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(ui.visuals().extreme_bg_color)
                .stroke(egui::Stroke::new(1.0, theme::hover()))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::symmetric(6, 5))
                .show(ui, |ui| {
                    ui.set_width(width);
                    let painter = ui.painter();
                    for (row, item) in popup.items[start..start + rows].iter().enumerate() {
                        let selected = start + row == popup.selected;
                        let top = ui.cursor().top() + row as f32 * ROW_H;
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(ui.cursor().left(), top),
                            egui::vec2(width, ROW_H),
                        );
                        if selected {
                            painter.rect_filled(rect, 4.0, theme::accent());
                        }
                        painter.text(
                            rect.left_center() + egui::vec2(6.0, 0.0),
                            egui::Align2::LEFT_CENTER,
                            &item.text,
                            egui::FontId::proportional(13.0),
                            if selected { Color32::WHITE } else { theme::text() },
                        );
                        painter.text(
                            rect.right_center() - egui::vec2(6.0, 0.0),
                            egui::Align2::RIGHT_CENTER,
                            item.kind.label(),
                            egui::FontId::proportional(11.0),
                            if selected { Color32::from_white_alpha(200) } else { theme::text3() },
                        );
                    }
                    ui.allocate_space(egui::vec2(width, rows as f32 * ROW_H));
                });
        });
}
