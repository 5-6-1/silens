//! Appearance: the window's family, size and brightness — and the sheet that picks a family.
//!
//! All three are properties of the window, not of a configuration, so they live in one place: the
//! 视图 popup. 字体 names its answer in the grey column and opens a sheet of specimens, because a
//! family name says nothing about how it reads; 字号 and 页面亮度 are steppers whose number can be
//! typed — which is why that popup stays open when a press lands inside it.

use crate::app::typography::Family;
use crate::i18n::Val;
use crate::*;

use super::icons::{self, Glyph};
use super::outline_panel::panel;

impl App {
    /// The family the page is drawn with, as the 视图 popup names it in its grey column.
    pub(crate) fn family_label(&self) -> String {
        let code = self.active_value("font").unwrap_or(self.settings.font as f32);
        let family = Family::from_code(code);
        if family == Family::Custom {
            return self
                .settings
                .font_file
                .as_deref()
                .map(Self::face_label)
                .unwrap_or_else(|| family.label().to_owned());
        }
        family.label().to_owned()
    }

    /// Choose the family for the window; a hand-written override goes with the value it shadowed.
    pub(crate) fn set_family(&mut self, family: Family) {
        self.settings.font = family.code().round().clamp(0.0, 3.0) as u8;
        self.drop_override("font");
        self.typography_changed = true;
        self.settings.save_view();
    }

    /// Set the body size for the window.
    pub(crate) fn set_body_size(&mut self, size: f32) {
        let (smallest, largest) =
            (crate::configure::typography::SIZE_MIN, crate::configure::typography::SIZE_MAX);
        self.settings.font_size = size.clamp(smallest, largest);
        self.drop_override("size");
        self.typography_changed = true;
        self.settings.save_view();
    }

    /// Set the page brightness and repaint with it at once.
    pub(crate) fn set_brightness(&mut self, value: i32, ctx: &egui::Context) {
        self.settings.brightness =
            value.clamp(crate::theme_brightness::MIN, crate::theme_brightness::MAX);
        self.settings.save_view();
        let choice = theme::Choice::from_settings(&self.settings);
        theme::use_choice(ctx, &choice);
        self.refresh_instance();
    }

    /// Drop the active configuration's hand-written value for `key`.
    ///
    /// A size chosen here is the window's, and a `typography.<配置> = size=…` line that outranked
    /// it would make the number in the popup a lie.
    fn drop_override(&mut self, key: &'static str) {
        let index = self.resolved_config();
        if let Some(values) = self.config_values.get_mut(index) {
            values.remove(key);
        }
    }

    /// The 字体 sheet: the four families, each drawn in itself, and the face the reader added.
    ///
    /// It is the card the outline and the message log float in — one header, one body — and the
    /// header says which family is in force, so the answer is readable before the rows are.
    pub(crate) fn font_sheet(&mut self, ui: &egui::Ui) {
        if !self.show_font_sheet {
            return;
        }
        let mut chosen: Option<Family> = None;
        let mut pick = false;
        let room = ui.ctx().content_rect();
        let code = self.active_value("font").unwrap_or(self.settings.font as f32);
        let current = Family::from_code(code);
        // As tall as the rows it has: four, plus the face name when the fourth is the one in force.
        // The card is the list, so an empty band under it would be the one thing meaning nothing.
        let tall = if current == Family::Custom { 192.0 } else { 164.0 };
        let rect = egui::Rect::from_center_size(
            room.center(),
            egui::vec2(380.0_f32.min(room.width() - 24.0), tall),
        );
        let reply = panel(ui, "font-sheet", rect, &i18n::t("font-sheet-title"), &[], |ui| {
            // Measured once: a row that allocates a wider chip than the last would otherwise
            // widen the next row's available width, and the four chips ended 6 px apart.
            let width = ui.available_width();
            for family in Family::ALL {
                if family_row(ui, family, current == family, width) {
                    chosen = Some(family);
                }
            }
            if current == Family::Custom {
                // The fourth row is the one with a face behind it: its name and the door to the
                // picker belong under it, not in a fifth row that asks the same question again.
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(width, 24.0), egui::Sense::click());
                if ui.rect_contains_pointer(rect) {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let face = self
                    .settings
                    .font_file
                    .as_deref()
                    .map(Self::face_label)
                    .unwrap_or_else(|| i18n::t("font-none"));
                ui.painter().text(
                    egui::pos2(rect.left() + 26.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    face,
                    egui::FontId::proportional(11.0),
                    theme::text3(),
                );
                ui.painter().text(
                    egui::pos2(rect.right() - 2.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    i18n::t("font-choose"),
                    egui::FontId::proportional(11.0),
                    theme::text3(),
                );
                if response.clicked() {
                    pick = true;
                }
            }
        });
        if let Some(family) = chosen {
            self.set_family(family);
        }
        if pick {
            self.show_font_picker = true;
            self.font_query.clear();
        }
        if reply.close {
            self.show_font_sheet = false;
        }
    }
    /// Choose the system face, reloading the font stack so it takes effect at once.
    pub(crate) fn set_font_file(&mut self, face: Option<String>) {
        self.settings.font_file = face;
        self.typography_changed = true;
        self.fonts_dirty = true;
    }

    /// The family name a face file calls itself, or the file name when the name table is
    /// unreadable — a label that is wrong is worse than one that is merely ugly.
    pub(crate) fn face_label(file: &str) -> String {
        crate::app::font_names::installed()
            .iter()
            .find(|(_, face)| face == file)
            .map_or_else(|| file.to_owned(), |(name, _)| name.clone())
    }

    /// Rebuild the font stack after a face change.
    ///
    /// Every shaped row points into the font atlas that is about to be replaced, so the row
    /// caches and the wrap maps are dropped: reusing them is what painted garbage after a
    /// face change, and only a size change used to shake the stale glyphs loose.
    pub(crate) fn rebuild_fonts(&mut self, ctx: &egui::Context) {
        crate::app::fonts::install_fonts(ctx, self.settings.font_file.as_deref());
        for state in &mut self.state {
            state.view.rows.clear();
            state.view.wrap_cache = None;
        }
        ctx.request_repaint();
    }

    /// The face picker: a search box, the list of installed faces, and a specimen.
    /// A click applies the face at once — the page behind already shows the real document, so a
    /// confirmation step would only add a state to forget about.
    pub(crate) fn font_picker(&mut self, ui: &egui::Ui) {
        if !self.show_font_picker {
            return;
        }
        let mut picked: Option<String> = None;
        let room = ui.ctx().content_rect();
        let faces = crate::app::ui::font_names::installed();
        let rect = egui::Rect::from_center_size(
            room.center(),
            egui::vec2(420.0_f32.min(room.width() - 24.0), (room.height() - 80.0).min(400.0)),
        );
        let title = i18n::tf("font-sheet-count", &[("count", Val::Num(faces.len() as f64))]);
        let reply = panel(ui, "font-picker", rect, &title, &[], |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            // No box: a field drawn as a rectangle inside a rectangle is two borders for one
            // answer, and the glyph is the only thing a search line needs to say what it is.
            ui.horizontal(|ui| {
                let (mark, _) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                icons::paint(ui.painter(), mark.shrink(3.0), Glyph::Find, theme::text3());
                // The field keeps its typing and loses its box: a rectangle drawn inside the card
                // is a second border for one answer.
                ui.scope(|ui| {
                    let visuals = ui.visuals_mut();
                    visuals.extreme_bg_color = egui::Color32::TRANSPARENT;
                    visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                    visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                    visuals.widgets.active.bg_stroke = egui::Stroke::NONE;
                    ui.add(
                        egui::TextEdit::singleline(&mut self.font_query)
                            .align(egui::Align2::LEFT_TOP)
                            .hint_text(i18n::t("font-search"))
                            .desired_width(f32::INFINITY),
                    );
                });
            });
            ui.add_space(6.0);
            let query = self.font_query.trim().to_lowercase();
            let current = self.settings.font_file.clone().unwrap_or_default();
            let width = ui.available_width();
            let mut shown = 0usize;
            egui::ScrollArea::vertical()
                .id_salt("font-list")
                // The list is the scroller; the card's own body only has to hold it plus the
                // search line and the specimen, so both stay on screen.
                .max_height((rect.height() - 112.0).max(120.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (name, file) in faces.iter() {
                        if !query.is_empty() && !name.to_lowercase().contains(&query) {
                            continue;
                        }
                        shown += 1;
                        if picker_row(ui, name, file.as_str() == current.as_str(), width) {
                            picked = Some(file.clone());
                        }
                    }
                    if shown == 0 {
                        let text = if query.is_empty() {
                            i18n::t("font-none-available")
                        } else {
                            i18n::tf(
                                "font-not-installed",
                                &[("name", Val::Str(self.font_query.trim().into()))],
                            )
                        };
                        ui.label(egui::RichText::new(text).size(12.0).color(theme::text3()));
                    }
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                // The specimen says what the choice would look like; the path says what it is.
                ui.label(
                    egui::RichText::new(i18n::t("font-sample"))
                        .font(Family::Custom.font_id(15.0))
                        .color(theme::text()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let face = self
                        .settings
                        .font_file
                        .as_deref()
                        .map(Self::face_label)
                        .unwrap_or_else(|| i18n::t("font-picked-none"));
                    ui.label(egui::RichText::new(face).size(11.0).color(theme::text3()));
                });
            });
        });
        if let Some(file) = picked {
            self.set_font_file(Some(file));
            self.set_family(Family::Custom);
        }
        if reply.close {
            self.show_font_picker = false;
        }
    }
}

/// One row of the font list: the whole width is the target, and the tick marks the face in force.
fn picker_row(ui: &mut egui::Ui, name: &str, selected: bool, width: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        paint_row(ui, rect, response.hovered(), selected);
        let painter = ui.painter();
        painter.text(
            egui::pos2(rect.left() + 26.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            name,
            egui::FontId::proportional(12.5),
            if selected { theme::text() } else { theme::text2() },
        );
    }
    response.clicked()
}

/// One family of the sheet: its name in the face it names, ticked when it is the one in force.
fn family_row(ui: &mut egui::Ui, family: Family, selected: bool, width: f32) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, super::menu_row::ROW_H), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        paint_row(ui, rect, response.hovered(), selected);
        let painter = ui.painter();
        // Two points further in than a menu row's label: the specimen is drawn at 15 pt, and at
        // the menu's inset the taller glyphs crowd the tick.
        painter.text(
            egui::pos2(rect.left() + 26.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            family.label(),
            family.font_id(15.0),
            if selected { theme::text() } else { theme::text2() },
        );
    }
    response.clicked()
}

/// The chip behind a row and the tick in its gutter — the same pair the menus draw, so a sheet
/// and a menu row look like they came from the same hand.
fn paint_row(ui: &egui::Ui, rect: egui::Rect, hovered: bool, selected: bool) {
    let painter = ui.painter();
    if selected {
        // A wash, not a slab: the tick already says which row it is, so the fill only has to put
        // the eye in the right place. A solid accent bar was the loudest thing on the page.
        let accent = theme::accent();
        let faint = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 22);
        theme::paint_chip(painter, rect, faint);
    } else if hovered {
        theme::paint_chip(painter, rect, theme::hover());
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if selected {
        let box_ = egui::Rect::from_center_size(
            egui::pos2(rect.left() + super::menu_row::GUTTER_X, rect.center().y),
            egui::Vec2::splat(12.0),
        );
        icons::paint(painter, box_, Glyph::Check, theme::text());
    }
}

#[cfg(test)]
#[path = "appearance_tests.rs"]
mod appearance_tests;
