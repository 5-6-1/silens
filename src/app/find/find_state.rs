//! What the find bar remembers between frames.
//!
//! The bar itself is drawn in `find_bar`; the search that fills this state runs in `doc_find`.
//! Keeping the state here rather than in `main.rs` keeps the tab and window structures readable.

/// State of the find/replace bar.
#[derive(Default)]
pub(crate) struct FindState {
    pub(crate) open: bool,
    /// Whether the replacement row is showing. Ctrl+F opens the card with just the query;
    /// Ctrl+H opens it ready to replace, the way every editor on this machine does it.
    pub(crate) replace_open: bool,
    pub(crate) query: String,
    pub(crate) replace: String,
    pub(crate) case: bool,
    /// Treat the query as a regex.
    pub(crate) regex: bool,
    /// Queries already run, newest last.
    pub(crate) history: Vec<String>,
    /// Where the ↑/↓ walk sits; `None` means not browsing.
    pub(crate) history_at: Option<usize>,
    /// Only matches that stand alone.
    pub(crate) whole_word: bool,
    pub(crate) current: usize,
    pub(crate) focus_query: bool,
    pub(crate) deep: bool,
    pub(crate) matches: Vec<(usize, usize)>,
    /// What that list was computed from; a change means it must be recomputed.
    pub(crate) searched: (usize, String, bool, bool, u64),
    /// A search running over a mapping, if any: hits arrive a batch at a time.
    pub(crate) scan: Option<super::find_scan::Scan>,
    /// A search stepping through a rope a window per frame.
    pub(crate) stepped: Option<super::find_scan::Stepped>,
    /// When the query last changed, so typing does not search on every keystroke.
    pub(crate) pending: Option<std::time::Instant>,
}
