//! The text body: the two "cannot edit here" notices, and the hand-off to the
//! viewer. The viewer owns layout, painting, and input.

use crate::*;

impl App {
    /// Draw the active text document.
    pub(crate) fn editor_body(&mut self, ui: &mut egui::Ui) {
        let index = self.active;
        let editable = CONFIGURES[self.resolved_config()].editable();
        let Some(doc) = self.tabs.get_mut(index) else {
            return;
        };
        let Data::Text(text) = doc.data_mut() else {
            return;
        };
        if !editable {
            note(ui, "该类型只能渲染查看，不能编辑源码");
            return;
        }
        if text.text.len() > MAX_EDIT_BYTES {
            note(ui, "文件较大：编辑可用，但每次输入都会重排全文，可能变慢");
            return;
        }
        self.viewer_body(ui, editable);
    }
}

/// A quiet one-line notice, used by the two guards above.
fn note(ui: &mut egui::Ui, message: &str) {
    ui.add_space(24.0);
    ui.label(egui::RichText::new(message).size(13.0).color(theme::text2()));
}
