//! The shell's side of the configuration port: what a body may ask for, answered once for all
//! configurations.
//!
//! Nothing here branches on which configuration is open — that is the point. If a body needs a new
//! capability, it belongs in `configure::Host` and gets one implementation here.

use crate::configure::{Frame, Host, TabRef, configure};

impl Host for crate::App {
    fn ensure_instance(&mut self) {
        crate::App::ensure_instance(self);
    }

    fn tab(&mut self) -> Option<TabRef<'_>> {
        let index = self.active;
        let doc = self.tabs.get_mut(index)?;
        let state = self.state.get_mut(index)?;
        Some(TabRef { index, doc, state })
    }

    fn index(&self) -> usize {
        self.active
    }

    /// Filled from the accessors the text viewer already reads, so the snapshot and the frame
    /// cannot disagree about the typography or the grammar.
    fn frame(&mut self) -> Frame {
        let font_size = self.body_size();
        let highlight = self.active_highlight_suffix();
        let indent = highlight.as_ref().map(|_| self.settings.indent_unit());
        let config = self.resolved_config();
        Frame {
            font: self.body_font(),
            font_size,
            wrap: self.body_wrap(),
            matches: self.current_matches().to_vec(),
            current_match: self.find.current,
            block_enter: self.find.open,
            indent,
            read_only: configure(config).read_only(),
            editable: matches!(self.mode, crate::Mode::Edit) && configure(config).editable(),
            suffix: self.suffix_of(self.active),
            highlight,
        }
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

    fn format_link(&mut self, text: &str, url: &str) {
        let ask = crate::configure::markdown::side::LinkAsk {
            text: text.to_owned(),
            url: url.to_owned(),
            opened: 0.0,
        };
        self.apply_link(&ask);
    }

    fn format_picture(&mut self, span: std::ops::Range<usize>, alt: &str, url: &str) {
        self.apply_picture(span, alt, url);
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
        // input is live, the configuration says whether it can be edited at all.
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
