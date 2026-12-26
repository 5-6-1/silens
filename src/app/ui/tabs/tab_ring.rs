//! Walking the ring of tabs.
//!
//! `gn`/`gp` and `:buffer-next`/`:buffer-previous` are the same walk, and both wrap, which is how
//! hx's buffer commands behave.
impl crate::App {
    pub(crate) fn next_tab(&mut self) {
        self.step_tab(1);
    }

    pub(crate) fn previous_tab(&mut self) {
        self.step_tab(self.tabs.len().wrapping_sub(1));
    }

    fn step_tab(&mut self, delta: usize) {
        if !self.tabs.is_empty() {
            self.leave_settings();
            let target = (self.active + delta) % self.tabs.len();
            self.focus_tab(target);
            self.render = None;
            self.sync_settings_open();
        }
    }
}
