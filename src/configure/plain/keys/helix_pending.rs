//! A key that waits for one more character: `g` for `gg`, `f` for a find target.

/// The prefix still waiting for its second character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pending {
    Goto,
    Find {
        forward: bool,
        till: bool,
    },
    /// `r`: the next character is what the selection is replaced with.
    Replace,
}
