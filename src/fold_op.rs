//! The fold commands a key, menu or test can ask for, shared by every layer that routes them.

/// What a fold key asked for: hx's `z` submenu, in the order the keys are pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FoldOp {
    /// `z c`: close the block the caret opens.
    Close,
    /// `z o`: open the fold the caret is on or inside.
    Open,
    /// `z a`: fold it if it is open, open it if it is closed.
    #[default]
    Toggle,
    /// `z M`: close every block in the file.
    All,
    /// `z R`: open every fold.
    None,
}
