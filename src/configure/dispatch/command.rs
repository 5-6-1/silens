//! What a renderer may ask the shell to do.
//!
//! A renderer owns the input of its surface, so anything that changes the document or the window
//! leaves as a value here and the shell executes it: the painter never writes bytes, and a click
//! on the page (a task box, a table button) is therefore a command and not a side effect.

use super::Zoom;

/// How a table column lines its cells up, as the alignment row spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// How an edit made through [`Command::Edit`] joins the editor's undo history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditRun {
    /// Ordinary typed text: consecutive typing shares one automatic run.
    Typing,
    /// Ordinary deletion: consecutive Backspace/Delete shares one automatic run.
    Deletion,
    /// A command of its own: paste, Enter, indentation, cut, or a field committed by a card.
    Alone,
}

/// Something the renderer wants the shell to do, because the renderer owns the
/// input (a WebView) or because the action belongs to the application.
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Command {
    Save,
    Find,
    Goto,
    CloseTab,
    /// Lay the rendered page out again from the file it projects. The page does not follow every
    /// keystroke — a projection that reflows under the caret is not a page one can type on — so
    /// the reader asks for it, from the strip.
    Refresh,
    /// A click on a task list item's box: flip `[ ]`/`[x]` on the line starting at this byte.
    Task {
        at: usize,
    },
    /// Put the editor's caret on this byte. A page that edits in place names the byte a click
    /// landed on and the shell moves the one caret the application has, instead of the page
    /// keeping a second one.
    Caret {
        at: usize,
        /// Keep the far end where it is, so the caret drags a selection with it.
        extend: bool,
    },
    /// Select a span the page knows as a whole: a word under a double click, a line under a
    /// triple click, the whole `![alt](src)` of a picture.
    Select {
        span: std::ops::Range<usize>,
    },
    /// Put the active tab's caret on this byte (a click on the page names a byte, not a pixel).
    /// Add (`true`) or remove the row the caret sits in, inside its table.
    TableRow {
        add: bool,
    },
    /// Add (`true`) or remove the column the caret sits in, inside its table.
    TableColumn {
        add: bool,
    },
    /// Set the caret column's alignment cell inside its table.
    TableAlign(Align),
    /// A renderer changed one of its declared parameters (for example, dragging the Markdown
    /// outline to the left edge switches its `outline` flag off). The shell stores it in the same
    /// table the configuration popup writes.
    Parameter {
        key: &'static str,
        value: f32,
    },
    /// Ask the shell to move the active configuration's zoom, the same way `Ctrl+=` does.
    Zoom(Zoom),
    /// A document command the configuration put in the menu bar: format one of its runs.
    ///
    /// The shell does not know what a format is; it forwards the command to whichever
    /// configuration raised it, which is the whole point of the middle slot being theirs.
    Format(crate::configure::markdown::format::Format),
    /// Replace a byte range of the active buffer: a block edited where the page draws it.
    ///
    /// The page cannot write the document itself — it only paints — so the text a block session
    /// committed travels here and the shell makes the one undo step.
    Edit {
        span: std::ops::Range<usize>,
        text: String,
        run: EditRun,
    },
}

impl Command {
    /// Whether running it makes the file say something a projecting page has to show at once.
    ///
    /// Typing is not in here on purpose: every keystroke is an `Edit` too, and a page that laid
    /// itself out again on every keystroke reflows under the caret. Those wait for the reader to
    /// ask, with [`Command::Refresh`].
    pub(crate) fn structural(&self) -> bool {
        matches!(
            self,
            Self::Format(_)
                | Self::Refresh
                | Self::Task { .. }
                | Self::TableRow { .. }
                | Self::TableColumn { .. }
                | Self::TableAlign(_)
                | Self::Save
        )
    }
}
