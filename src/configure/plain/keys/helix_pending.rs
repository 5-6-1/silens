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

/// `z` waited for one of hx's view-mode keys. `j`/`k` scroll a row; `c`/`t`/`b`/`m` are align
/// commands that this port swallows (a zero-row scroll) so they never fall through to a motion.
pub(super) fn view_step(ch: char) -> crate::configure::plain::keys::helix_step::Step {
    use crate::configure::plain::keys::helix_step::Step;
    match ch {
        'j' => Step::ScrollView(1),
        'k' => Step::ScrollView(-1),
        _ => Step::ScrollView(0),
    }
}
