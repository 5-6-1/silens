//! The three halves of a tab: what the file is, the text and its dirty mark, and how it
//! is drawn.
//!
//! Kept apart because they answer different questions and change at different rates: `TabFile`
//! changes when the tab is opened or saved, `TabEdit` when the reader types, `TabView` every
//! frame. Reading a field through `state.view.folds` also says which of the three owns it.

use crate::*;

#[derive(Default)]
pub(crate) struct TabState {
    /// What the file is: where it came from, what is on disk, and which configuration it opened
    /// under.
    pub(crate) file: TabFile,
    /// The text itself and whether it still matches the disk.
    pub(crate) edit: TabEdit,
    /// How it is drawn: offsets, caches, folds, and the outline.
    pub(crate) view: TabView,
    /// The configuration instance of this open file. Switching configuration or closing the
    /// tab drops it, so its private state never outlives the session that created it.
    pub(crate) instance: Option<TabInstance>,
}

/// One configuration instance, created for a single open file on first use.
pub(crate) struct TabInstance {
    /// The configuration this instance was created for; a different one replaces it.
    pub(crate) config: usize,
    /// The configuration that failed to start before this instance fell back to the default.
    /// Kept for the lifetime of the fallback instance so the shell does not retry every frame.
    pub(crate) failed_config: Option<usize>,
    pub(crate) render: Box<dyn crate::configure::Render>,
    /// The instance's own plain key-layer state: cursors beyond the buffer's own, prompts,
    /// registers and view requests. It lives exactly as long as this instance.
    pub(crate) session: crate::configure::plain::session::PlainSession,
    /// The instance's own language session: its document lease of the shared service and the
    /// interactive state (popup, hover, rename, snippet, completion) that follows this tab.
    pub(crate) lsp: crate::lsp::LspSession,
    /// Parameters owned by this open file's instance: copied from the configuration template
    /// when the instance is created, so template edits never reach existing tabs.
    pub(crate) values: crate::configure::ParameterValues,
}

/// What a tab is: the path it came from, the disk it was read from, and the configuration it
/// opened under. Nothing here changes per frame.
#[derive(Default)]
pub(crate) struct TabFile {
    /// The mapping a read-only tab paints from; the model hands it back on demand.
    pub(crate) mapped: Option<std::sync::Arc<crate::mapped::Mapped>>,
    /// A file with no path yet: a new buffer rather than one read from disk.
    pub(crate) untitled: bool,
    /// Modification time when the buffer was loaded, and its length then. Together they are how
    /// an outside edit is recognised without hashing the file every second.
    pub(crate) mtime: Option<std::time::SystemTime>,
    pub(crate) disk_len: u64,
    pub(crate) mode: Mode,
    /// Whether the bytes are binary rather than text. Any file opens; this is what a tab whose
    /// configuration asks for text draws a notice instead of a body. `None` means not probed yet.
    pub(crate) binary: Option<bool>,
    /// A tab the session brought back but nobody has looked at yet: it remembers the path, the
    /// configuration and the place, and not one byte of the file. It is filled the first time it
    /// comes to the front, so opening eight documents costs eight `stat` calls, not eight reads.
    pub(crate) unread: bool,
    /// The configuration the reader picked, before the size rule had a say.
    pub(crate) view_config: Option<usize>,
    pub(crate) edit_config: Option<usize>,
    /// A refusal that outranks the configuration's `readonly` parameter while the shell holds it:
    /// a large file mapped for its first screen, or an archive member with no file to write to.
    pub(crate) forced_read_only: ForcedReadOnly,
    /// The reader's `readonly` parameter for this file: `None` leaves the default (off), and
    /// a large file's forced guard outranks it until the whole file has been loaded.
    pub(crate) readonly: Option<bool>,
    /// Parameters this tab gets from `rule.<suffix>.*`; they belong to the file kind, not to the
    /// configuration, so they live here and never in the shared table.
    pub(crate) values: Option<configure::ParameterValues>,
    /// One private parameter table per configuration this tab has used, keyed by configuration
    /// index. The table is taken when the instance is created so template edits never reach an
    /// existing tab; it outlives the instance itself, so switching back restores the tab's own
    /// values instead of copying the current template again.
    pub(crate) parameters: std::collections::HashMap<usize, configure::ParameterValues>,
}

/// Why the shell refuses input regardless of what the configuration's parameters say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ForcedReadOnly {
    #[default]
    None,
    /// Too large to hold whole: mapped read-only until the reader asks to load the file.
    Large,
    /// A member of an archive: there is no file on disk to write it back to.
    Member,
}

/// The text of a tab and whether it still matches the disk.
#[derive(Default)]
pub(crate) struct TabEdit {
    pub(crate) editor: Option<crate::app::doc::Doc>,
    /// Caret as `(row, column)` for the status bar; the model is the truth, this is a read copy.
    pub(crate) caret: (usize, usize),
    pub(crate) dirty: bool,
    /// The disk as it was when the tab was opened or last saved: length, hash, line ending.
    pub(crate) saved: Snapshot,
    /// A hash of the model running on a worker, to settle "未保存" after an undo.
    pub(crate) hash_job: Option<crate::app::job::Job<u64>>,
    /// Part of the editor id: a new file never inherits the last undo history.
    pub(crate) generation: u64,
}

/// How a tab is drawn: where it is scrolled to, what has been measured, what is folded away.
#[derive(Default)]
pub(crate) struct TabView {
    /// Where the caret sits in the *text widget* — egui's own cursor, kept for history.
    pub(crate) cursor: usize,
    /// Two offsets: one the reader set by scrolling, one the editor model asked for. The viewer
    /// uses the edit one when it is being typed in and writes both back.
    pub(crate) edit_offset: f32,
    pub(crate) x_offset: f32,
    pub(crate) render_offset: f32,
    /// The eased thickness of this tab's scrollbars, so a bar grows toward the pointer.
    pub(crate) scroll_look: crate::configure::scroll_look::Look,
    /// What this tab's last frame painted, for `--cmd view`.
    pub(crate) report: crate::app::view::view_snapshot::Report,
    /// The row the view last followed the caret to, so it does not fight the wheel.
    pub(crate) followed_caret: usize,
    /// When this tab's caret was last woken, so it blinks on the beat every editor uses.
    pub(crate) caret_woken: crate::app::view::caret_blink::Woken,
    pub(crate) edit_pending: bool,
    pub(crate) render_pending: bool,
    /// Measured row height of the editor galley (0 = not measured yet).
    pub(crate) row_height: f32,
    /// Pending "scroll to this byte" request, resolved once the row height is known.
    pub(crate) reveal: Option<usize>,
    /// Whether the caret was placed at the start of this document version.
    pub(crate) caret_placed: bool,
    /// Where the reader left the caret, waiting for a model to restore it into.
    pub(crate) keep_caret: Option<(usize, usize)>,
    pub(crate) rows: crate::app::viewer_cache::RowCache,
    pub(crate) wrap_cache: Option<crate::app::wrap_map::WrapMap>,
    /// The width the wrap index was last offered. While it keeps moving the map is left alone:
    /// re-measuring a million rows on every pixel of a drag is what makes a resize feel stuck.
    pub(crate) wrap_width: f32,
    /// The row held at the top while a fresh index for a new width is measured.
    pub(crate) wrap_pin: Option<usize>,
    /// What the wrap index was doing last frame, for the spinner.
    pub(crate) wrap_phase: crate::app::wrap_hold::Phase,
    /// The worker still measuring the wrap index, and how far it has got.
    pub(crate) wrap_tail: Option<crate::app::job::Batch<crate::app::wrap_map::Measured>>,
    /// The width of one row too long to measure at once, walked a step per frame.
    pub(crate) row_width: Option<crate::app::row_width::RowWidth>,
    /// This tab was found to hold a row the wrap index cannot cover, so it scrolls sideways
    /// until the reader turns wrapping on again. A property of the tab, not of the window: the
    /// window's switch is the reader's, and one over-long row must not rewrite it for every page.
    pub(crate) nowrap: bool,
    /// How deep the code is at the start of each row, for rainbow brackets. Built as the reader
    /// scrolls: a row whose depth is not known yet paints its brackets in the syntax colours.
    pub(crate) brackets: Option<crate::app::brackets::Depths>,
    /// The completion list, when the reader is typing in this tab.
    pub(crate) complete: crate::app::complete::Popup,
    /// The blocks this tab has folded away; a reload reconciles them with the new line count.
    pub(crate) folds: crate::app::folds::Folds,
    /// Blocks the reader had folded when the file was last closed, waiting for a model to apply
    /// them to.
    pub(crate) folds_wanted: Option<Vec<(usize, usize)>>,
    /// The parser state at the start of recently painted rows, so a comment or a string keeps
    /// its colour across rows.
    pub(crate) syntax: crate::app::syntax_rows::SyntaxRows,
    pub(crate) cached_dark: bool,
    /// Outline scan result, once a worker has finished one.
    pub(crate) outline: Option<Vec<crate::app::outline::Entry>>,
    /// The running outline scan, if any.
    pub(crate) outline_job: Option<crate::app::job::Job<Vec<crate::app::outline::Entry>>>,
    /// When this tab first asked to be read whole: the load starts once the reader has had the
    /// first screen, and one tab's clock never cancels another's.
    pub(crate) pending_load: Option<std::time::Instant>,
}
