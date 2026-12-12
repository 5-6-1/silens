//! What a key sequence means once the count and any pending prefix are taken into account.
use super::helix::{InsertKind, Motion};

/// One command the translator hands the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// `z j` / `z k`: hx's view mode scrolls a row without moving the selection.
    ScrollView(i32),

    /// `z` fold keys: the folds sit beside the document, so the caller applies these.
    Fold(crate::app::edit::folds::FoldOp),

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
    /// `g.`: hx's `goto_last_modification` — collapse onto the spot the last change started at.
    LastChange,
    /// `v`: enter select mode, giving an empty range the one-character width hx already has.
    SelectMode,
    /// `x`: select the line, then the next one, and so on. The count is hx's `count`.
    Line {
        count: usize,
    },
    /// `X`: extend the selection to the bounds of the lines it covers.
    LineBounds,
    Delete,
    Change,
    Yank,
    /// `R`: write the yank over the selection, staying in normal mode.
    Replace,
    /// `r`: replace every character the selection covers with the one that followed.
    ReplaceChar(char),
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
    /// `Alt-u`: hx's `earlier`, which walks the change history rather than the undo stack.
    Earlier,
    /// `Alt-U`: hx's `later`, the same walk the other way.
    Later,
    SelectAll,
    /// `_`: trim the blanks off both ends of every selection.
    Trim,
    SwitchTab {
        forward: bool,
    },
    /// `C`: copy the selection onto the next line, keeping both; a count copies that many lines.
    CopyOnNextLine {
        count: usize,
    },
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
    /// `Alt-x`: pull each selection out to the bounds of the lines it covers.
    ShrinkToLineBounds,
    /// `Alt-C`: copy the selection onto the line above, keeping both; a count copies that many.
    CopyOnPrevLine {
        count: usize,
    },
    /// `Alt-J`: join the lines each selection covers with single spaces.
    JoinSelections,
    /// `` Alt-` ``: make the selection uppercase.
    UpperCase,
    /// `Alt-d`: delete without taking the text into a register.
    DeleteNoyank,
    /// `Alt-c`: change without taking the text, and open insert mode.
    ChangeNoyank,
    /// `Alt-*`: the search register becomes the text the selection covers.
    SearchSelection,
    /// `*`: the same, with `\b` around a selection that sits on whole words.
    SearchSelectionWord,
    /// `gw`: label the words on screen and jump to the one whose label is typed.
    GotoWord,
    /// `Alt-)`: each selection takes the next one's text.
    RotateForward,
    /// `Alt-(`: each selection takes the previous one's text.
    RotateBackward,
    /// `&`: pad the selections' columns so their heads line up.
    AlignSelections,
    /// `(` / `)`: hand the primary role to another selection.
    RotateSelections {
        forward: bool,
        count: usize,
    },
    Leave,
}
