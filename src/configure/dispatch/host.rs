//! What a configuration's body may ask the shell for.
//!
//! A configuration draws its own body, but it does not own the file: opening a path, switching the
//! active tab, showing a notice or applying a menu-level action are the shell's business. This port
//! is the whole of that surface, so a body never reaches into `App` itself and the shell never has
//! to know which configuration is asking.
//!
//! A body never receives the tab's document or state: edits go through the document tool and
//! the shell-owned parameters, and a body reaches only its own renderer instance.

#![allow(
    dead_code,
    reason = "some callbacks on this port are exercised only by tests or by particular configurations"
)]

/// Everything a body may do outside its own rectangle.
pub(crate) trait Host {
    /// Make sure the active tab has an instance for the configuration it resolves to now.
    fn ensure_instance(&mut self);

    /// The active tab's renderer instance, downcast to the caller's own type.
    ///
    /// A body reaches only the instance the shell created for it; the document, the tab state
    /// and any other configuration's instance stay out of reach.
    fn render_as_mut(&mut self) -> Option<&mut dyn std::any::Any>;

    /// Which tab is active, for an id that has to stay stable across frames.
    fn index(&self) -> usize;

    /// Run an action the way the menu bar does, with the frame's context for dialogs.
    fn apply(&mut self, action: crate::Action, ctx: &egui::Context);

    /// Open a path in a new tab, exactly like the `目录` menu does.
    fn open(&mut self, path: std::path::PathBuf);

    /// Walk the tab ring.
    fn next_tab(&mut self);
    fn previous_tab(&mut self);

    /// Tell the reader something in the status strip.
    fn notice(&mut self, text: String);

    /// Set a typography parameter the way the `视图` menu does.
    fn set_parameter(&mut self, key: &'static str, value: f32);

    /// The active editor's insertion point: the byte span its selection covers (or the caret),
    /// and the text that span holds. `None` when there is no editable document to write into.
    fn selection(&self) -> Option<(std::ops::Range<usize>, String)>;

    /// Carry out the row a prefix card chose.
    fn space_action(&mut self, ctx: &egui::Context, action: super::plain::keys::helix_menu::Action);

    /// Make the tab at `index` the one the window shows, clamped to the tabs that exist.
    fn activate_tab(&mut self, index: usize);

    /// How many tabs the window has.
    fn tab_count(&self) -> usize;

    /// Fold or open the blocks around the caret, the way hx's `z` keys do.
    fn fold(&mut self, op: crate::app::edit::folds::FoldOp);

    /// Draw the plain text body, read-only when the frame says the side is not editable.
    ///
    /// The plain configuration's renderer calls this from its own `body`, which is what makes the
    /// shell stop choosing a body by name: it asks the configuration for one and hands it the host.
    fn plain_text_body(&mut self, ui: &mut egui::Ui);

    /// Draw the settings configuration's body: the preferences form backed by `settings.conf`.
    fn settings_body(&mut self, ui: &mut egui::Ui);
}
