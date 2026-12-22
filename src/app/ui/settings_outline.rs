//! The settings page's left outline: jump targets and the reading position.

use super::settings_search::GROUPS;
use crate::*;

/// A jump lands its heading a few pixels below the viewport top; count it as read.
const TOP_SLACK: f32 = 6.0;

#[derive(Clone, Debug)]
struct Mark {
    group: &'static str,
    top: f32,
    height: f32,
}

#[derive(Default)]
pub(crate) struct Outline {
    marks: Vec<Mark>,
    active: Option<&'static str>,
    jump: Option<&'static str>,
    offset: f32,
}

impl Outline {
    /// Draw the navigation column and report a category the reader picked.
    pub(crate) fn column(&mut self, ui: &mut egui::Ui) -> Option<&'static str> {
        let active = self.active.unwrap_or(GROUPS[0]);
        let mut picked = None;
        ui.vertical(|ui| {
            ui.set_min_width(148.0);
            ui.set_max_width(160.0);
            ui.add_space(8.0);
            for group in GROUPS {
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(152.0, 28.0), egui::Sense::click());
                let selected = group == active;
                let style = ui.style().interact_selectable(&response, selected);
                if selected || response.hovered() {
                    ui.painter().rect_filled(rect, 4.0, style.bg_fill);
                }
                ui.painter().text(
                    egui::pos2(rect.left() + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    i18n::t(group),
                    egui::TextStyle::Button.resolve(ui.style()),
                    if selected { style.text_color() } else { ui.visuals().text_color() },
                );
                if response.clicked() {
                    picked = Some(group);
                }
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);
        if let Some(group) = picked {
            self.jump = Some(group);
        }
        picked
    }

    pub(crate) fn take_jump(&mut self) -> Option<&'static str> {
        self.jump.take()
    }

    /// Measure the headings the last scroll frame actually drew.
    pub(crate) fn observe(
        &mut self, drawn: &[(&'static str, egui::Rect)], offset: f32, viewport: egui::Rect,
    ) {
        self.offset = offset;
        self.marks = drawn
            .iter()
            .map(|(group, rect)| Mark {
                group,
                top: rect.top() - viewport.top() + offset,
                height: rect.height(),
            })
            .collect();
        self.active = self
            .marks
            .iter()
            .rev()
            .find(|mark| mark.top <= offset + TOP_SLACK)
            .or_else(|| self.marks.first())
            .map(|mark| mark.group);
    }
}

/// Draw a category's heading, record its place and honour a pending outline jump.
pub(crate) fn heading(
    ui: &mut egui::Ui, group: &'static str, jump: Option<&'static str>,
    drawn: &mut Vec<(&'static str, egui::Rect)>,
) {
    ui.add_space(8.0);
    let heading = ui.strong(i18n::t(group));
    if jump == Some(group) {
        ui.scroll_to_rect_animation(
            heading.rect,
            Some(egui::Align::TOP),
            egui::style::ScrollAnimation::none(),
        );
    }
    drawn.push((group, heading.rect));
}

/// Keep the current category heading at the top of the scroll viewport.
pub(crate) fn sticky(outline: &Outline, ui: &mut egui::Ui, viewport: egui::Rect) {
    let Some(current) = outline.marks.iter().rfind(|mark| mark.top <= outline.offset + TOP_SLACK)
    else {
        return;
    };
    if current.top >= outline.offset - 0.5 {
        return;
    }
    let height = (current.height + 6.0).max(24.0);
    let rect = egui::Rect::from_min_size(viewport.min, egui::vec2(viewport.width(), height));
    let painter = ui.painter().with_clip_rect(viewport);
    painter.rect_filled(rect, 0.0, ui.visuals().panel_fill);
    painter.text(
        egui::pos2(rect.left() + 2.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        i18n::t(current.group),
        egui::TextStyle::Body.resolve(ui.style()),
        ui.visuals().strong_text_color(),
    );
}

#[cfg(test)]
#[path = "settings_outline_tests.rs"]
mod tests;
