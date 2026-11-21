//! The configuration button: a name with its aspect as a small pill.
//!
//! The aspect used to be part of the name string (`高亮 编辑`), which read as one long label
//! and made the two sides look alike. A badge — small, dim, rounded — reads as a property.

use crate::configure::Aspect;
use crate::theme;

/// A configuration's name with its aspect as a small pill: dim, small, rounded.
///
/// The aspect used to be part of the name string (`高亮（编辑）`), which read as one long
/// label. A badge says the same thing in less space and reads as a property.
pub(crate) fn badge_button(
    name: &str, aspect: Aspect, caret: bool, selected: bool,
) -> impl egui::Widget + '_ {
    move |ui: &mut egui::Ui| -> egui::Response {
        let name_font = egui::FontId::proportional(12.5);
        let badge_font = egui::FontId::proportional(10.5);
        let name_galley = ui.painter().layout_no_wrap(name.to_owned(), name_font, theme::text());
        let badge_galley =
            ui.painter().layout_no_wrap(aspect.label().to_owned(), badge_font, theme::text3());
        let (badge, size) = badge_layout(name_galley.size(), badge_galley.size(), caret);
        let pad = egui::vec2(5.0, 2.0);
        let gap = 6.0;
        let sense = egui::Sense::click();
        let (rect, response) = ui.allocate_exact_size(size, sense);
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let painter = ui.painter();
        if selected {
            // Behind the text, which is why the widget paints it rather than the caller.
            painter.rect_filled(
                rect.expand2(egui::vec2(4.0, 3.0)),
                egui::CornerRadius::same(6),
                theme::hover(),
            );
        }
        let y = rect.center().y;
        painter.galley(
            egui::pos2(rect.left(), y - name_galley.size().y / 2.0),
            name_galley.clone(),
            theme::text(),
        );
        let badge_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + name_galley.size().x + gap + badge.x / 2.0, y),
            badge,
        );
        painter.rect_filled(badge_rect, egui::CornerRadius::same(9), theme::hover());
        painter.galley(badge_rect.min + pad, badge_galley, theme::text3());
        if caret {
            let at = egui::pos2(badge_rect.right() + 4.0, y);
            painter.text(
                at,
                egui::Align2::LEFT_CENTER,
                "▾",
                egui::FontId::proportional(10.0),
                theme::text3(),
            );
        }
        response
    }
}

/// The badge's padding, and the whole button's size.
fn badge_layout(name: egui::Vec2, label: egui::Vec2, caret: bool) -> (egui::Vec2, egui::Vec2) {
    let pad = egui::vec2(5.0, 2.0);
    let gap = 6.0;
    let badge = label + pad * 2.0;
    let caret_width = if caret { 12.0 } else { 0.0 };
    let size = egui::vec2(name.x + gap + badge.x + caret_width + 4.0, name.y.max(badge.y) + 6.0);
    (badge, size)
}

#[cfg(test)]
mod badge_tests {
    use super::*;

    #[test]
    fn the_badge_grows_with_its_label_and_the_button_with_both() {
        let name = egui::vec2(60.0, 14.0);
        let (badge, size) = badge_layout(name, egui::vec2(24.0, 10.0), false);
        assert_eq!(badge, egui::vec2(34.0, 14.0), "label plus padding");
        assert!(size.x > name.x + badge.x, "the button holds both");
    }

    #[test]
    fn the_caret_takes_room_only_when_drawn() {
        let name = egui::vec2(60.0, 14.0);
        let label = egui::vec2(24.0, 10.0);
        let (_, without) = badge_layout(name, label, false);
        let (_, with) = badge_layout(name, label, true);
        assert_eq!(with.x - without.x, 12.0);
        assert_eq!(with.y, without.y);
    }
}
