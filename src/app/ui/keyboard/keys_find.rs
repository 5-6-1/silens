//! The keys that belong to one panel rather than to the window: the find bar's Enter/Esc, and the
//! arrows that walk a folder listing.
//!
//! They live here so the window's shortcut table stays a table. The order still matters — the find
//! bar is answered before the listing, because both want the arrows — so `handle_keys` calls them
//! in the order the blocks used to run in.

impl crate::App {
    /// Enter walks the matches, Esc closes the bar. Only while its field has the focus: otherwise a
    /// reader typing in the document would step matches by pressing Enter.
    pub(crate) fn find_keys(&mut self, ctx: &egui::Context) {
        if !self.find.open {
            return;
        }
        let query_id = egui::Id::unique("find-query");
        let focused = ctx.memory(|memory| memory.has_focus(query_id));
        if focused && ctx.input(|input| input.key_pressed(egui::Key::Enter)) {
            let backwards = ctx.input(|input| input.modifiers.shift);
            self.step_match(!backwards);
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.close_find();
        }
    }

    /// A container listing moves its cursor with the arrows and opens with Space or Enter.
    pub(crate) fn folder_keys(&mut self, ctx: &egui::Context) {
        if !self.active_is_dir() {
            return;
        }
        let pressed = |key| ctx.input(|input| input.key_pressed(key));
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
