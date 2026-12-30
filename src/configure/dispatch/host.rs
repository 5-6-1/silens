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
    /// Which tab is active, for an id that has to stay stable across frames.
    fn index(&self) -> usize;

    /// Open a path in a new tab, exactly like the `目录` menu does.
    fn open(&mut self, path: std::path::PathBuf);

    /// Walk the tab ring.
    fn next_tab(&mut self);
    fn previous_tab(&mut self);

    /// Paste the clipboard into the active editor, the way the edit menu does.
    fn paste(&mut self, ctx: &egui::Context);

    /// Apply a fold at the active editor's caret, the way the menu does.
    fn fold(&mut self, op: crate::app::edit::folds::FoldOp, ctx: &egui::Context);

    /// The active editor's insertion point: the byte span its selection covers (or the caret),
    /// and the text that span holds. `None` when there is no editable document to write into.
    fn selection(&self) -> Option<(std::ops::Range<usize>, String)>;

    /// Make the tab at `index` the one the window shows, clamped to the tabs that exist.
    fn activate_tab(&mut self, index: usize);

    /// How many tabs the window has.
    fn tab_count(&self) -> usize;

    /// The names of the tabs the window shows, in tab order.
    fn tab_titles(&self) -> Vec<String>;

    /// The active tab's file path, when it has one on disk.
    fn active_path(&self) -> Option<std::path::PathBuf>;
}
