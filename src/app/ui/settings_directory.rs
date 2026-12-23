//! The settings page's left directory: one entry per section in the file, and the reading position.

use crate::theme;

/// A jump lands its heading a few pixels below the viewport top; count it as read.
const TOP_SLACK: f32 = 6.0;

#[derive(Default)]
pub(crate) struct Directory {
    active: Option<usize>,
    jump: Option<usize>,
    offsets: Vec<(f32, f32)>,
}

impl Directory {
    /// Draw the section entries. The returned index is the one the reader picked.
    pub(crate) fn column(&mut self, ui: &mut egui::Ui, titles: &[String]) -> Option<usize> {
        let active = self.active.unwrap_or(0).min(titles.len().saturating_sub(1));
        let palette = theme::active();
        let mut picked = None;
        ui.vertical(|ui| {
            ui.add_space(22.0);
            for (index, title) in titles.iter().enumerate() {
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 34.0),
                    egui::Sense::click(),
                );
                let selected = index == active;
                if selected || response.hovered() {
                    ui.painter().rect_filled(rect, theme::radius_sm(), theme::hover());
                }
                if selected {
                    let bar = egui::Rect::from_min_size(
                        egui::pos2(rect.left() + 1.0, rect.top() + 7.0),
                        egui::vec2(3.0, rect.height() - 14.0),
                    );
                    ui.painter().rect_filled(bar, 1.5, palette.accent);
                }
                ui.painter().text(
                    egui::pos2(rect.left() + 16.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    title,
                    egui::TextStyle::Body.resolve(ui.style()),
                    if selected { palette.text } else { palette.text2 },
                );
                if response.clicked() {
                    picked = Some(index);
                }
            }
        });
        if picked.is_some() {
            self.jump = picked;
        }
        picked
    }

    pub(crate) fn take_jump(&mut self) -> Option<usize> {
        self.jump.take()
    }

    /// Follow the section headings the last scroll frame actually drew.
    pub(crate) fn observe(
        &mut self, marks: &[(usize, egui::Rect)], offset: f32, viewport: egui::Rect,
    ) {
        self.offsets = marks
            .iter()
            .map(|(_, rect)| (rect.top() - viewport.top() + offset, rect.height()))
            .collect();
        self.active = self
            .offsets
            .iter()
            .enumerate()
            .rev()
            .find(|(_, (top, _))| *top <= offset + TOP_SLACK)
            .or_else(|| self.offsets.iter().enumerate().next())
            .map(|(index, _)| index);
        if self.active.is_none() {
            self.active = Some(0);
        }
    }
}

#[cfg(test)]
#[path = "settings_directory_tests.rs"]
mod tests;
