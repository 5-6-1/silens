//! Commands shared by menus, shortcuts, and the right-click list. `App::apply` dispatches these;
//! some view-menu controls still call `App` methods directly.

use crate::fold_op::FoldOp;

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
    /// Rebuild `settings.conf` from its readable rows, keep the old file as a backup and apply it.
    RepairSettings,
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
    /// A helix `z` fold key, carried out on the caret's block.
    Fold(FoldOp),
    UnfoldAll,
    Wrap,
    Find,
    Goto,
    LspDefinition,
    LspDeclaration,
    LspTypeDefinition,
    LspImplementation,
    LspReferences,
    LspRename,
    LspCodeActions,
    LspFormat,
}
