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
    /// Open the in-window settings page; `settings.conf` stays the one store behind it.
    OpenSettings,
    /// Read `settings.conf` again and apply it without rebuilding the window.
    ReloadSettings,
    /// Open the settings page with the restore-defaults confirmation showing.
    RestoreDefaultSettings,
    Save,
    SaveAs,
    CloseTab,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    /// Put the disk path of the active tab on the clipboard.
    CopyPath,
    Paste,
    SelectAll,
    FoldBlock,
    UnfoldAll,
    Wrap,
    Find,
    Goto,
}
