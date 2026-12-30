//! The active configuration's own floating layers, drawn before the body.

use crate::*;

impl App {
    /// The active configuration's own floating layers, and whether one of them is a modal.
    ///
    /// The shell knows neither the cards nor who draws them: it asks the active tab's renderer
    /// instance, which owns them, and keeps its own layers for last.
    pub(super) fn configuration_overlays(&mut self, ctx: &egui::Context) -> bool {
        if self.tabs.is_empty() {
            return false;
        }
        self.ensure_instance();
        let selection = self.state.get(self.active).and_then(|state| {
            let doc = state.edit.editor.as_ref()?;
            let (from, to) = doc.selection().unwrap_or((doc.caret(), doc.caret()));
            Some((from..to, doc.slice(from, to)))
        });
        let layers =
            self.instance_mut().map(|render| render.overlays(ctx, selection)).unwrap_or_default();
        for command in layers.commands {
            self.run_command(command);
        }
        layers.modal
    }
}
