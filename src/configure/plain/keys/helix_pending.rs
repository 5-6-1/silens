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
    /// `z` / `Z`: hx's view mode, which scrolls or re-aligns without moving the selection.
    View,
}

/// `z` waited for one of hx's view-mode keys. `j`/`k` scroll a row; `c`/`o`/`a`/`M`/`R` are the
/// fold keys, which belong to the window (the folds live beside the document, not in it), so they
/// are parked for the frame that owns the tab. `t`/`b`/`z`/`m` are hx's align commands and are
/// still swallowed as a zero-row scroll: this port has no "put the caret's line here" yet.
pub(super) fn view_step(ch: char) -> crate::configure::plain::keys::helix_step::Step {
    use crate::app::edit::folds::FoldOp;
    use crate::configure::plain::keys::helix_step::Step;
    match ch {
        'j' => Step::ScrollView(1),
        'k' => Step::ScrollView(-1),
        'c' => Step::Fold(FoldOp::Close),
        'o' => Step::Fold(FoldOp::Open),
        'a' => Step::Fold(FoldOp::Toggle),
        'M' => Step::Fold(FoldOp::All),
        'R' => Step::Fold(FoldOp::None),
        _ => Step::ScrollView(0),
    }
}
