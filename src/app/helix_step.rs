//! What a key sequence means once the count and any pending prefix are taken into account.
use super::helix::{InsertKind, Motion};

/// One command the translator hands the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Move {
        motion: Motion,
        count: usize,
    },
    Extend {
        motion: Motion,
        count: usize,
    },
    /// `;`: keep the head, drop the anchor.
    Collapse,
    /// `x`: select the line, then the next one, and so on.
    Line,
    /// `X`: grow the selection one line up.
    LineUp,
    Delete,
    Change,
    Yank,
    /// `R`: write the yank over the selection, staying in normal mode.
    Replace,
    /// `~`: swap the case of every character the selection covers.
    SwitchCase,
    /// `` ` ``: make the selection lowercase.
    ToLower,
    Paste {
        before: bool,
    },
    Insert(InsertKind),
    /// `J`: pull the next line onto this one.
    Join,
    Undo,
    Redo,
    SelectAll,
    SwitchTab {
        forward: bool,
    },
    /// `C`: copy the selection onto the next line, keeping both.
    CopyOnNextLine,
    /// `,`: drop every selection but the primary one.
    KeepPrimary,
    /// `Alt-;`: flip every selection, so a backwards one becomes a forwards one.
    FlipSelections,
    /// `Alt-:`: leave every selection pointing forward.
    ForwardSelections,
    /// `Alt-,`: drop the primary selection, which hx refuses when it is the only one.
    RemovePrimary,
    /// `Alt--`: merge every selection into the one range that spans them all.
    MergeSelections,
    /// `Alt-_`: merge the selections that touch each other.
    MergeConsecutive,
    Leave,
}
