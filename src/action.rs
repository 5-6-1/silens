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
    /// Open the settings file itself: the file is the interface, so this is how a reader edits it.
    OpenSettings,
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
    Find,
    Goto,
}
