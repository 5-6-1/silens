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
    reason = "some callbacks on this port are exercised only by tests or by particular configurations"
)]

/// The active tab, borrowed for the length of one draw.
///
/// `state.edit.editor` is the document; it is inside the state because that is where the dirty
/// mark, the snapshot and the per-tab caches live, and splitting them would make two truths.
pub(crate) struct TabRef<'a> {
    pub(crate) index: usize,
    /// The file itself: its bytes, its name, where it came from.
    pub(crate) doc: &'a mut crate::Document,
    /// Its per-tab state, with the text model inside `state.edit.editor`.
    pub(crate) state: &'a mut crate::TabState,
}

/// What a body reads about the frame it is drawing into, taken before it borrows the tab.
///
/// A body needs the typography, the search results and the grammar *while* it holds the tab
/// mutably, and a `&App` would be a second borrow of the same struct. This snapshot is that
/// answer: one owned value, filled by the shell, so the two borrows never overlap.
pub(crate) struct Frame {
    pub(crate) font: egui::FontId,
    pub(crate) font_size: f32,
    pub(crate) wrap: bool,
    /// The grammar the tab is coloured with, which is also whether Enter indents.
    pub(crate) highlight: Option<String>,
    /// Search hits as byte ranges, and which of them is the current one.
    pub(crate) matches: Vec<(usize, usize)>,
    /// Index into `matches`; it only means anything while that list is not empty.
    pub(crate) current_match: usize,
    /// Whether Enter belongs to the find bar this frame.
    pub(crate) block_enter: bool,
    /// The indent Enter writes, or `None` where the file is prose.
    pub(crate) indent: Option<String>,
    pub(crate) read_only: bool,
    pub(crate) editable: bool,
    /// The tab's suffix, for the word list and the borrowed grammars.
    pub(crate) suffix: Option<String>,
}

/// Everything a body may do outside its own rectangle.
pub(crate) trait Host {
    /// Make sure the active tab has an instance for the configuration it resolves to now.
    fn ensure_instance(&mut self);

    /// The tab being drawn: its index and its state, with the document inside.
    fn tab(&mut self) -> Option<TabRef<'_>>;

    /// Which tab is active, for an id that has to stay stable across frames.
    fn index(&self) -> usize;

    /// The read-only half of the frame, taken before `tab()` borrows it mutably.
    fn frame(&mut self) -> Frame;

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

    /// Write `[text](url)` over the selection as one undo step.
    ///
    /// A floating layer that asks the reader for something has to be able to act on the answer;
    /// this is that door, and it is the only one a layer gets to the document.
    fn format_link(&mut self, text: &str, url: &str);

    /// Write `![alt](url)` over the span a picture occupied, as one undo step.
    fn format_picture(&mut self, span: std::ops::Range<usize>, alt: &str, url: &str);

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
