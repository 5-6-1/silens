//! The shell's side of the configuration port: what a body may ask for, answered once for all
//! configurations.
//!
//! Nothing here branches on which configuration is open — that is the point. If a body needs a new
//! capability, it belongs in `configure::Host` and gets one implementation here.

use crate::configure::Host;

impl Host for crate::App {
    fn index(&self) -> usize {
        self.active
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

    fn paste(&mut self, ctx: &egui::Context) {
        crate::App::apply(self, crate::Action::Paste, ctx);
    }

    fn fold(&mut self, op: crate::app::edit::folds::FoldOp, ctx: &egui::Context) {
        crate::App::apply(self, crate::Action::Fold(op), ctx);
    }

    fn selection(&self) -> Option<(std::ops::Range<usize>, String)> {
        let doc = self.state.get(self.active)?.edit.editor.as_ref()?;
        let (from, to) = doc.selection().unwrap_or((doc.caret(), doc.caret()));
        Some((from..to, doc.slice(from, to)))
    }

    fn activate_tab(&mut self, index: usize) {
        self.focus_tab(index.min(self.tabs.len().saturating_sub(1)));
        self.sync_settings_open();
    }

    fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    fn tab_titles(&self) -> Vec<String> {
        self.tabs.iter().map(|tab| tab.name().to_owned()).collect()
    }

    fn active_path(&self) -> Option<std::path::PathBuf> {
        crate::App::active_path(self)
    }
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
