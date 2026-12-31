//! Drawing the completion list.
//!
//! It is a floating card under the row the caret is on, not part of the text layout: the list is
//! about what is *not* in the document yet, so it must not push rows around while it is open.

use egui::Color32;

use super::complete::Popup;
use crate::theme;
use crate::theme::popup_metrics::{COMPLETION_W, HEADER_H, ITEM_GAP, PAD_X, PAD_Y, ROW_H};

/// Rows shown at once; longer lists scroll rather than run off the window.
const VISIBLE: usize = 10;

/// Bottom edge of the caret's cell on screen.
///
/// The row painter and the caret both place a visual row through `Canvas::row_y`; this only adds
/// the cell's own height. The old formula mixed a relative row index with the absolute scroll
/// offset and subtracted the scroll twice after the first screenful.
pub(crate) fn anchor(caret_x: f32, row_top: f32, row_h: f32) -> egui::Pos2 {
    egui::pos2(caret_x, row_top + row_h)
}

/// Draw the list under the caret at its current screen position.
pub(crate) fn paint(
    ui: &egui::Ui, popup: &Popup, anchor: egui::Pos2, clip: egui::Rect, row_h: f32,
) {
    if !clip.contains(anchor) {
        return;
    }
    card(ui, popup, anchor, row_h);
}

/// Draw the built-in list when it is open and the caret has a screen position this frame.
pub(crate) fn paint_at_caret(
    ui: &egui::Ui, popup: Option<&Popup>, anchor: Option<egui::Pos2>, clip: egui::Rect, row_h: f32,
) {
    if let Some(popup) = popup
        && popup.open
        && !popup.items.is_empty()
        && let Some(anchor) = anchor
    {
        paint(ui, popup, anchor, clip, row_h);
    }
}

/// Draw the list at `anchor` (the bottom left of the caret row) and report whether it is open.
fn card(ui: &egui::Ui, popup: &Popup, anchor: egui::Pos2, row_h: f32) {
    if !popup.open || popup.items.is_empty() {
        return;
    }
    // The rows are painted, not laid out: a fill drawn after a label would cover the label, and
    // the list is a picture of choices, not a widget the reader clicks.
    let rows = popup.items.len().min(VISIBLE);
    let start = popup.selected.saturating_sub(rows.saturating_sub(1));
    let height = HEADER_H + rows as f32 * ROW_H + PAD_Y * 2.0;
    let width = COMPLETION_W;
    // Keep the card inside the window: a list that hangs off the right edge is unreadable.
    let position = position(anchor, ui.ctx().content_rect(), width, height, row_h);
    egui::Area::new(ui.scope_id().with("complete"))
        .order(egui::Order::Foreground)
        .fixed_pos(position)
        .show(ui.ctx(), |ui| {
            theme::floating().inner_margin(egui::Margin::symmetric(PAD_X as i8, PAD_Y as i8)).show(
                ui,
                |ui| {
                    ui.set_width(width);
                    let painter = ui.painter();
                    let rows_top = ui.cursor().top() + HEADER_H;
                    let trigger = if popup.asked { "complete-manual" } else { "complete-auto" };
                    painter.text(
                        egui::pos2(
                            ui.cursor().left() + ITEM_GAP,
                            ui.cursor().top() + HEADER_H * 0.5,
                        ),
                        egui::Align2::LEFT_CENTER,
                        format!(
                            "{} · {}",
                            crate::i18n::t("complete-builtin-title"),
                            crate::i18n::t(trigger)
                        ),
                        egui::FontId::proportional(11.0),
                        theme::text3(),
                    );
                    for (row, item) in popup.items[start..start + rows].iter().enumerate() {
                        let selected = start + row == popup.selected;
                        let top = rows_top + row as f32 * ROW_H;
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(ui.cursor().left(), top),
                            egui::vec2(width, ROW_H),
                        );
                        if selected {
                            theme::paint_chip(painter, rect, theme::accent());
                        }
                        painter.text(
                            rect.left_center() + egui::vec2(ITEM_GAP, 0.0),
                            egui::Align2::LEFT_CENTER,
                            &item.text,
                            egui::FontId::proportional(13.0),
                            if selected { Color32::WHITE } else { theme::text() },
                        );
                        painter.text(
                            rect.right_center() - egui::vec2(ITEM_GAP, 0.0),
                            egui::Align2::RIGHT_CENTER,
                            item.kind.label(),
                            egui::FontId::proportional(11.0),
                            if selected { Color32::from_white_alpha(200) } else { theme::text3() },
                        );
                    }
                    ui.allocate_space(egui::vec2(width, HEADER_H + rows as f32 * ROW_H));
                },
            );
        });
}

/// Top-left corner of the completion card for a caret anchor.
fn position(
    anchor: egui::Pos2, screen: egui::Rect, width: f32, height: f32, row_h: f32,
) -> egui::Pos2 {
    let x =
        anchor.x.min((screen.right() - width - 4.0).max(screen.left())).max(screen.left() + 4.0);
    let y = if anchor.y + height > screen.bottom() {
        (anchor.y - height - row_h).max(screen.top())
    } else {
        anchor.y
    };
    egui::pos2(x, y)
}

#[cfg(test)]
mod tests {
    use super::position;
    use crate::theme::popup_metrics::{COMPLETION_W, ROW_H};
    use egui::{Rect, pos2};

    fn screen() -> Rect {
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 800.0))
    }

    #[test]
    fn completion_card_starts_at_the_caret_and_stays_on_screen() {
        let at = position(pos2(120.0, 300.0), screen(), COMPLETION_W, 90.0, ROW_H);
        assert_eq!(at, pos2(120.0, 300.0), "cards below the caret start at its anchor");

        let right = position(pos2(980.0, 300.0), screen(), COMPLETION_W, 90.0, ROW_H);
        assert_eq!(right.x, 636.0, "a card near the right edge moves left by its width");
    }

    #[test]
    fn completion_card_flips_above_the_caret_near_the_bottom() {
        let below = position(pos2(120.0, 700.0), screen(), COMPLETION_W, 120.0, ROW_H);
        assert_eq!(below.y, 556.0, "the card sits one row above the caret, not over it");
        let above = position(pos2(120.0, 790.0), screen(), COMPLETION_W, 120.0, ROW_H);
        assert_eq!(above.y, 646.0, "the card still ends above a caret low in the window");
    }
}
