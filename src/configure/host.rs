//! What a configuration's body may ask the shell for.
//!
//! A configuration draws its own body, but it does not own the file: opening a path, switching the
//! active tab, showing a notice or applying a menu-level action are the shell's business. This port
//! is the whole of that surface, so a body never reaches into `App` itself and the shell never has
//! to know which configuration is asking.
//!
//! The tab handle is deliberately small: the document and its per-tab state, both of which a body
//! needs in order to type into the reader's file.

#![allow(
    dead_code,
    reason = "Phase 2 hands this port to the moved bodies; the trait tests are its only caller until then"
)]

/// The active tab, borrowed for the length of one draw.
///
/// `state.edit.editor` is the document; it is inside the state because that is where the dirty
/// mark, the snapshot and the per-tab caches live, and splitting them would make two truths.
pub(crate) struct TabRef<'a> {
    pub(crate) index: usize,
    pub(crate) state: &'a mut crate::TabState,
}

/// Everything a body may do outside its own rectangle.
pub(crate) trait Host {
    /// The tab being drawn: its index and its state, with the document inside.
    fn tab(&mut self) -> Option<TabRef<'_>>;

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
}
