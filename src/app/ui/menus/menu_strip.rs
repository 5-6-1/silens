//! The middle of the menu bar: the quick tools and the document's own strip, centred.
//!
//! The bar reads left to right as three groups — the menus, the tools, the state — and the tools
//! are the group whose width changes with the configuration and the window. Centring them keeps
//! them in the same place whatever the configuration offers, and puts them under the reader's eye
//! rather than against the menus.

use crate::*;

impl App {
    /// Draw the tool strip centred in the space the menus leave.
    ///
    /// The strip's own width is not known before it is drawn — the document strip decides what
    /// fits from the room it is given — so it is drawn once into an invisible child to measure,
    /// then once for real at the offset that centres it. An invisible `Ui` is also disabled, so
    /// the measuring pass can never take a command twice.
    pub(crate) fn middle_strip(&mut self, ui: &mut egui::Ui, action: &mut Option<Action>) {
        let start = ui.cursor().left();
        let width = self.strip_width(ui, start);
        // Centred in the window, not in the gap the menus leave: the menus and the state group
        // have different widths, and centring between them reads as off-centre. The state group
        // keeps its reserve, so a narrow window pushes the strip left instead of over the state.
        let reserve = crate::configure::markdown::toolbar::RESERVED;
        let room = (ui.max_rect().right() - reserve - width).max(start);
        let left = (ui.max_rect().center().x - width / 2.0).clamp(start, room);
        ui.add_space((left - start).max(0.0));
        self.strip(ui, action);
    }

    /// The width the strip takes when nothing has to be dropped.
    fn strip_width(&mut self, ui: &mut egui::Ui, start: f32) -> f32 {
        let cursor = ui.cursor();
        let wide = egui::Rect::from_min_size(cursor.min, egui::vec2(10_000.0, cursor.height()));
        let mut probe = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(wide)
                .layout(egui::Layout::left_to_right(egui::Align::Center))
                .invisible(),
        );
        let mut dropped = None;
        super::toolbar::bar(&mut probe, &self.settings.tools, &mut dropped);
        self.ensure_instance();
        if let Some(command) =
            self.instance_mut().and_then(|render| render.document_tools(&mut probe))
        {
            drop(command);
        }
        (probe.min_rect().right() - start).max(0.0)
    }

    /// The strip itself: the window's quick tools, then the document's commands.
    ///
    /// The tools are window commands, the second group are document commands, and the reader
    /// asked for the keyboard to stay quiet about things that only make sense on a page.
    fn strip(&mut self, ui: &mut egui::Ui, action: &mut Option<Action>) {
        super::toolbar::bar(ui, &self.settings.tools, action);
        self.ensure_instance();
        if let Some(command) = self.instance_mut().and_then(|render| render.document_tools(ui)) {
            self.run_command(command);
        }
    }
}
