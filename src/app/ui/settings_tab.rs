//! The settings chip on the document tab strip.
//!
//! Settings is a special tab, not a document: it has no `Document` behind it and is never
//! restored from the session.  This module only draws its chip; the page itself lives in
//! `settings_page.rs`.  Returning `true` means the reader asked to close the settings tab.

use crate::{i18n, theme};

/// Draw the active settings chip after the document tabs and report its close button.
pub(crate) fn chip(ui: &mut egui::Ui, title: &str) -> bool {
    let title_w = ui.ctx().fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(
                title.to_owned(),
                egui::FontId::proportional(12.5),
                egui::Color32::WHITE,
            )
            .size()
            .x
    });
    let width = (title_w + 74.0).clamp(96.0, 260.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::click());
    theme::paint_chip(ui.painter(), rect, theme::surface(theme::Surface::High));
    ui.painter().rect_stroke(
        rect,
        theme::radius_sm(),
        egui::Stroke::new(1.0, theme::border()),
        egui::StrokeKind::Inside,
    );
    ui.painter().rect_filled(
        egui::Rect::from_min_size(
            rect.left_center() + egui::vec2(8.0, -6.0),
            egui::vec2(2.5, 12.0),
        ),
        1.0,
        theme::accent(),
    );
    ui.painter().text(
        rect.left_center() + egui::vec2(18.0, 0.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(12.5),
        theme::text(),
    );
    let close_rect = egui::Rect::from_center_size(
        rect.right_center() - egui::vec2(14.0, 0.0),
        egui::vec2(18.0, 18.0),
    );
    let close =
        ui.interact(close_rect, egui::Id::unique("settings-tab-close"), egui::Sense::click());
    if close.hovered() {
        ui.painter().rect_filled(close_rect, theme::radius_sm(), theme::close_hover());
    }
    ui.painter().text(
        close_rect.center(),
        egui::Align2::CENTER_CENTER,
        "×",
        egui::FontId::proportional(11.5),
        if close.hovered() { theme::card() } else { theme::text3() },
    );
    close.clone().on_hover_text(i18n::t("menu-close-tab"));
    response.clone().on_hover_text(title);
    close.clicked()
}

#[cfg(test)]
#[path = "settings_tab_tests.rs"]
mod tests;
