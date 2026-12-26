//! The settings page's left directory: one entry per section in the file, and the reading position.

use crate::configure::{self, OutlineDrag, OutlineRow};
use crate::settings::settings::view::{self, OutlinePreference};

/// A jump lands its heading a few pixels below the viewport top; count it as read.
const TOP_SLACK: f32 = 6.0;

#[derive(Default)]
pub(crate) struct Directory {
    active: Option<usize>,
    jump: Option<usize>,
    offsets: Vec<(f32, f32)>,
    pref: OutlinePreference,
    loaded: bool,
    restore_width: Option<f32>,
    close_requested: bool,
}

impl Directory {
    /// Read the remembered outline once, when the page first opens.
    pub(crate) fn load(&mut self) {
        if !self.loaded {
            self.pref = view::outline_preference();
            self.loaded = true;
        }
    }

    /// Project the configuration's outline parameter onto the page.
    pub(crate) fn set_open(&mut self, open: bool) {
        self.load();
        self.pref.open = open;
    }

    /// The width the settings outline takes from `total`, or `None` when it was dragged shut.
    pub(crate) fn outline_width(&self, total: f32) -> Option<f32> {
        if !self.pref.open {
            return None;
        }
        let default = configure::page_columns(total, None).0;
        Some(self.pref.width.unwrap_or(default).clamp(73.0, (total * 0.5).max(73.0)))
    }

    #[cfg(test)]
    pub(crate) fn is_open(&self) -> bool {
        self.pref.open
    }

    /// Draw the section entries. The returned index is the one the reader picked.
    pub(crate) fn column(&mut self, ui: &mut egui::Ui, titles: &[String]) -> Option<usize> {
        let active = self.active.unwrap_or(0).min(titles.len().saturating_sub(1));
        let rows: Vec<_> =
            titles.iter().map(|title| OutlineRow { text: title, depth: 0 }).collect();
        let picked = configure::outline_list(
            ui,
            ui.available_width(),
            crate::theme::active(),
            &crate::i18n::t("outline-contents"),
            &crate::i18n::t("outline-untitled"),
            &rows,
            Some(active),
            "settings-directory",
        );
        if picked.is_some() {
            self.jump = picked;
        }
        picked
    }

    /// Draw the shared drag rail and remember its result. A drag to the left edge closes the
    /// directory just as it closes Markdown's; releasing stores the shape in the sidecar.
    pub(crate) fn resize(&mut self, ui: &mut egui::Ui, total: f32, width: f32) {
        let (drag, released) = configure::outline_divider(ui, width, total);
        self.apply_drag(drag, width, released);
    }

    pub(super) fn apply_drag(
        &mut self, drag: Option<OutlineDrag>, shown_width: f32, released: bool,
    ) {
        let closing = matches!(drag.as_ref(), Some(OutlineDrag::Close));
        if self.restore_width.is_none() && drag.is_some() {
            self.restore_width = Some(self.pref.width.unwrap_or(shown_width));
        }
        if let Some(drag) = drag {
            match drag {
                OutlineDrag::Width(width) => {
                    self.pref.open = true;
                    self.pref.width = Some(width);
                }
                OutlineDrag::Close => {
                    self.pref.width = self.restore_width.take().or(self.pref.width);
                    self.pref.open = false;
                    self.close_requested = true;
                }
            }
        }
        if released || closing {
            self.restore_width = None;
            self.loaded = true;
            view::save_outline_preference(&self.pref);
        }
    }

    /// A completed close gesture asks the page to switch off its configuration parameter.
    pub(crate) fn take_close_request(&mut self) -> bool {
        std::mem::take(&mut self.close_requested)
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
