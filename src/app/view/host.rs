//! The shell's side of the configuration port: what a body may ask for, answered once for all
//! configurations.
//!
//! Nothing here branches on which configuration is open — that is the point. If a body needs a new
//! capability, it belongs in `configure::Host` and gets one implementation here.

use crate::configure::{Host, TabRef};

impl Host for crate::App {
    fn tab(&mut self) -> Option<TabRef<'_>> {
        let index = self.active;
        let state = self.state.get_mut(index)?;
        Some(TabRef { index, state })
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
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
