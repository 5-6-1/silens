//! The shell's side of the configuration port: what a body may ask for, answered once for all
//! configurations.
//!
//! Nothing here branches on which configuration is open — that is the point. If a body needs a new
//! capability, it belongs in `configure::Host` and gets one implementation here.

use crate::configure::Host;

impl Host for crate::App {
    fn ensure_instance(&mut self) {
        crate::App::ensure_instance(self);
    }

    fn render_as_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        self.instance_mut()?.as_any_mut()
    }

    fn index(&self) -> usize {
        self.active
    }

    fn apply(&mut self, action: crate::Action, ctx: &egui::Context) {
        crate::App::apply(self, action, ctx);
    }

    fn open(&mut self, path: std::path::PathBuf) {
        crate::App::open(self, path);
    }

    fn next_tab(&mut self) {
        crate::App::next_tab(self);
    }

    fn previous_tab(&mut self) {
        crate::App::previous_tab(self);
    }

    fn notice(&mut self, text: String) {
        self.notice_info(text);
    }

    fn set_parameter(&mut self, key: &'static str, value: f32) {
        crate::App::set_parameter(self, key, value);
    }

    fn selection(&self) -> Option<(std::ops::Range<usize>, String)> {
        let doc = self.state.get(self.active)?.edit.editor.as_ref()?;
        let (from, to) = doc.selection().unwrap_or((doc.caret(), doc.caret()));
        Some((from..to, doc.slice(from, to)))
    }

    fn space_action(
        &mut self, ctx: &egui::Context, action: crate::configure::plain::keys::helix_menu::Action,
    ) {
        crate::App::space_action(self, ctx, action);
    }

    fn activate_tab(&mut self, index: usize) {
        self.focus_tab(index.min(self.tabs.len().saturating_sub(1)));
        self.sync_settings_open();
    }

    fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    fn fold(&mut self, op: crate::app::edit::folds::FoldOp) {
        crate::App::fold_op(self, op);
    }

    fn plain_text_body(&mut self, ui: &mut egui::Ui) {
        // The same call the shell made until now, with the same boolean: the side says whether the
        // input is live, the tab says whether any guard or parameter refuses it.
        let editable = matches!(self.mode, crate::Mode::Edit) && self.editable();
        crate::App::viewer_body(self, ui, editable);
    }

    fn settings_body(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.settings_page(ui, &ctx);
    }
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
