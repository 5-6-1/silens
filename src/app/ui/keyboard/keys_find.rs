//! Panel-owned keys: the find bar's Enter/Shift+Enter while its query field has focus and its Esc,
//! plus a container listing's arrows and Space/Enter.
//!
//! They live here so the window's shortcut table stays a table. `document_keys` calls `find_keys`
//! then `folder_keys`; they now cover different keys rather than competing for the arrows.

use crate::configure::input_facts::InputFacts;

impl crate::App {
    /// Enter walks the matches, Esc closes the bar. Only while its field has the focus: otherwise a
    /// reader typing in the document would step matches by pressing Enter.
    pub(crate) fn find_keys(&mut self, ctx: &egui::Context, input: &InputFacts<'_>) {
        if !self.find.open {
            return;
        }
        let query_id = egui::Id::unique("find-query");
        let focused = ctx.memory(|memory| memory.has_focus(query_id));
        if focused && input.pressed(egui::Key::Enter) {
            let backwards = input.modifiers().shift;
            self.step_match(!backwards);
        }
        if input.pressed(egui::Key::Escape) {
            self.close_find();
        }
    }

    /// A container listing moves its cursor with the arrows and opens with Space or Enter.
    pub(crate) fn folder_keys(&mut self, input: &InputFacts<'_>) {
        if !self.active_is_dir() {
            return;
        }
        let pressed = |key| input.pressed(key);
        if pressed(egui::Key::ArrowDown)
            && let Some(state) = self.state.get_mut(self.active)
        {
            state.view.cursor = state.view.cursor.saturating_add(1);
        }
        if pressed(egui::Key::ArrowUp)
            && let Some(state) = self.state.get_mut(self.active)
        {
            state.view.cursor = state.view.cursor.saturating_sub(1);
        }
        if pressed(egui::Key::Space) || pressed(egui::Key::Enter) {
            self.open_selected();
        }
    }
}

#[cfg(test)]
#[path = "keys_find_tests.rs"]
mod tests;
