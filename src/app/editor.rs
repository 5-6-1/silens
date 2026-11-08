//! The text body: one guard for formats without an editor, and the hand-off to the viewer.
//!
//! The viewer owns layout, painting, and input, and it virtualises — so there is no longer a
//! size at which editing has to be refused. "Big file" used to mean "cannot edit here"; now it
//! simply means the document is roped.

use crate::*;

use crate::configure::Aspect;

impl App {
    /// Whether input may change the active document: an edit-side configuration that is not
    /// read-only. A file over the threshold opens read-only, so this is false until the reader
    /// picks an editing configuration by hand.
    pub(crate) fn editable(&self) -> bool {
        self.active_aspect() == Aspect::Edit && !CONFIGURES[self.resolved_config()].read_only()
    }

    /// Draw the active text document.
    pub(crate) fn editor_body(&mut self, ui: &mut egui::Ui) {
        let editable = self.editable();
        if !editable {
            ui.add_space(24.0);
            ui.label(
                egui::RichText::new("该类型只能渲染查看，不能编辑源码")
                    .size(13.0)
                    .color(theme::text2()),
            );
            return;
        }
        self.viewer_body(ui, editable);
    }
}
