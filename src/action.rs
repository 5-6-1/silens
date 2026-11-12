//! Everything the reader can ask for by name: menus, shortcuts and the right-click list all
//! produce one of these, and `App::apply` is the only place they act.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    NewFile,
    Rename,
    OpenFile,
    /// Open the `n`th entry of the recent list the menu drew this frame.
    OpenRecent(usize),
    OpenFolder,
    Save,
    SaveAs,
    CloseTab,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    FoldBlock,
    UnfoldAll,
    Wrap,
    Shortcuts,
    About,
    Find,
    Goto,
}
