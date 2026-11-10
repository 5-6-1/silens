//! The outline: a worker scan, a list, and one click per row.
//!
//! A file can be readable and still unnavigable — 500 MB of source with no way to find `main`
//! except searching for it. The list here is built by [`super::outline::scan`] on a worker thread so
//! the window never waits, and it works on both bodies: a rope is read a prefix at a time, and a
//! mapping is read straight from the file.

use crate::*;

/// How much of a file the outline looks at. Enough for any source file a person wrote; a bound is
/// still needed because the scan runs on a worker and its result is held in memory.
const OUTLINE_BYTES: usize = 32 * 1024 * 1024;

impl App {
    /// The outline of the active tab, scanning it now if no worker has finished yet.
    ///
    /// The scan is cheap enough (one pass over a prefix) that the command path may call it
    /// directly; the panel starts a worker instead, so a big file never delays a frame.
    pub(crate) fn active_outline(&mut self) -> Vec<super::outline::Entry> {
        let Some(state) = self.state.get_mut(self.active) else {
            return Vec::new();
        };
        if let Some(entries) = state.outline.take() {
            return entries;
        }
        let Some(doc) = state.editor.as_ref() else {
            return Vec::new();
        };
        let text = doc.bytes_in(0, OUTLINE_BYTES.min(doc.len()));
        super::outline::scan(&text)
    }

    /// Show or hide the outline panel.
    pub(crate) fn toggle_outline(&mut self) {
        self.outline_open = !self.outline_open;
        if self.outline_open {
            self.request_outline();
        }
    }

    /// Start a worker scan for the active tab, unless one is already running.
    pub(crate) fn request_outline(&mut self) {
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        if state.outline.is_some() || state.outline_job.is_some() {
            return;
        }
        let Some(doc) = state.editor.as_ref() else {
            return;
        };
        let text = doc.bytes_in(0, OUTLINE_BYTES.min(doc.len()));
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(super::outline::scan(&text));
        });
        state.outline_job = Some(receiver);
    }

    /// Collect a finished worker scan.
    pub(crate) fn poll_outline(&mut self) {
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(receiver) = state.outline_job.as_ref() else {
            return;
        };
        match receiver.try_recv() {
            Ok(entries) => {
                state.outline = Some(entries);
                state.outline_job = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => state.outline_job = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    /// Draw the outline list over the body; rows jump to their line.
    pub(crate) fn outline_panel(&mut self, ui: &mut egui::Ui, body: egui::Rect) {
        if !self.outline_open {
            return;
        }
        self.poll_outline();
        self.request_outline();
        let entries = self.active_outline();
        let width = 300.0_f32.min(body.width() * 0.4);
        let rect = egui::Rect::from_min_size(
            egui::pos2(body.right() - width - 12.0, body.top() + 8.0),
            egui::vec2(width, (body.height() - 40.0).max(120.0)),
        );
        // Same lesson as the read-only notice: `card` over a page is invisible. A lifted
        // surface plus a border reads as a floating panel on both themes.
        ui.painter().rect_filled(rect, 6.0, theme::hover());
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 26.0)),
            6.0,
            theme::chrome(),
        );
        ui.painter().rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(1.0, theme::border()),
            egui::StrokeKind::Inside,
        );
        let mut panel = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique("outline-panel"),
            egui::UiBuilder::new().max_rect(rect.shrink(6.0)),
        );
        panel.set_clip_rect(rect);
        egui::ScrollArea::vertical().id_salt("outline-scroll").auto_shrink([false, false]).show(
            &mut panel,
            |ui| {
                ui.label(
                    egui::RichText::new(format!("符号大纲 · {} 项", entries.len()))
                        .size(11.0)
                        .color(theme::text3()),
                );
                if entries.is_empty() {
                    ui.label(
                        egui::RichText::new("这个文件里没有可列出的声明")
                            .size(12.0)
                            .color(theme::text3()),
                    );
                }
                let mut jump = None;
                for entry in entries.iter() {
                    let label = format!("{}\t{}", entry.line, entry.text);
                    if ui.selectable_label(false, egui::RichText::new(label).size(12.0)).clicked() {
                        jump = Some(entry.line);
                    }
                }
                if let Some(line) = jump {
                    self.jump_to_line(line);
                }
            },
        );
    }
}
